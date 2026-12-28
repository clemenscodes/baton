use crate::RequestError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardError<HostHelperError, ProgramRunnerError> {
    Request { error: RequestError },
    HostHelper { error: HostHelperError },
    ProgramRunner { error: ProgramRunnerError },
}

impl<HostHelperError, ProgramRunnerError> Layer
    for GuardError<HostHelperError, ProgramRunnerError>
{
    type Layer = ApplicationLayer;
}

impl<HostHelperError: fmt::Display, ProgramRunnerError: fmt::Display> fmt::Display
    for GuardError<HostHelperError, ProgramRunnerError>
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request { error } => write!(formatter, "{error}"),
            Self::HostHelper { error } => write!(formatter, "baton_host failed, {error}"),
            Self::ProgramRunner { error } => write!(formatter, "the program failed, {error}"),
        }
    }
}

impl<HostHelperError: error::Error, ProgramRunnerError: error::Error> error::Error
    for GuardError<HostHelperError, ProgramRunnerError>
{
}

impl<HostHelperError, ProgramRunnerError> From<RequestError>
    for GuardError<HostHelperError, ProgramRunnerError>
{
    fn from(error: RequestError) -> Self {
        Self::Request { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lock_core_name::NameError;

    #[test]
    fn every_error_of_the_guard_reads_as_a_phrase() {
        let text = String::from("host");
        let error: [GuardError<&str, &str>; 3] = [
            GuardError::from(RequestError::from(NameError::LockName { text })),
            GuardError::HostHelper { error: "it broke" },
            GuardError::ProgramRunner { error: "it broke" },
        ];

        let text = error.map(|error| error.to_string());

        assert!(text[0].starts_with("`host` is no name of a lock"));
        assert_eq!(text[1], "baton_host failed, it broke");
        assert_eq!(text[2], "the program failed, it broke");
    }
}
