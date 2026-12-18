//! Commands the switcher can run on the selected window or its application.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowCommand {
    Close,
    Minimize,
    Maximize,
    Restore,
    Terminate,
    Run,
}

impl WindowCommand {
    #[must_use]
    pub(crate) const fn from_function_key(number: u8) -> Option<Self> {
        match number {
            4 => Some(Self::Close),
            5 => Some(Self::Minimize),
            6 => Some(Self::Maximize),
            7 => Some(Self::Restore),
            8 => Some(Self::Terminate),
            9 => Some(Self::Run),
            _ => None,
        }
    }

    #[must_use]
    pub const fn function_key(self) -> u8 {
        match self {
            Self::Close => 4,
            Self::Minimize => 5,
            Self::Maximize => 6,
            Self::Restore => 7,
            Self::Terminate => 8,
            Self::Run => 9,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_function_key_maps_back_to_its_command() {
        for command in [
            WindowCommand::Close,
            WindowCommand::Minimize,
            WindowCommand::Maximize,
            WindowCommand::Restore,
            WindowCommand::Terminate,
            WindowCommand::Run,
        ] {
            assert_eq!(
                WindowCommand::from_function_key(command.function_key()),
                Some(command)
            );
        }
        assert_eq!(WindowCommand::from_function_key(3), None);
        assert_eq!(WindowCommand::from_function_key(10), None);
    }
}
