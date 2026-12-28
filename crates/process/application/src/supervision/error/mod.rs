use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum SupervisionError {
    SignalTrap { error: io::Error },
    ProgramStart { error: io::Error },
    ProgramWait { error: io::Error },
}

impl Layer for SupervisionError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for SupervisionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SignalTrap { error } => {
                write!(
                    formatter,
                    "the signals of an end could not be trapped, {error}"
                )
            }
            Self::ProgramStart { error } => {
                write!(formatter, "the program could not be started, {error}")
            }
            Self::ProgramWait { error } => {
                write!(formatter, "the program could not be waited for, {error}")
            }
        }
    }
}

impl error::Error for SupervisionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_a_supervision_reads_as_a_phrase() {
        let error = [
            SupervisionError::SignalTrap {
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            SupervisionError::ProgramStart {
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            SupervisionError::ProgramWait {
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
        ];

        let outcome = error.map(|error| error.to_string());

        assert_eq!(
            outcome,
            [
                "the signals of an end could not be trapped, permission denied",
                "the program could not be started, permission denied",
                "the program could not be waited for, permission denied",
            ]
        );
    }
}
