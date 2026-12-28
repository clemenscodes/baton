use crate::RequestError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_name::{ApplicationName, LockName};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Dismissal {
    lock_name: LockName,
    application_name: ApplicationName,
}

impl Layer for Dismissal {
    type Layer = ApplicationLayer;
}

impl Dismissal {
    pub(crate) fn lock_name(&self) -> &LockName {
        &self.lock_name
    }

    pub(crate) fn application_name(&self) -> &ApplicationName {
        &self.application_name
    }
}

impl TryFrom<(String, String)> for Dismissal {
    type Error = RequestError;

    fn try_from((lock_text, application_text): (String, String)) -> Result<Self, Self::Error> {
        let lock_name = LockName::try_from(lock_text)?;
        let application_name = ApplicationName::try_from(application_text)?;
        Ok(Self {
            lock_name,
            application_name,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_contains_its_lock_and_its_application() {
        let command = Dismissal::try_from((String::from("rtx3080"), String::from("desktop")))
            .unwrap();

        assert_eq!(command.lock_name().text(), "rtx3080");
        assert_eq!(command.application_name().text(), "desktop");
    }

    #[test]
    fn a_command_with_a_wrong_name_is_an_error() {
        let outcome = Dismissal::try_from((String::from("rtx3080"), String::from("--help")));

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("`--help` is no name of an application"));
    }

    #[test]
    fn a_command_with_a_wrong_lock_is_an_error() {
        let outcome = Dismissal::try_from((String::from("--lock"), String::from("desktop")));

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("`--lock` is no name of a lock"));
    }
}
