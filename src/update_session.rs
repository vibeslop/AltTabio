//! Update decisions and retained status, independent of native workers and windows.
use crate::update::{Checked, Update, Version};
use crate::update_status::{Command, Failure, Stage, Status, View};
use std::time::{Duration, Instant, SystemTime};

const FIRST_CHECK: Duration = Duration::from_mins(1);
const RETRY: Duration = Duration::from_hours(1);
const INTERVAL: Duration = Duration::from_hours(24);

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    None,
    Check { manual: bool },
    Stage(Update),
    PrepareRestart,
    ApproveRestart,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Job {
    Check { manual: bool },
    Stage(Version),
    Prepare,
}

#[derive(Default)]
enum Restart {
    #[default]
    Waiting,
    Approved,
    Prepared {
        approved: bool,
    },
}
impl Restart {
    fn approve(&mut self) {
        *self = if matches!(self, Self::Prepared { .. }) {
            Self::Prepared { approved: true }
        } else {
            Self::Approved
        };
    }
    fn approved(&self) -> bool {
        matches!(self, Self::Approved | Self::Prepared { approved: true })
    }
    fn revoke(&mut self) {
        *self = if matches!(self, Self::Prepared { .. }) {
            Self::Prepared { approved: false }
        } else {
            Self::Waiting
        };
    }
}

pub struct UpdateSession {
    staged_version: Option<Version>,
    status: Status,
    offer: Option<Update>,
    job: Option<Job>,
    started: bool,
    check_at: Instant,
    restart_at: Instant,
    automatic: bool,
    restart: Restart,
}

impl Default for UpdateSession {
    fn default() -> Self {
        Self::new(Instant::now())
    }
}

impl UpdateSession {
    #[must_use]
    pub fn new(now: Instant) -> Self {
        Self {
            staged_version: None,
            status: Status::Checking,
            offer: None,
            job: None,
            started: false,
            check_at: now + FIRST_CHECK,
            restart_at: now,
            automatic: false,
            restart: Restart::Waiting,
        }
    }

    /// Open or focus status. Only a first open starts a new check; completed results are retained.
    pub fn open(&mut self, release: bool) -> Effect {
        if !release {
            self.started = true;
            self.status = Status::LocalBuild;
            return Effect::None;
        }
        if let Some(Job::Check { manual }) = &mut self.job {
            *manual = true;
        }
        if self.started {
            return Effect::None;
        }
        self.check(true)
    }

    pub fn command(&mut self, command: Command, now: Instant) -> Effect {
        if self.job.is_some() {
            return Effect::None;
        }
        match command {
            Command::Check if self.staged_version.is_none() => self.check(true),
            Command::Install if self.staged_version.is_none() => {
                let Some(update) = self.offer.take() else {
                    return Effect::None;
                };
                self.restart.approve();
                self.stage(update)
            }
            Command::Restart => {
                if self.staged_version.is_some() {
                    self.restart.approve();
                    self.restart_at = now;
                    Effect::None
                } else {
                    self.check(true)
                }
            }
            _ => Effect::None,
        }
    }

    fn check(&mut self, manual: bool) -> Effect {
        self.started = true;
        self.offer = None;
        self.status = Status::Checking;
        self.job = Some(Job::Check { manual });
        Effect::Check { manual }
    }

    fn stage(&mut self, update: Update) -> Effect {
        self.job = Some(Job::Stage(update.version));
        self.status = Status::Downloading {
            received: 0,
            total: 0,
        };
        self.offer = Some(update.clone());
        Effect::Stage(update)
    }

    pub fn tick(
        &mut self,
        automatic: bool,
        can_restart: bool,
        now: Instant,
        away: impl FnOnce() -> bool,
    ) -> Effect {
        self.configure_automatic(automatic, now);
        if self.job.is_some() {
            return Effect::None;
        }
        if self.staged_version.is_none() {
            if automatic && now >= self.check_at {
                self.check_at = now + INTERVAL;
                return self.check(false);
            }
            return Effect::None;
        }
        if !can_restart
            || now < self.restart_at
            || !(self.restart.approved() || (automatic && away()))
        {
            return Effect::None;
        }
        if matches!(self.restart, Restart::Prepared { .. }) {
            Effect::ApproveRestart
        } else {
            self.job = Some(Job::Prepare);
            self.status = Status::Preparing;
            Effect::PrepareRestart
        }
    }

    pub fn checked(&mut self, result: Result<Checked, String>, now: Instant) -> Effect {
        let Some(Job::Check { manual }) = self.job else {
            return Effect::None;
        };
        self.job = None;
        self.check_at = now + if result.is_err() { RETRY } else { INTERVAL };
        match result {
            Ok(Checked::UpToDate) => self.status = Status::Current(SystemTime::now()),
            Ok(Checked::Available(update)) if self.automatic && !manual => {
                return self.stage(update);
            }
            Ok(Checked::Available(update)) => {
                self.offer = Some(update.clone());
                self.status = Status::Available(update);
            }
            Ok(Checked::Blocked(version, detail)) => {
                self.status = Status::Blocked { version, detail }
            }
            Err(error) => self.fail(None, error),
        }
        Effect::None
    }

    pub fn configure_automatic(&mut self, automatic: bool, now: Instant) {
        if automatic && !self.automatic {
            self.check_at = now + FIRST_CHECK;
        }
        self.automatic = automatic;
    }

    pub fn staged(&mut self, result: Result<(), Failure>, now: Instant) {
        let Some(Job::Stage(version)) = self.job else {
            return;
        };
        self.job = None;
        match result {
            Ok(()) => {
                self.offer = None;
                self.staged_version = Some(version);
                self.status = Status::Ready(version);
                if self.restart.approved() {
                    self.restart_at = now;
                }
            }
            Err(error) => {
                self.check_at = now + INTERVAL;
                self.restart.revoke();
                self.fail(Some(error.stage), error.detail);
            }
        }
    }

    pub fn prepared(&mut self, result: Result<(), String>, now: Instant) {
        if self.job != Some(Job::Prepare) {
            return;
        }
        self.job = None;
        match result {
            Ok(()) => {
                self.restart = Restart::Prepared {
                    approved: self.restart.approved(),
                };
                if let Some(version) = self.staged_version {
                    self.status = Status::Ready(version);
                }
            }
            Err(error) => self.approval_failed(error, now),
        }
    }

    pub fn approval_failed(&mut self, error: String, now: Instant) {
        self.restart.revoke();
        self.restart_at = now + RETRY;
        self.fail(Some(Stage::Prepare), error);
    }

    pub fn approved(&mut self) {
        self.status = Status::Restarting;
    }

    pub fn progress(&mut self, status: Status) {
        if matches!(self.job, Some(Job::Stage(_))) {
            self.status = status;
        }
    }

    pub fn worker_failed(&mut self, now: Instant) {
        let stage = match self.status {
            Status::Checking => None,
            Status::Verifying => Some(Stage::Verify),
            Status::Preparing => Some(Stage::Prepare),
            _ => Some(Stage::Download),
        };
        self.job = None;
        self.staged_version = None;
        self.restart = Restart::Waiting;
        self.check_at = now + RETRY;
        self.fail(stage, "The update worker stopped unexpectedly".into());
    }

    pub fn start_failed(&mut self, effect: &Effect, error: String, now: Instant) {
        self.job = None;
        self.check_at = now + RETRY;
        self.restart.revoke();
        let stage = match effect {
            Effect::Stage(_) => Some(Stage::Download),
            Effect::PrepareRestart => {
                self.staged_version = None;
                self.restart = Restart::Waiting;
                Some(Stage::Prepare)
            }
            _ => None,
        };
        self.fail(stage, error);
    }

    #[must_use]
    pub fn view(&self, version: &str) -> View {
        self.status
            .view(version, self.automatic, self.restart.approved())
    }

    #[must_use]
    pub fn has_status(&self) -> bool {
        self.started
    }

    fn fail(&mut self, stage: Option<Stage>, detail: String) {
        self.status = Status::Failed { stage, detail };
    }
}

#[cfg(test)]
mod tests;
