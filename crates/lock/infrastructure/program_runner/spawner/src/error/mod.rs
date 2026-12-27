use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum ProgramRunnerError {
    ProgramAbsence,
    SignalTrap {
        error: io::Error,
    },
    ProgramStart {
        program_text: String,
        error: io::Error,
    },
    ProgramWait {
        program_text: String,
        error: io::Error,
    },
    Signal {
        program_text: String,
        status: String,
    },
}

impl Layer for ProgramRunnerError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for ProgramRunnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProgramAbsence => write!(formatter, "no program was named after `--`"),
            Self::SignalTrap { error } => {
                write!(
                    formatter,
                    "the signals of an end could not be trapped, {error}"
                )
            }
            Self::ProgramStart {
                program_text,
                error,
            } => {
                write!(formatter, "{program_text} could not be started, {error}")
            }
            Self::ProgramWait {
                program_text,
                error,
            } => {
                write!(formatter, "{program_text} could not be waited for, {error}")
            }
            Self::Signal {
                program_text,
                status,
            } => write!(formatter, "{program_text} ended with {status}"),
        }
    }
}

impl error::Error for ProgramRunnerError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_the_runner_reads_as_a_phrase() {
        let program_text = String::from("resolve");
        let error = [
            ProgramRunnerError::ProgramAbsence,
            ProgramRunnerError::SignalTrap {
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            ProgramRunnerError::ProgramStart {
                program_text: program_text.clone(),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            ProgramRunnerError::ProgramWait {
                program_text: program_text.clone(),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            ProgramRunnerError::Signal {
                program_text,
                status: String::from("signal: 9 (SIGKILL)"),
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "no program was named after `--`",
                "the signals of an end could not be trapped, permission denied",
                "resolve could not be started, permission denied",
                "resolve could not be waited for, permission denied",
                "resolve ended with signal: 9 (SIGKILL)",
            ]
        );
    }
}
