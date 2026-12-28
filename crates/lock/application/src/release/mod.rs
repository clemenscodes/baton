use crate::RequestError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_name::{ApplicationName, LockName};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Release {
    lock_name: LockName,
    application_name: ApplicationName,
}

impl Layer for Release {
    type Layer = ApplicationLayer;
}

impl Release {
    pub fn lock_text(&self) -> &str {
        self.lock_name.text()
    }

    pub fn application_text(&self) -> &str {
        self.application_name.text()
    }

    pub(crate) fn lock_name(&self) -> &LockName {
        &self.lock_name
    }

    pub(crate) fn application_name(&self) -> &ApplicationName {
        &self.application_name
    }
}

impl From<(LockName, ApplicationName)> for Release {
    fn from((lock_name, application_name): (LockName, ApplicationName)) -> Self {
        Self {
            lock_name,
            application_name,
        }
    }
}

impl TryFrom<(String, String)> for Release {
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
        let command = Release::try_from((String::from("rtx3080"), String::from("desktop")))
            .unwrap();

        assert_eq!(command.lock_text(), "rtx3080");
        assert_eq!(command.application_text(), "desktop");
    }

    #[test]
    fn a_command_with_a_wrong_name_is_an_error() {
        let outcome = Release::try_from((String::from("rtx3080"), String::from("--help")));

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("`--help` is no name of an application"));
    }

    #[test]
    fn a_command_with_a_wrong_lock_is_an_error() {
        let outcome = Release::try_from((String::from("--lock"), String::from("desktop")));

        let text = outcome.unwrap_err().to_string();
        assert!(text.starts_with("`--lock` is no name of a lock"));
    }

    #[test]
    fn a_release_of_names_contains_them() {
        let lock_name = LockName::try_from(String::from("rtx3080")).unwrap();
        let application_name = ApplicationName::try_from(String::from("winix")).unwrap();

        let release = Release::from((lock_name.clone(), application_name.clone()));

        assert_eq!(release.lock_name(), &lock_name);
        assert_eq!(release.application_name(), &application_name);
    }
}
