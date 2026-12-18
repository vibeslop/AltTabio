//! The Windows switcher's task list: which top-level windows qualify, how typed search narrows
//! them, and where the selection goes.

use crate::input::InputAction;
use crate::process_identity::ProcessIdentity;
use crate::window_command::WindowCommand;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwitchTask {
    pub number: usize,
    pub window_handle: isize,
    pub process_identity: ProcessIdentity,
    pub icon_handle: isize,
    pub title: String,
    pub process_name: String,
}

impl SwitchTask {
    #[must_use]
    pub fn new(number: usize, window_handle: isize, title: &str, process_name: &str) -> Self {
        Self {
            number,
            window_handle,
            process_identity: ProcessIdentity::default(),
            icon_handle: 0,
            title: title.to_owned(),
            process_name: process_name.to_owned(),
        }
    }

    #[must_use]
    pub fn app_name(&self) -> &str {
        let stem = &self.process_name;
        for (executable, name) in [
            ("mspaint", "Paint"),
            ("explorer", "File Explorer"),
            ("notepad", "Notepad"),
            ("firefox", "Firefox"),
            ("chrome", "Google Chrome"),
            ("msedge", "Microsoft Edge"),
            ("code", "Visual Studio Code"),
            ("zed", "Zed"),
            ("WindowsTerminal", "Windows Terminal"),
            ("CalculatorApp", "Calculator"),
        ] {
            if stem.eq_ignore_ascii_case(executable) {
                return name;
            }
        }
        stem
    }

    /// Only remove suffixes that will appear again immediately underneath the title.
    #[must_use]
    pub fn row_labels(&self, show_app_names: bool) -> (&str, Option<&str>) {
        let app = self.app_name();
        if !show_app_names || app.is_empty() || self.title.eq_ignore_ascii_case(app) {
            return (&self.title, None);
        }
        let title = self
            .title
            .strip_suffix(app)
            .and_then(|prefix| {
                prefix
                    .strip_suffix(" - ")
                    .or_else(|| prefix.strip_suffix(" — "))
            })
            .filter(|title| !title.is_empty())
            .unwrap_or(&self.title);
        (title, Some(app))
    }

    #[must_use]
    pub const fn with_icon_handle(mut self, icon_handle: isize) -> Self {
        self.icon_handle = icon_handle;
        self
    }

    #[must_use]
    pub const fn with_process_identity(mut self, process_identity: ProcessIdentity) -> Self {
        self.process_identity = process_identity;
        self
    }
}

/// Pick the first listed task in a captured foreground-to-owner chain.
#[must_use]
pub fn foreground_task(tasks: &[SwitchTask], windows: &[isize]) -> Option<isize> {
    windows
        .iter()
        .copied()
        .filter(|handle| *handle != 0)
        .find(|handle| tasks.iter().any(|task| task.window_handle == *handle))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowCloaking {
    None,
    /// Keep application-hidden tasks available for window commands after session changes.
    Application,
    /// Shell, inherited, combined, or unrecognized cloaking still excludes the window.
    Other,
}

#[derive(Clone, Copy)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "fields are an immutable snapshot of independent Win32 eligibility flags"
)]
pub struct WindowEligibility<'a> {
    pub title: &'a str,
    pub class_name: &'a str,
    pub is_visible: bool,
    pub is_current_process: bool,
    pub cloaking: WindowCloaking,
    pub is_tool_window: bool,
    pub has_owner: bool,
    pub is_app_window: bool,
    pub matches_monitor_filter: bool,
}

#[must_use]
pub fn is_switchable_window(window: &WindowEligibility<'_>) -> bool {
    if !window.is_visible
        || window.is_current_process
        || window.cloaking == WindowCloaking::Other
        || window.is_tool_window
        || !window.matches_monitor_filter
        || window.title.trim().is_empty()
        || matches!(
            window.class_name,
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Windows.UI.Core.CoreWindow"
        )
    {
        return false;
    }

    !window.has_owner || window.is_app_window
}

#[derive(Debug, Default)]
pub struct Switcher {
    all_tasks: Vec<SwitchTask>,
    visible_indices: Vec<usize>,
    selected_visible_index: Option<usize>,
    pinned_visible_start: Option<usize>,
    filter: crate::text_edit::QueryText,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SwitcherSessionSettings {
    pub typed_search: bool,
    pub release_alt_switches: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowCommandRequest {
    pub command: WindowCommand,
    pub window_handle: isize,
    pub process_identity: ProcessIdentity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct WindowTarget {
    window_handle: isize,
    process_identity: ProcessIdentity,
}

impl WindowTarget {
    fn from_task(task: &SwitchTask) -> Self {
        Self {
            window_handle: task.window_handle,
            process_identity: task.process_identity,
        }
    }

    fn command(self, command: WindowCommand) -> SwitcherEffect {
        SwitcherEffect::Execute(WindowCommandRequest {
            command,
            window_handle: self.window_handle,
            process_identity: self.process_identity,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwitcherEffect {
    None,
    Open { selection_delta: Option<i32> },
    Hide,
    Redraw,
    Activate(isize),
    Execute(WindowCommandRequest),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WheelBehavior {
    ScrollList,
    SelectWindow,
}

#[derive(Debug)]
enum MouseSelection {
    Inactive,
    Active,
    Pinned,
}

#[derive(Debug)]
pub struct SwitcherSession {
    switcher: Switcher,
    settings: SwitcherSessionSettings,
    visible: bool,
    context_menu_target: Option<WindowTarget>,
    wheel_remainder: i32,
    wheel_behavior: Option<WheelBehavior>,
    mouse_selection: MouseSelection,
    release_pinned: bool,
}

impl SwitcherSession {
    #[must_use]
    pub const fn new(settings: SwitcherSessionSettings) -> Self {
        Self {
            switcher: Switcher {
                all_tasks: Vec::new(),
                visible_indices: Vec::new(),
                selected_visible_index: None,
                pinned_visible_start: None,
                filter: crate::text_edit::QueryText::new(),
            },
            settings,
            visible: false,
            context_menu_target: None,
            wheel_remainder: 0,
            wheel_behavior: None,
            mouse_selection: MouseSelection::Inactive,
            release_pinned: false,
        }
    }

    pub fn open(
        &mut self,
        tasks: impl IntoIterator<Item = SwitchTask>,
        selection_delta: Option<i32>,
    ) {
        self.open_relative_to(tasks, selection_delta, None, |_| false);
    }

    /// Start cycling from the foreground task, skipping rows that activate that same window.
    pub fn open_relative_to(
        &mut self,
        tasks: impl IntoIterator<Item = SwitchTask>,
        selection_delta: Option<i32>,
        foreground_window: Option<isize>,
        mut activates_foreground: impl FnMut(isize) -> bool,
    ) {
        self.wheel_remainder = 0;
        self.wheel_behavior = None;
        self.release_pinned = false;
        self.switcher.clear_filter();
        self.switcher.set_tasks(tasks);
        if let Some(delta) = selection_delta {
            self.switcher.restore_selection(foreground_window, None);
            self.switcher.select_next(delta);
            if delta != 0 {
                for _ in 1..self.switcher.visible_task_count() {
                    if !self
                        .switcher
                        .selected_task()
                        .is_some_and(|task| activates_foreground(task.window_handle))
                    {
                        break;
                    }
                    self.switcher.select_next(delta.signum());
                }
            }
        }
        self.visible = !self.switcher.is_empty();
    }

    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    #[must_use]
    pub const fn switcher(&self) -> &Switcher {
        &self.switcher
    }

    /// The overlay's pointer code works on the list itself: hit-testing pins the rendered range,
    /// and hover and right-click select a row. Neither writes the session's visibility or menu
    /// target; the session reads the target from the selection only when the menu opens. So going
    /// around the session cannot leave it out of step. The callers live in the Windows binary, so
    /// this cannot be narrower than `pub`.
    #[must_use]
    pub const fn switcher_mut(&mut self) -> &mut Switcher {
        &mut self.switcher
    }

    pub fn update_settings(&mut self, settings: SwitcherSessionSettings) {
        self.settings = settings;
    }

    pub fn refresh_tasks(&mut self, tasks: impl IntoIterator<Item = SwitchTask>) {
        self.switcher.refresh_tasks(tasks);
        if self.switcher.is_empty() {
            self.visible = false;
        }
    }

    pub fn open_context_menu(&mut self) -> bool {
        if !self.visible || self.mouse_switching() || self.context_menu_open() {
            return false;
        }
        self.context_menu_target = self.switcher.selected_task().map(WindowTarget::from_task);
        self.context_menu_open()
    }

    pub fn finish_context_menu(&mut self, command: Option<WindowCommand>) -> SwitcherEffect {
        let target = self.context_menu_target.take();
        match (target, command) {
            (Some(target), Some(command)) => target.command(command),
            _ => SwitcherEffect::None,
        }
    }

    #[must_use]
    pub const fn context_menu_open(&self) -> bool {
        self.context_menu_target.is_some()
    }

    pub fn hide(&mut self) {
        self.mouse_selection = MouseSelection::Inactive;
        self.release_pinned = false;
        self.wheel_remainder = 0;
        self.wheel_behavior = None;
        self.visible = false;
    }

    #[must_use]
    pub const fn search_active(&self) -> bool {
        self.visible && self.settings.typed_search
    }

    pub fn clear_filter(&mut self) {
        self.switcher.clear_filter();
    }

    #[must_use]
    pub fn filter_visible(&self) -> bool {
        self.search_active() && !self.switcher.filter().is_empty()
    }

    pub fn replace_filter_selection(&mut self, text: &str) {
        self.switcher.filter.insert(text);
        self.switcher.apply_filter();
    }

    pub fn select_filter_position(&mut self, position: usize, extend: bool) {
        self.switcher.filter.select_at(position, extend);
    }

    /// Keep right-button-release activation while routing a gesture through the overlay's panes.
    #[must_use]
    pub fn handle_gesture_wheel(
        &mut self,
        behavior: WheelBehavior,
        delta: i32,
        visible_rows: usize,
    ) -> SwitcherEffect {
        if self.visible && !self.context_menu_open() {
            self.start_mouse_wheel();
        }
        self.handle_mouse_wheel(behavior, delta, visible_rows)
    }

    /// The list scrolls independently of selection; the preview navigates selected windows.
    #[must_use]
    pub fn handle_mouse_wheel(
        &mut self,
        behavior: WheelBehavior,
        delta: i32,
        visible_rows: usize,
    ) -> SwitcherEffect {
        if !self.visible || self.context_menu_open() || delta == 0 || visible_rows == 0 {
            return SwitcherEffect::None;
        }
        if self.wheel_behavior != Some(behavior) {
            self.wheel_remainder = 0;
            self.wheel_behavior = Some(behavior);
        }
        let total = self.wheel_remainder.saturating_add(delta);
        let steps = total / 120;
        self.wheel_remainder = total % 120;
        if steps == 0 {
            return SwitcherEffect::None;
        }
        let previous_range = self.switcher.visible_range(visible_rows);
        if behavior == WheelBehavior::ScrollList {
            let rows = usize::try_from(steps.unsigned_abs()).unwrap_or(usize::MAX);
            let max_start = self
                .switcher
                .visible_task_count()
                .saturating_sub(visible_rows);
            let start = if steps > 0 {
                previous_range.start.saturating_sub(rows)
            } else {
                previous_range.start.saturating_add(rows).min(max_start)
            };
            if start == previous_range.start {
                return SwitcherEffect::None;
            }
            self.switcher.pinned_visible_start = Some(start);
            return SwitcherEffect::Redraw;
        }
        let previous_selection = self.switcher.selected_visible_index();
        self.switcher.select_bounded(-steps);
        self.switcher.pinned_visible_start = Some(scroll_into_view(
            previous_range.start,
            self.switcher.selected_visible_index().unwrap_or_default(),
            self.switcher.visible_task_count(),
            visible_rows,
        ));
        if self.switcher.selected_visible_index() == previous_selection
            && self.switcher.visible_range(visible_rows) == previous_range
        {
            return SwitcherEffect::None;
        }
        SwitcherEffect::Redraw
    }

    #[must_use]
    pub fn handle_viewport_input(&mut self, action: InputAction, rows: usize) -> SwitcherEffect {
        let action = match action {
            InputAction::NumberKey { position, text } if !self.filter_visible() => {
                let start = self.switcher.visible_range(rows).start;
                InputAction::NumberKey {
                    position: start.saturating_add(position),
                    text,
                }
            }
            other => other,
        };
        self.handle_input(action)
    }

    #[must_use]
    pub fn handle_input(&mut self, action: InputAction) -> SwitcherEffect {
        if self.context_menu_open() {
            return SwitcherEffect::None;
        }
        self.track_switch_gesture(action);
        if !self.visible {
            return match action {
                InputAction::MouseWheel(delta, _) => SwitcherEffect::Open {
                    selection_delta: Some(i32::from(delta)),
                },
                InputAction::Switch(delta) => SwitcherEffect::Open {
                    selection_delta: Some(delta),
                },
                _ => SwitcherEffect::None,
            };
        }

        match action {
            InputAction::EditSearch(command) if self.settings.typed_search => {
                self.edit_search(command)
            }
            InputAction::SearchNavigation { command, modified } if self.settings.typed_search => {
                self.navigate_search(command, modified)
            }
            InputAction::MouseWheel(delta, _) => {
                self.switcher.select_next(i32::from(delta));
                SwitcherEffect::Redraw
            }
            InputAction::Switch(delta) | InputAction::CycleSelection(delta) => {
                self.switcher.select_next(delta);
                SwitcherEffect::Redraw
            }
            InputAction::Navigate(delta) => {
                self.switcher.select_bounded(delta);
                SwitcherEffect::Redraw
            }
            InputAction::SelectFirst => {
                self.switcher.select_first();
                SwitcherEffect::Redraw
            }
            InputAction::SelectLast => {
                self.switcher.select_last();
                SwitcherEffect::Redraw
            }
            InputAction::DismissOverlay => {
                self.visible = false;
                self.mouse_selection = MouseSelection::Inactive;
                self.release_pinned = false;
                SwitcherEffect::Hide
            }
            InputAction::CloseSelected => self.command(WindowCommand::Close),
            InputAction::WindowCommand(command) => self.command(command),
            InputAction::NumberKey { text, .. } if self.filter_visible() => {
                if let Some(character) = text {
                    self.switcher.append_filter_character(character);
                    return SwitcherEffect::Redraw;
                }
                SwitcherEffect::None
            }
            InputAction::NumberKey { position, .. }
            | InputAction::ActivateVisiblePosition(position) => {
                if self.switcher.select_visible_position(position) {
                    self.activate_selected()
                } else {
                    SwitcherEffect::None
                }
            }
            InputAction::ActivateSelected => self.activate_selected(),
            InputAction::RightButtonPressed => {
                self.mouse_selection = MouseSelection::Inactive;
                SwitcherEffect::None
            }
            InputAction::MouseWheelReleased if self.mouse_switching() => {
                self.mouse_selection = MouseSelection::Inactive;
                self.activate_from_release()
            }
            InputAction::AltReleased
                if self.settings.release_alt_switches && !self.release_pinned =>
            {
                self.activate_from_release()
            }
            InputAction::AppendSearchCharacter(character) if self.settings.typed_search => {
                self.switcher.append_filter_character(character);
                SwitcherEffect::Redraw
            }
            InputAction::BackspaceSearch if self.settings.typed_search => {
                self.switcher.backspace_filter();
                SwitcherEffect::Redraw
            }
            InputAction::AltReleased
            | InputAction::OverlayWheel(_, _)
            | InputAction::MouseWheelReleased
            | InputAction::AppendSearchCharacter(_)
            | InputAction::BackspaceSearch
            | InputAction::EditSearch(_)
            | InputAction::SearchNavigation { .. } => SwitcherEffect::None,
        }
    }

    fn navigate_search(
        &mut self,
        command: crate::text_edit::TextCommand,
        modified: bool,
    ) -> SwitcherEffect {
        if !self.switcher.filter().is_empty() && modified {
            self.release_pinned = true;
            self.mouse_selection = MouseSelection::Pinned;
        }
        self.edit_search(command)
    }

    fn track_switch_gesture(&mut self, action: InputAction) {
        if !self.visible {
            self.mouse_selection = if matches!(action, InputAction::MouseWheel(_, _)) {
                MouseSelection::Active
            } else {
                MouseSelection::Inactive
            };
        } else if matches!(action, InputAction::MouseWheel(_, _)) {
            self.start_mouse_wheel();
        }
        if matches!(action, InputAction::Switch(_)) {
            self.release_pinned = false;
            self.mouse_selection = MouseSelection::Inactive;
        }
    }

    fn edit_search(&mut self, command: crate::text_edit::TextCommand) -> SwitcherEffect {
        use crate::text_edit::TextCommand as C;
        if self.switcher.filter().is_empty() {
            match command {
                C::Left
                | C::SelectLeft
                | C::WordLeft
                | C::SelectWordLeft
                | C::Right
                | C::SelectRight
                | C::WordRight
                | C::SelectWordRight => {
                    self.switcher.select_bounded(
                        if matches!(
                            command,
                            C::Left | C::SelectLeft | C::WordLeft | C::SelectWordLeft
                        ) {
                            -1
                        } else {
                            1
                        },
                    );
                    return SwitcherEffect::Redraw;
                }
                C::Start | C::SelectStart | C::End | C::SelectEnd => {
                    if matches!(command, C::Start | C::SelectStart) {
                        self.switcher.select_first();
                    } else {
                        self.switcher.select_last();
                    }
                    return SwitcherEffect::Redraw;
                }
                _ => {}
            }
        }
        if self.switcher.filter.command(command) {
            self.switcher.apply_filter();
        }
        SwitcherEffect::Redraw
    }
    fn activate_from_release(&mut self) -> SwitcherEffect {
        if self.context_menu_open() {
            SwitcherEffect::None
        } else {
            self.activate_selected()
        }
    }

    fn activate_selected(&mut self) -> SwitcherEffect {
        let Some(target) = self.switcher.selected_task().map(|task| task.window_handle) else {
            return SwitcherEffect::None;
        };
        self.visible = false;
        self.mouse_selection = MouseSelection::Inactive;
        self.release_pinned = false;
        SwitcherEffect::Activate(target)
    }

    #[must_use]
    pub const fn mouse_switching(&self) -> bool {
        matches!(self.mouse_selection, MouseSelection::Active)
    }

    fn start_mouse_wheel(&mut self) {
        if !matches!(self.mouse_selection, MouseSelection::Pinned) {
            self.mouse_selection = MouseSelection::Active;
            self.release_pinned = false;
        }
    }

    fn command(&self, command: WindowCommand) -> SwitcherEffect {
        self.switcher
            .selected_task()
            .map(WindowTarget::from_task)
            .map_or(SwitcherEffect::None, |target| target.command(command))
    }
}

impl Switcher {
    fn is_empty(&self) -> bool {
        self.all_tasks.is_empty()
    }

    pub(crate) fn set_tasks(&mut self, tasks: impl IntoIterator<Item = SwitchTask>) {
        self.replace_tasks(tasks);
        self.select_first();
    }

    pub fn refresh_tasks(&mut self, tasks: impl IntoIterator<Item = SwitchTask>) {
        let selected_handle = self.selected_task().map(|task| task.window_handle);
        let selected_index = self.selected_visible_index;
        self.replace_tasks(tasks);
        self.restore_selection(selected_handle, selected_index);
    }

    fn replace_tasks(&mut self, tasks: impl IntoIterator<Item = SwitchTask>) {
        self.all_tasks.clear();
        self.all_tasks.extend(tasks);
        self.rebuild_visible_indices();
    }

    #[cfg(test)]
    fn set_filter(&mut self, filter: &str) {
        if self.filter.text() != filter {
            self.filter.reset(filter);
            self.apply_filter();
        }
    }

    fn clear_filter(&mut self) {
        self.filter.reset("");
        self.apply_filter();
    }

    pub(crate) fn append_filter_character(&mut self, value: char) {
        self.filter.insert(value.encode_utf8(&mut [0; 4]));
        self.apply_filter();
    }

    pub(crate) fn backspace_filter(&mut self) {
        if self
            .filter
            .command(crate::text_edit::TextCommand::Backspace)
        {
            self.apply_filter();
        }
    }

    #[must_use]
    pub fn contains_window_handle(&self, window_handle: isize) -> bool {
        self.all_tasks
            .iter()
            .any(|task| task.window_handle == window_handle)
    }

    pub(crate) fn visible_tasks(&self) -> impl Iterator<Item = &SwitchTask> {
        self.visible_indices
            .iter()
            .filter_map(|index| self.all_tasks.get(*index))
    }

    pub fn positioned_visible_tasks(&self) -> impl Iterator<Item = (usize, &SwitchTask)> {
        self.visible_tasks()
            .enumerate()
            .map(|(index, task)| (index.saturating_add(1), task))
    }

    #[must_use]
    pub fn task_count(&self) -> usize {
        self.all_tasks.len()
    }

    #[must_use]
    pub fn visible_task_count(&self) -> usize {
        self.visible_indices.len()
    }

    #[must_use]
    pub fn filter(&self) -> &str {
        self.filter.text()
    }

    #[must_use]
    pub const fn filter_editor(&self) -> &crate::text_edit::QueryText {
        &self.filter
    }

    #[must_use]
    pub fn selected_task(&self) -> Option<&SwitchTask> {
        let task_index = *self.visible_indices.get(self.selected_visible_index?)?;
        self.all_tasks.get(task_index)
    }

    #[must_use]
    pub(crate) const fn selected_visible_index(&self) -> Option<usize> {
        self.selected_visible_index
    }

    pub(crate) fn select_next(&mut self, delta: i32) {
        self.pinned_visible_start = None;
        let count = self.visible_indices.len();
        if count == 0 {
            self.selected_visible_index = None;
            return;
        }

        let current = self.selected_visible_index.unwrap_or_else(|| {
            if delta >= 0 {
                count.saturating_sub(1)
            } else {
                0
            }
        });
        self.selected_visible_index = step_index(current, delta, count, |current, delta, count| {
            (current + delta).rem_euclid(count)
        });
    }

    pub(crate) fn select_bounded(&mut self, delta: i32) {
        self.pinned_visible_start = None;
        let count = self.visible_indices.len();
        if count == 0 {
            self.selected_visible_index = None;
            return;
        }

        let last = count.saturating_sub(1);
        let current = self
            .selected_visible_index
            .unwrap_or(if delta >= 0 { 0 } else { last });
        self.selected_visible_index = step_index(current, delta, last, |current, delta, last| {
            current.saturating_add(delta).clamp(0, last)
        });
    }

    #[must_use]
    pub fn visible_range(&self, visible_rows: usize) -> std::ops::Range<usize> {
        if visible_rows == 0 {
            return 0..0;
        }
        let count = self.visible_indices.len();
        let selected = self.selected_visible_index.unwrap_or_default();
        let max_start = count.saturating_sub(visible_rows);
        let centered_start = selected.saturating_sub(visible_rows / 2).min(max_start);
        let start = self
            .pinned_visible_start
            .map_or(centered_start, |start| start.min(max_start));
        start..start.saturating_add(visible_rows).min(count)
    }

    pub(crate) fn pin_visible_range(&mut self, visible_rows: usize) {
        self.pinned_visible_start = Some(self.visible_range(visible_rows).start);
    }

    pub fn select_visible_position(&mut self, one_based_position: usize) -> bool {
        let Some(index) = one_based_position.checked_sub(1) else {
            return false;
        };
        if index >= self.visible_indices.len() {
            return false;
        }

        self.selected_visible_index = Some(index);
        true
    }

    pub(crate) fn select_first(&mut self) {
        self.pinned_visible_start = None;
        self.selected_visible_index = (!self.visible_indices.is_empty()).then_some(0);
    }

    pub(crate) fn select_last(&mut self) {
        self.pinned_visible_start = None;
        self.selected_visible_index = self.visible_indices.len().checked_sub(1);
    }

    fn apply_filter(&mut self) {
        self.rebuild_visible_indices();
        self.select_first();
    }

    fn restore_selection(
        &mut self,
        window_handle: Option<isize>,
        previous_visible_index: Option<usize>,
    ) {
        if self.visible_indices.is_empty() {
            self.selected_visible_index = None;
            return;
        }
        if let Some(window_handle) = window_handle
            && let Some(index) = self.visible_index_for_handle(window_handle)
        {
            self.selected_visible_index = Some(index);
            return;
        }
        let last = self.visible_indices.len().saturating_sub(1);
        self.selected_visible_index = Some(previous_visible_index.unwrap_or(0).min(last));
    }

    fn visible_index_for_handle(&self, window_handle: isize) -> Option<usize> {
        self.visible_indices.iter().position(|task_index| {
            self.all_tasks
                .get(*task_index)
                .is_some_and(|task| task.window_handle == window_handle)
        })
    }

    fn rebuild_visible_indices(&mut self) {
        let normalized = self.filter.text().trim().to_lowercase();
        self.visible_indices.clear();
        for (index, task) in self.all_tasks.iter().enumerate() {
            if normalized.is_empty()
                || task.number.to_string().contains(&normalized)
                || task.title.to_lowercase().contains(&normalized)
                || task.process_name.to_lowercase().contains(&normalized)
                || task.app_name().to_lowercase().contains(&normalized)
            {
                self.visible_indices.push(index);
            }
        }
    }
}

/// The first of `shown` entries to draw out of `total` so that `selected` is in view, moving
/// the previous start only as far as needed. A pointer resting on a row therefore never makes
/// the list scroll under it.
#[must_use]
fn scroll_into_view(start: usize, selected: usize, total: usize, shown: usize) -> usize {
    let start = start.min(total.saturating_sub(shown));
    if selected < start {
        selected
    } else if shown > 0 && selected >= start + shown {
        selected + 1 - shown
    } else {
        start
    }
}

/// Steps in signed arithmetic, so `apply` can wrap or clamp a step that goes below zero against
/// `bound` before the result becomes an index again.
fn step_index(
    current: usize,
    delta: i32,
    bound: usize,
    apply: impl FnOnce(isize, isize, isize) -> isize,
) -> Option<usize> {
    let current = isize::try_from(current).unwrap_or_default();
    let delta = isize::try_from(delta).unwrap_or_default();
    let bound = isize::try_from(bound).unwrap_or(isize::MAX);
    usize::try_from(apply(current, delta, bound)).ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn scrolling_into_view_moves_only_as_far_as_needed() {
        assert_eq!(scroll_into_view(0, 3, 10, 5), 0);
        assert_eq!(scroll_into_view(0, 5, 10, 5), 1);
        assert_eq!(scroll_into_view(4, 2, 10, 5), 2);
        assert_eq!(scroll_into_view(8, 9, 10, 5), 5);
        assert_eq!(scroll_into_view(3, 1, 2, 5), 0);
    }

    #[test]
    fn query_navigation_stays_pinned_until_a_new_mouse_wheel_gesture() {
        use super::*;
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open([SwitchTask::new(1, 10, "One", "one")], None);
        for character in "One".chars() {
            let _edit = session.handle_input(InputAction::AppendSearchCharacter(character));
        }
        let _navigation = session.handle_input(InputAction::SearchNavigation {
            command: crate::text_edit::TextCommand::SelectLeft,
            modified: true,
        });
        let _press = session.handle_input(InputAction::RightButtonPressed);
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::None,
            "an ordinary right press cannot revive cancelled keyboard completion"
        );
        assert!(session.is_visible());
        let _wheel = session.handle_gesture_wheel(WheelBehavior::SelectWindow, -120, 3);
        assert_eq!(
            session.handle_input(InputAction::MouseWheelReleased),
            SwitcherEffect::Activate(10)
        );
    }

    #[test]
    fn experimental_mouse_actions_open_step_and_activate_only_their_own_session() {
        use super::*;
        use crate::hook_flags::{HookFlags, decode_action, encode_action};
        use crate::input::{HookSettings, HookState, MouseEvent};

        let settings = HookSettings {
            right_button_wheel_switching: true,
            ..HookSettings::default()
        };
        let mut hook = HookState::default();
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        let flags = HookFlags::new();
        let mut activated = None;
        for event in [
            MouseEvent::RightButtonPressed,
            MouseEvent::Wheel(-120, (0, 0)),
            MouseEvent::Wheel(-120, (0, 0)),
            MouseEvent::RightButtonReleased,
        ] {
            let outcome = hook.process_mouse(event, settings);
            for action in outcome.actions() {
                let (wparam, lparam) = encode_action(action, flags.load());
                assert!(flags.action_is_current(wparam));
                let Some(action) = decode_action(wparam, lparam) else {
                    panic!("mouse action roundtrip failed");
                };
                match session.handle_input(action) {
                    SwitcherEffect::Open { selection_delta } => {
                        session.open(
                            [
                                SwitchTask::new(1, 10, "One", "one"),
                                SwitchTask::new(2, 20, "Two", "two"),
                                SwitchTask::new(3, 30, "Three", "three"),
                            ],
                            selection_delta,
                        );
                        assert!(
                            !session.open_context_menu(),
                            "the physical button release must not open the overlay menu"
                        );
                    }
                    SwitcherEffect::Redraw => {}
                    SwitcherEffect::Activate(target) => activated = Some(target),
                    other => panic!("unexpected mouse effect: {other:?}"),
                }
            }
        }
        assert_eq!(activated, Some(30));
        assert!(!session.is_visible());
        assert!(!session.mouse_switching());
        session.open([SwitchTask::new(1, 10, "One", "one")], None);
        assert_eq!(
            session.handle_input(InputAction::MouseWheelReleased),
            SwitcherEffect::None
        );
        assert!(
            session.is_visible(),
            "a stray RMB release must not complete a keyboard session"
        );
        assert!(session.open_context_menu());
    }

    #[test]
    fn cancelling_a_mouse_session_never_commits_on_release() {
        use super::*;
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        assert!(matches!(
            session.handle_input(InputAction::MouseWheel(-1, (0, 0))),
            SwitcherEffect::Open { .. }
        ));
        session.open([SwitchTask::new(1, 10, "One", "one")], None);
        assert_eq!(
            session.handle_input(InputAction::DismissOverlay),
            SwitcherEffect::Hide
        );
        assert!(!session.mouse_switching());
        assert_eq!(
            session.handle_input(InputAction::MouseWheelReleased),
            SwitcherEffect::None
        );
    }

    use super::*;

    fn opening_selection(
        tasks: Vec<SwitchTask>,
        foreground: isize,
        owner: isize,
        delta: i32,
    ) -> SwitcherEffect {
        let anchor = foreground_task(&tasks, &[foreground, owner]);
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open_relative_to(tasks, Some(delta), anchor, |_| false);
        session.handle_input(InputAction::AltReleased)
    }

    fn listed_windows() -> Vec<SwitchTask> {
        vec![
            SwitchTask::new(1, 10, "Owned application window", "app"),
            SwitchTask::new(2, 20, "Owner", "app"),
            SwitchTask::new(3, 30, "Other application", "other"),
        ]
    }

    #[test]
    fn listed_owned_foreground_keeps_its_own_cycling_anchor() {
        for (direction, expected) in [(1, 20), (-1, 30)] {
            assert_eq!(
                opening_selection(listed_windows(), 10, 20, direction),
                SwitcherEffect::Activate(expected),
            );
        }
    }

    #[test]
    fn excluded_modal_foreground_falls_back_to_its_listed_owner() {
        for (direction, expected) in [(1, 30), (-1, 10)] {
            assert_eq!(
                opening_selection(listed_windows(), 99, 20, direction),
                SwitcherEffect::Activate(expected),
            );
        }
    }

    #[test]
    fn unavailable_owner_does_not_discard_a_listed_foreground() {
        assert_eq!(
            opening_selection(listed_windows(), 20, 0, 1),
            SwitcherEffect::Activate(30),
        );
    }

    #[test]
    fn missing_foreground_and_owner_leave_the_existing_fallback() {
        for (foreground, owner) in [(0, 0), (98, 99)] {
            assert_eq!(
                opening_selection(listed_windows(), foreground, owner, 1),
                SwitcherEffect::Activate(20),
            );
        }
        assert_eq!(foreground_task(&[], &[]), None);
    }

    #[test]
    fn initial_cycle_skips_owners_that_activate_the_foreground_popup() {
        use crate::activation::activation_target;

        for (direction, handles) in [(1, [10, 20, 30, 40]), (-1, [10, 40, 30, 20])] {
            let resolve =
                |handle| activation_target(handle, if handle == 40 { 30 } else { handle }, true);
            let mut session = SwitcherSession::new(SwitcherSessionSettings {
                typed_search: true,
                release_alt_switches: true,
            });
            session.open_relative_to(
                handles
                    .into_iter()
                    .enumerate()
                    .map(|(index, handle)| SwitchTask::new(index + 1, handle, "Task", "app")),
                Some(direction),
                Some(30),
                |handle| resolve(handle) == 30,
            );
            let SwitcherEffect::Activate(selected) = session.handle_input(InputAction::AltReleased)
            else {
                panic!("Alt release did not activate the selection");
            };
            assert_eq!(
                resolve(selected),
                10,
                "opening selected an owner that returned to foreground"
            );
        }
    }

    #[test]
    fn initial_distinct_selection_preserves_excluded_modal_activation() {
        use crate::activation::activation_target;

        let resolve = |handle| activation_target(handle, if handle == 20 { 10 } else { 30 }, true);
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open_relative_to(
            [
                SwitchTask::new(1, 20, "Current owner", "app"),
                SwitchTask::new(2, 40, "Other owner", "other"),
            ],
            Some(1),
            Some(20),
            |handle| resolve(handle) == 10,
        );
        let SwitcherEffect::Activate(selected) = session.handle_input(InputAction::AltReleased)
        else {
            panic!("Alt release did not activate the selection");
        };
        assert_eq!(selected, 40);
        assert_eq!(
            resolve(selected),
            30,
            "a different app must retain its visible modal target"
        );
    }

    #[test]
    fn initial_cycle_finishes_when_every_row_returns_to_foreground() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        let mut queries = 0;
        session.open_relative_to(tasks(), Some(1), Some(10), |_| {
            queries += 1;
            assert!(queries <= 2, "aliases caused an unbounded opening loop");
            true
        });
        assert!(session.is_visible());
        assert!(matches!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::Activate(_)
        ));
    }

    #[test]
    fn first_tab_cycles_from_the_foreground_below_topmost_windows() {
        for (direction, expected) in [(1, 30), (-1, 10)] {
            let mut session = SwitcherSession::new(SwitcherSessionSettings {
                typed_search: true,
                release_alt_switches: true,
            });
            session.open_relative_to(
                [
                    SwitchTask::new(1, 10, "Topmost player", "player"),
                    SwitchTask::new(2, 20, "Current editor", "editor"),
                    SwitchTask::new(3, 30, "Previous browser", "browser"),
                ],
                Some(direction),
                Some(20),
                |_| false,
            );
            assert_eq!(
                session.handle_input(InputAction::AltReleased),
                SwitcherEffect::Activate(expected),
            );
        }
    }

    #[test]
    fn foreground_anchor_preserves_unlisted_and_preview_opening_behavior() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        for (delta, foreground, expected) in [
            (Some(1), None, 20),
            (Some(1), Some(99), 20),
            (None, Some(20), 10),
        ] {
            session.open_relative_to(tasks(), delta, foreground, |_| false);
            assert_eq!(
                session
                    .switcher()
                    .selected_task()
                    .map(|task| task.window_handle),
                Some(expected),
            );
        }
        session.open_relative_to([], Some(1), Some(20), |_| false);
        assert!(!session.is_visible());
    }

    #[test]
    fn context_menu_keeps_its_target_while_keyboard_input_arrives() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        let identity = ProcessIdentity::new(100, 500);
        session.open(
            [
                SwitchTask::new(1, 10, "Project", "editor").with_process_identity(identity),
                SwitchTask::new(2, 20, "Different", "browser")
                    .with_process_identity(ProcessIdentity::new(200, 600)),
            ],
            None,
        );
        assert!(session.open_context_menu());
        for action in [
            InputAction::AppendSearchCharacter('d'),
            InputAction::Navigate(1),
            InputAction::ActivateVisiblePosition(2),
            InputAction::WindowCommand(WindowCommand::Terminate),
        ] {
            assert_eq!(session.handle_input(action), SwitcherEffect::None);
        }
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(10)
        );
        session.refresh_tasks([SwitchTask::new(2, 20, "Another", "another")]);
        assert!(!session.open_context_menu());
        assert_eq!(
            session.finish_context_menu(Some(WindowCommand::Terminate)),
            SwitcherEffect::Execute(WindowCommandRequest {
                command: WindowCommand::Terminate,
                window_handle: 10,
                process_identity: identity,
            })
        );
        assert!(!session.context_menu_open());
    }

    fn tasks() -> Vec<SwitchTask> {
        vec![
            SwitchTask::new(1, 10, "Project - Zed", "zed"),
            SwitchTask::new(2, 20, "Documentation", "firefox"),
        ]
    }

    #[test]
    fn session_open_switch_activate_sequence_is_explicit() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });

        assert_eq!(
            session.handle_input(InputAction::Switch(1)),
            SwitcherEffect::Open {
                selection_delta: Some(1)
            }
        );
        session.open(tasks(), Some(1));
        assert!(session.is_visible());
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(20)
        );
        assert_eq!(
            session.handle_input(InputAction::ActivateSelected),
            SwitcherEffect::Activate(20)
        );
        assert!(!session.is_visible());
    }

    #[test]
    fn empty_open_dismisses_and_allows_a_later_successful_invocation() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });

        assert_eq!(
            session.handle_input(InputAction::Switch(1)),
            SwitcherEffect::Open {
                selection_delta: Some(1)
            }
        );
        session.open([], Some(1));

        assert!(!session.is_visible());
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::None
        );
        assert_eq!(
            session.handle_input(InputAction::Switch(1)),
            SwitcherEffect::Open {
                selection_delta: Some(1)
            }
        );

        session.open(tasks(), Some(1));
        assert!(session.is_visible());
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(20)
        );
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::Activate(20)
        );
        assert!(!session.is_visible());
    }

    #[test]
    fn refreshing_the_last_task_away_dismisses_the_session() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open([SwitchTask::new(1, 10, "Last window", "app")], None);
        assert!(session.is_visible());
        assert!(session.search_active());

        session.refresh_tasks([]);

        assert!(!session.is_visible());
        assert!(!session.search_active());
    }

    #[test]
    fn refreshing_a_non_last_task_keeps_the_remaining_list_usable() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [
                SwitchTask::new(1, 10, "Keep", "keep"),
                SwitchTask::new(2, 20, "Closing", "closing"),
            ],
            None,
        );

        session.refresh_tasks([SwitchTask::new(1, 10, "Keep", "keep")]);

        assert!(session.is_visible());
        assert_eq!(session.switcher().visible_task_count(), 1);
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(10)
        );
        assert_eq!(
            session.handle_input(InputAction::Navigate(1)),
            SwitcherEffect::Redraw
        );
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(10)
        );
    }

    #[test]
    fn refresh_keeps_the_selected_window_handle() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [
                SwitchTask::new(1, 10, "First", "first"),
                SwitchTask::new(2, 20, "Second", "second"),
                SwitchTask::new(3, 30, "Third", "third"),
            ],
            None,
        );
        session.switcher_mut().select_visible_position(2);

        session.refresh_tasks([
            SwitchTask::new(1, 10, "First", "first"),
            SwitchTask::new(2, 20, "Second renamed", "second"),
            SwitchTask::new(3, 30, "Third", "third"),
        ]);

        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(20)
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
    }

    #[test]
    fn refresh_selects_the_neighbor_when_the_selected_window_disappears() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [
                SwitchTask::new(1, 10, "First", "first"),
                SwitchTask::new(2, 20, "Closing", "second"),
                SwitchTask::new(3, 30, "Third", "third"),
            ],
            None,
        );
        session.switcher_mut().select_visible_position(2);

        session.refresh_tasks([
            SwitchTask::new(1, 10, "First", "first"),
            SwitchTask::new(2, 30, "Third", "third"),
        ]);

        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(30)
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
    }

    #[test]
    fn refresh_clamps_to_the_last_visible_task_when_the_last_selection_disappears() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [
                SwitchTask::new(1, 10, "First", "first"),
                SwitchTask::new(2, 20, "Last", "second"),
            ],
            None,
        );
        session.switcher_mut().select_visible_position(2);

        session.refresh_tasks([SwitchTask::new(1, 10, "First", "first")]);

        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(10)
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
    }

    #[test]
    fn refresh_keeps_a_filtered_selection_by_window_handle() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [
                SwitchTask::new(1, 10, "Keep notes", "notes"),
                SwitchTask::new(2, 20, "Keep editor", "editor"),
                SwitchTask::new(3, 30, "Other", "browser"),
            ],
            None,
        );
        assert_eq!(
            session.handle_input(InputAction::AppendSearchCharacter('k')),
            SwitcherEffect::Redraw
        );
        session.switcher_mut().select_visible_position(2);

        session.refresh_tasks([
            SwitchTask::new(1, 10, "Keep notes", "notes"),
            SwitchTask::new(2, 20, "Keep editor", "editor"),
            SwitchTask::new(3, 30, "Other", "browser"),
        ]);

        assert_eq!(session.switcher().visible_task_count(), 2);
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(20)
        );
    }

    #[test]
    fn refresh_falls_back_when_a_filtered_selection_disappears() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [
                SwitchTask::new(1, 10, "Keep notes", "notes"),
                SwitchTask::new(2, 20, "Keep editor", "editor"),
                SwitchTask::new(3, 30, "Keep terminal", "terminal"),
                SwitchTask::new(4, 40, "Other", "browser"),
            ],
            None,
        );
        assert_eq!(
            session.handle_input(InputAction::AppendSearchCharacter('k')),
            SwitcherEffect::Redraw
        );
        session.switcher_mut().select_visible_position(2);

        session.refresh_tasks([
            SwitchTask::new(1, 10, "Keep notes", "notes"),
            SwitchTask::new(2, 30, "Keep terminal", "terminal"),
            SwitchTask::new(3, 40, "Other", "browser"),
        ]);

        assert_eq!(session.switcher().visible_task_count(), 2);
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(30)
        );
    }

    #[test]
    fn switcher_still_lists_search_filtered_windows() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());
        switcher.set_filter("q");

        assert_eq!(switcher.visible_task_count(), 0);
        assert!(switcher.contains_window_handle(10));
        assert!(switcher.contains_window_handle(20));
        assert!(!switcher.contains_window_handle(99));
    }

    #[test]
    fn refreshing_tasks_keeps_an_unmatched_search_session_open() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(tasks(), None);
        assert_eq!(
            session.handle_input(InputAction::AppendSearchCharacter('q')),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().visible_task_count(), 0);

        session.refresh_tasks(tasks());

        assert!(session.is_visible());
        assert_eq!(session.switcher().visible_task_count(), 0);
    }

    #[test]
    fn session_release_activation_requires_setting_and_clear_context_menu() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(tasks(), None);

        assert!(session.open_context_menu());
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::None
        );
        assert!(session.is_visible());

        assert_eq!(session.finish_context_menu(None), SwitcherEffect::None);
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::Activate(10)
        );
        assert!(!session.is_visible());
    }

    #[test]
    fn session_commands_capture_the_selected_process_identity() {
        let identity = ProcessIdentity::new(42, 9001);
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [SwitchTask::new(1, 20, "Selected", "editor").with_process_identity(identity)],
            None,
        );

        assert_eq!(
            session.handle_input(InputAction::WindowCommand(WindowCommand::Terminate)),
            SwitcherEffect::Execute(WindowCommandRequest {
                command: WindowCommand::Terminate,
                window_handle: 20,
                process_identity: identity,
            })
        );
    }

    #[test]
    fn reopening_session_clears_search_and_replaces_tasks() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(tasks(), None);
        assert_eq!(
            session.handle_input(InputAction::AppendSearchCharacter('z')),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().visible_task_count(), 1);

        session.open(
            [
                SwitchTask::new(1, 30, "Terminal", "terminal"),
                SwitchTask::new(2, 40, "Files", "explorer"),
            ],
            None,
        );

        assert_eq!(session.switcher().visible_task_count(), 2);
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(30)
        );
    }

    #[test]
    fn setting_tasks_selects_first_task() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());

        assert_eq!(switcher.visible_task_count(), 2);
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(10)
        );
    }

    #[test]
    fn row_labels_keep_document_names_and_hide_repeated_app_names() {
        let paint = SwitchTask::new(1, 1, "Lisbon - Paint", "mspaint");
        assert_eq!(paint.row_labels(true), ("Lisbon", Some("Paint")));
        assert_eq!(paint.row_labels(false), ("Lisbon - Paint", None));
        let folder = SwitchTask::new(2, 2, "My - Pictures - File Explorer", "explorer");
        assert_eq!(
            folder.row_labels(true),
            ("My - Pictures", Some("File Explorer"))
        );
        let zed = SwitchTask::new(3, 3, "switcher.rs | AltTabio", "zed");
        assert_eq!(
            zed.row_labels(true),
            ("switcher.rs | AltTabio", Some("Zed"))
        );
        let mut switcher = Switcher::default();
        switcher.set_tasks([paint, folder, zed]);
        switcher.set_filter("file explorer");
        assert_eq!(switcher.selected_task().map(|t| t.window_handle), Some(2));
    }

    #[test]
    fn numbers_follow_the_scrolled_viewport_and_search_still_accepts_digits() {
        let mut session = long_list_session();
        let _effect = session.handle_mouse_wheel(WheelBehavior::ScrollList, -360, 6);
        let start = session.switcher().visible_range(6).start;
        assert!(start > 0);
        let key = InputAction::NumberKey {
            position: 2,
            text: Some('2'),
        };
        assert_eq!(
            session.handle_viewport_input(key, 6),
            SwitcherEffect::Activate(isize::try_from(start + 2).unwrap_or_default())
        );
        let mut session = long_list_session();
        let _effect = session.handle_input(InputAction::AppendSearchCharacter('a'));
        let _effect = session.handle_viewport_input(key, 6);
        assert_eq!(session.switcher().filter(), "a2");
    }

    #[test]
    fn filter_matches_number_title_and_process_case_insensitively() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());

        for (filter, expected_handle) in [("2", 20), ("DOC", 20), ("FIREFOX", 20)] {
            switcher.set_filter(filter);
            assert_eq!(
                switcher
                    .visible_tasks()
                    .next()
                    .map(|task| task.window_handle),
                Some(expected_handle)
            );
            assert_eq!(switcher.visible_task_count(), 1);
        }
    }

    #[test]
    fn filtered_tasks_are_numbered_by_their_visible_shortcut_positions() {
        let mut switcher = Switcher::default();
        switcher.set_tasks([
            SwitchTask::new(1, 10, "Match first", "editor"),
            SwitchTask::new(2, 20, "Unrelated", "browser"),
            SwitchTask::new(3, 30, "Match last", "terminal"),
        ]);
        switcher.set_filter("match");

        assert_eq!(
            switcher
                .positioned_visible_tasks()
                .map(|(position, task)| (position, task.number, task.window_handle))
                .collect::<Vec<_>>(),
            vec![(1, 1, 10), (2, 3, 30)]
        );
        assert!(switcher.select_visible_position(2));
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(30)
        );
    }

    #[test]
    fn filter_matches_unicode_window_metadata_case_insensitively() {
        let mut switcher = Switcher::default();
        switcher.set_tasks([
            SwitchTask::new(1, 10, "КАЛЬКУЛЯТОР", "CalculatorApp"),
            SwitchTask::new(2, 20, "Notes", "Notepad"),
        ]);

        switcher.set_filter("кальк");

        assert_eq!(switcher.visible_task_count(), 1);
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(10)
        );
    }

    #[test]
    fn selection_wraps_in_both_directions() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());

        switcher.select_next(-1);
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(20)
        );
        switcher.select_next(1);
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(10)
        );
    }

    #[test]
    fn bounded_navigation_stops_at_first_and_last_task() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());

        switcher.select_bounded(-1);
        assert_eq!(switcher.selected_visible_index(), Some(0));

        switcher.select_bounded(1);
        assert_eq!(switcher.selected_visible_index(), Some(1));
        switcher.select_bounded(1);
        assert_eq!(switcher.selected_visible_index(), Some(1));
    }

    #[test]
    fn wheel_over_the_list_preserves_selection_and_scrolls_the_viewport() {
        let mut session = long_list_session();
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::ScrollList, -120, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
        assert_eq!(session.switcher().visible_range(5), 1..6);
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::ScrollList, -2400, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().visible_range(5), 15..20);
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::ScrollList, -120, 5),
            SwitcherEffect::None
        );
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::Activate(1)
        );
    }

    #[test]
    fn preview_wheel_recovers_selection_after_list_scrolling() {
        let mut session = long_list_session();
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::ScrollList, -1200, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().visible_range(5), 10..15);
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
        assert_eq!(session.switcher().visible_range(5), 1..6);
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::Activate(2)
        );
    }

    #[test]
    fn partial_wheel_deltas_do_not_cross_between_panes() {
        let mut session = long_list_session();
        for behavior in [WheelBehavior::ScrollList, WheelBehavior::SelectWindow] {
            assert_eq!(
                session.handle_mouse_wheel(behavior, -60, 5),
                SwitcherEffect::None
            );
        }
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -60, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
        assert_eq!(session.switcher().visible_range(5), 0..5);
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::ScrollList, -60, 5),
            SwitcherEffect::None
        );
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::ScrollList, -60, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().visible_range(5), 1..6);
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
    }

    #[test]
    fn gesture_wheel_respects_the_list_and_keeps_release_activation() {
        let mut session = long_list_session();
        assert!(!session.mouse_switching());
        assert_eq!(
            session.handle_gesture_wheel(WheelBehavior::ScrollList, -120, 5),
            SwitcherEffect::Redraw
        );
        assert!(session.mouse_switching());
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
        assert_eq!(session.switcher().visible_range(5), 1..6);
        assert_eq!(
            session.handle_input(InputAction::MouseWheelReleased),
            SwitcherEffect::Activate(1)
        );
    }

    #[test]
    fn high_resolution_wheel_deltas_accumulate_without_skipping_rows() {
        let mut session = long_list_session();
        for _ in 0..14 {
            assert_eq!(
                session.handle_mouse_wheel(WheelBehavior::SelectWindow, -8, 5),
                SwitcherEffect::None
            );
        }
        assert_eq!(session.switcher().visible_range(5), 0..5);
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -8, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -240, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(3));
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, 60, 5),
            SwitcherEffect::None
        );
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -60, 5),
            SwitcherEffect::None
        );
        assert_eq!(session.switcher().visible_range(5), 0..5);
        assert_eq!(session.switcher().selected_visible_index(), Some(3));
    }

    #[test]
    fn wheel_selection_becomes_the_alt_release_target() {
        let mut session = long_list_session();
        assert!(session.switcher_mut().select_visible_position(2));

        for _ in 0..15 {
            assert_eq!(
                session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
                SwitcherEffect::Redraw
            );
        }

        assert_eq!(session.switcher().selected_visible_index(), Some(16));
        assert_eq!(session.switcher().visible_range(5), 12..17);
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::Activate(17)
        );
    }

    #[test]
    fn wheel_selection_does_not_recenter_a_hovered_list() {
        let mut session = long_list_session();
        assert!(session.switcher_mut().select_visible_position(8));
        session.switcher_mut().pin_visible_range(5);
        assert!(session.switcher_mut().select_visible_position(6));
        assert_eq!(session.switcher().visible_range(5), 5..10);

        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
            SwitcherEffect::Redraw
        );

        assert_eq!(session.switcher().selected_visible_index(), Some(6));
        assert_eq!(session.switcher().visible_range(5), 5..10);
    }

    #[test]
    fn wheel_selection_stops_at_each_end_and_scrolls_only_at_visible_edges() {
        let mut session = long_list_session();
        let rows = 5;

        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, 120, rows),
            SwitcherEffect::None
        );
        for selected in 1_usize..20 {
            assert_eq!(
                session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, rows),
                SwitcherEffect::Redraw
            );
            assert_eq!(session.switcher().selected_visible_index(), Some(selected));
            let start = selected.saturating_sub(rows - 1);
            assert_eq!(session.switcher().visible_range(rows), start..start + rows);
        }
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, rows),
            SwitcherEffect::None
        );
        for selected in (0..19).rev() {
            assert_eq!(
                session.handle_mouse_wheel(WheelBehavior::SelectWindow, 120, rows),
                SwitcherEffect::Redraw
            );
            assert_eq!(session.switcher().selected_visible_index(), Some(selected));
            let start = selected.min(15);
            assert_eq!(session.switcher().visible_range(rows), start..start + rows);
        }
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, 120, rows),
            SwitcherEffect::None
        );
    }

    #[test]
    fn keyboard_navigation_continues_from_the_wheel_selection() {
        let mut session = long_list_session();
        for _ in 0..10 {
            assert_eq!(
                session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
                SwitcherEffect::Redraw
            );
        }
        assert_eq!(session.switcher().selected_visible_index(), Some(10));
        assert_eq!(session.switcher().visible_range(5), 6..11);

        assert_eq!(
            session.handle_input(InputAction::Navigate(1)),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(11));
        assert_eq!(session.switcher().visible_range(5), 9..14);
    }

    #[test]
    fn clicking_a_row_after_wheel_selection_activates_the_clicked_window() {
        use crate::task_list_hit::{TaskListHit, hit_test_pixels};

        let mut session = long_list_session();
        for _ in 0..5 {
            assert_eq!(
                session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 2),
                SwitcherEffect::Redraw
            );
        }
        assert_eq!(session.switcher().selected_visible_index(), Some(5));
        assert_eq!(session.switcher().visible_range(2), 4..6);
        let hit = hit_test_pixels(
            session.switcher_mut(),
            (900, 210),
            (100, 95),
            96,
            crate::overlay_layout::ListStyle {
                numbers: false,
                compact: false,
                search: true,
                preview: true,
                scale: crate::settings::ListScale::Normal,
            },
        );
        assert_eq!(hit, Some(TaskListHit::Task(5)));
        assert_eq!(
            session.handle_input(InputAction::ActivateVisiblePosition(5)),
            SwitcherEffect::Activate(5)
        );
    }

    #[test]
    fn mouse_wheel_ignores_zero_delta_and_cannot_navigate_a_menu_or_hidden_overlay() {
        let mut session = long_list_session();
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, 0, 5),
            SwitcherEffect::None
        );
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 0),
            SwitcherEffect::None
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(0));

        assert!(session.open_context_menu());
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
            SwitcherEffect::None
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
        assert_eq!(session.finish_context_menu(None), SwitcherEffect::None);

        session.hide();
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
            SwitcherEffect::None
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
    }

    #[test]
    fn wheel_selects_only_matching_windows_even_when_the_list_fits() {
        let mut session = long_list_session();
        session.open(
            [
                SwitchTask::new(1, 10, "Editor first", "editor"),
                SwitchTask::new(2, 20, "Browser", "browser"),
                SwitchTask::new(3, 30, "Editor second", "editor"),
            ],
            None,
        );
        session.replace_filter_selection("Editor");
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
        assert_eq!(session.switcher().visible_range(5), 0..2);
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -120, 5),
            SwitcherEffect::None
        );
        assert_eq!(
            session.handle_input(InputAction::AltReleased),
            SwitcherEffect::Activate(30)
        );
    }

    #[test]
    fn wheel_remainder_does_not_carry_between_sessions() {
        let mut session = long_list_session();
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -60, 5),
            SwitcherEffect::None
        );
        session.hide();
        session.open(tasks(), None);
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -60, 5),
            SwitcherEffect::None
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(0));
        assert_eq!(
            session.handle_mouse_wheel(WheelBehavior::SelectWindow, -60, 5),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().selected_visible_index(), Some(1));
    }

    fn long_list_session() -> SwitcherSession {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            (1..=20).map(|number| {
                SwitchTask::new(
                    number,
                    isize::try_from(number).unwrap_or_default(),
                    "Task",
                    "process",
                )
            }),
            None,
        );
        session
    }

    #[test]
    fn steps_of_any_size_wrap_or_clamp_into_the_list() {
        let mut switcher = Switcher::default();
        switcher.set_tasks([
            SwitchTask::new(1, 10, "First", "first"),
            SwitchTask::new(2, 20, "Second", "second"),
            SwitchTask::new(3, 30, "Third", "third"),
        ]);

        switcher.select_next(-4);
        assert_eq!(switcher.selected_visible_index(), Some(2));
        switcher.select_next(i32::MAX);
        assert_eq!(switcher.selected_visible_index(), Some(0));
        switcher.select_next(i32::MIN);
        assert_eq!(switcher.selected_visible_index(), Some(1));

        switcher.select_bounded(i32::MAX);
        assert_eq!(switcher.selected_visible_index(), Some(2));
        switcher.select_bounded(i32::MIN);
        assert_eq!(switcher.selected_visible_index(), Some(0));
    }

    #[test]
    fn bounded_navigation_keeps_the_selection_in_the_visible_range() {
        let mut switcher = Switcher::default();
        switcher.set_tasks((1..=8).map(|number| {
            SwitchTask::new(
                number,
                isize::try_from(number).unwrap_or_default(),
                "Task",
                "process",
            )
        }));

        for expected in 1..8 {
            switcher.select_bounded(1);
            assert_eq!(switcher.selected_visible_index(), Some(expected));
            assert!(switcher.visible_range(3).contains(&expected));
        }
        assert_eq!(switcher.visible_range(3), 5..8);
    }

    #[test]
    fn filtering_resets_selection_and_backspace_restores_tasks() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());
        switcher.append_filter_character('z');

        assert_eq!(switcher.visible_task_count(), 1);
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(10)
        );

        switcher.backspace_filter();
        assert_eq!(switcher.visible_task_count(), 2);
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(10)
        );
    }

    #[test]
    fn typing_a_filter_selects_the_first_matching_result() {
        let mut switcher = Switcher::default();
        switcher.set_tasks([
            SwitchTask::new(1, 10, "Keep notes", "notes"),
            SwitchTask::new(2, 20, "Keep editor", "editor"),
            SwitchTask::new(3, 30, "Other", "browser"),
        ]);
        assert!(switcher.select_visible_position(2));
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(20)
        );

        switcher.append_filter_character('k');

        assert_eq!(switcher.visible_task_count(), 2);
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(10)
        );
    }

    #[test]
    fn typed_filter_query_can_be_edited_one_character_at_a_time() {
        let mut switcher = Switcher::default();
        switcher.set_tasks([
            SwitchTask::new(1, 10, "Project - Zed", "zed"),
            SwitchTask::new(2, 20, "Documentation", "firefox"),
            SwitchTask::new(3, 30, "Terminal", "wezterm"),
        ]);
        switcher.append_filter_character('d');
        switcher.append_filter_character('o');
        assert_eq!(
            switcher
                .visible_tasks()
                .map(|task| task.window_handle)
                .collect::<Vec<_>>(),
            vec![20]
        );

        switcher.backspace_filter();

        assert_eq!(
            switcher
                .visible_tasks()
                .map(|task| task.window_handle)
                .collect::<Vec<_>>(),
            vec![10, 20]
        );
    }

    #[test]
    fn clearing_the_displayed_query_restores_the_session_results() {
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open(
            [
                SwitchTask::new(1, 10, "Editor", "zed"),
                SwitchTask::new(2, 20, "Documentation", "firefox"),
            ],
            None,
        );
        assert_eq!(
            session.handle_input(InputAction::AppendSearchCharacter('f')),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().filter(), "f");
        assert_eq!(session.switcher().visible_task_count(), 1);
        session.clear_filter();
        assert_eq!(session.switcher().filter(), "");
        assert_eq!(session.switcher().visible_task_count(), 2);
        assert!(session.is_visible());
    }

    #[test]
    fn digits_edit_active_queries_but_pointer_activation_still_switches() {
        let settings = SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        };
        let tasks = [
            SwitchTask::new(1, 10, "Alpha1", "editor"),
            SwitchTask::new(2, 20, "Beta", "browser"),
        ];
        let mut session = SwitcherSession::new(settings);
        session.open(tasks.clone(), None);
        assert_eq!(
            session.handle_input(InputAction::NumberKey {
                position: 2,
                text: Some('2')
            }),
            SwitcherEffect::Activate(20)
        );
        session.open(tasks, None);
        assert_eq!(
            session.handle_input(InputAction::AppendSearchCharacter('a')),
            SwitcherEffect::Redraw
        );
        assert_eq!(
            session.handle_input(InputAction::NumberKey {
                position: 1,
                text: Some('1')
            }),
            SwitcherEffect::Redraw
        );
        assert_eq!(session.switcher().filter(), "a1");
        assert_eq!(
            session.handle_input(InputAction::ActivateVisiblePosition(1)),
            SwitcherEffect::Activate(10)
        );
    }

    #[test]
    fn visible_position_is_one_based_and_bounds_checked() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());

        assert!(switcher.select_visible_position(2));
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(20)
        );
        assert!(!switcher.select_visible_position(0));
        assert!(!switcher.select_visible_position(3));
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(20)
        );
    }

    #[test]
    fn pointer_pinned_range_stays_stable_until_keyboard_navigation() {
        let mut switcher = Switcher::default();
        switcher.set_tasks((1..=10).map(|number| {
            SwitchTask::new(
                number,
                isize::try_from(number).unwrap_or_default(),
                "Task",
                "process",
            )
        }));
        assert!(switcher.select_visible_position(8));
        assert_eq!(switcher.visible_range(2), 6..8);

        switcher.pin_visible_range(2);
        assert!(switcher.select_visible_position(7));
        assert_eq!(switcher.visible_range(2), 6..8);

        switcher.select_bounded(-1);
        assert_eq!(switcher.visible_range(2), 4..6);
    }

    #[test]
    fn empty_results_have_no_selection() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(tasks());
        switcher.set_filter("missing");

        assert_eq!(switcher.visible_task_count(), 0);
        assert!(switcher.selected_task().is_none());
        switcher.select_next(1);
        assert!(switcher.selected_task().is_none());
        switcher.select_first();
        assert!(switcher.selected_task().is_none());
        switcher.select_last();
        assert!(switcher.selected_task().is_none());
    }

    #[test]
    fn boundary_selection_uses_only_filtered_tasks() {
        let mut switcher = Switcher::default();
        switcher.set_tasks([
            SwitchTask::new(1, 10, "Alpha first", "editor"),
            SwitchTask::new(2, 20, "Unrelated", "browser"),
            SwitchTask::new(3, 30, "Alpha last", "terminal"),
        ]);
        switcher.set_filter("alpha");

        switcher.select_last();
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(30)
        );
        switcher.select_first();
        assert_eq!(
            switcher.selected_task().map(|task| task.window_handle),
            Some(10)
        );
    }

    #[test]
    fn eligibility_matches_the_existing_top_level_window_policy() {
        let ordinary = WindowEligibility {
            title: "Document",
            class_name: "EditorWindow",
            is_visible: true,
            is_current_process: false,
            cloaking: WindowCloaking::None,
            is_tool_window: false,
            has_owner: false,
            is_app_window: false,
            matches_monitor_filter: true,
        };
        assert!(is_switchable_window(&ordinary));

        assert!(is_switchable_window(&WindowEligibility {
            cloaking: WindowCloaking::Application,
            ..ordinary
        }));
        assert!(!is_switchable_window(&WindowEligibility {
            cloaking: WindowCloaking::Other,
            ..ordinary
        }));
        for cloaking in [WindowCloaking::None, WindowCloaking::Application] {
            assert!(!is_switchable_window(&WindowEligibility {
                cloaking,
                is_visible: false,
                ..ordinary
            }));
            assert!(!is_switchable_window(&WindowEligibility {
                cloaking,
                is_tool_window: true,
                ..ordinary
            }));
        }

        assert!(!is_switchable_window(&WindowEligibility {
            class_name: "Shell_TrayWnd",
            ..ordinary
        }));
        assert!(!is_switchable_window(&WindowEligibility {
            has_owner: true,
            ..ordinary
        }));
        assert!(is_switchable_window(&WindowEligibility {
            has_owner: true,
            is_app_window: true,
            ..ordinary
        }));
        assert!(!is_switchable_window(&WindowEligibility {
            matches_monitor_filter: false,
            ..ordinary
        }));
    }
}
