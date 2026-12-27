use crate::RequestError;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::{DefaultPresence, YieldPresence};
use lock_core_name::{ApplicationName, LockName};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Admission {
    lock_name: LockName,
    application_name: ApplicationName,
    default_presence: DefaultPresence,
    yield_presence: YieldPresence,
}

impl Layer for Admission {
    type Layer = ApplicationLayer;
}

impl Admission {
    pub fn lock_name(&self) -> &LockName {
        &self.lock_name
    }

    pub fn application_name(&self) -> &ApplicationName {
        &self.application_name
    }

    pub fn default_presence(&self) -> DefaultPresence {
        self.default_presence
    }

    pub fn yield_presence(&self) -> YieldPresence {
        self.yield_presence
    }
}

impl TryFrom<(String, String, bool, bool)> for Admission {
    type Error = RequestError;

    fn try_from(
        (lock_text, application_text, default_presence, yield_presence): (
            String,
            String,
            bool,
            bool,
        ),
    ) -> Result<Self, Self::Error> {
        let lock_name = LockName::try_from(lock_text)?;
        let application_name = ApplicationName::try_from(application_text)?;
        Ok(Self {
            lock_name,
            application_name,
            default_presence: DefaultPresence::from(default_presence),
            yield_presence: YieldPresence::from(yield_presence),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_contains_its_lock_and_its_application() {
        let command = Admission::try_from((
            String::from("rtx3080"),
            String::from("desktop"),
            true,
            false,
        ))
        .unwrap();

        assert_eq!(command.lock_name().text(), "rtx3080");
        assert_eq!(command.application_name().text(), "desktop");
        assert_eq!(command.default_presence(), DefaultPresence::Presence);
        assert_eq!(command.yield_presence(), YieldPresence::Absence);
    }

    #[test]
    fn a_command_with_a_wrong_name_is_an_error() {
        let outcome = Admission::try_from((
            String::from("rtx3080"),
            String::from("--help"),
            true,
            false,
        ));

        assert!(matches!(outcome, Err(RequestError::Name { .. })));
    }

    #[test]
    fn a_command_with_a_wrong_lock_is_an_error() {
        let outcome = Admission::try_from((
            String::from("--lock"),
            String::from("desktop"),
            true,
            false,
        ));

        assert!(matches!(outcome, Err(RequestError::Name { .. })));
    }
}
