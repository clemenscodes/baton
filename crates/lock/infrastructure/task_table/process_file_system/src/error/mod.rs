use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum TaskTableError {
    ProcessScan {
        error: io::Error,
    },
    ProcessSignal {
        process_identifier: u32,
        error: io::Error,
    },
}

impl Layer for TaskTableError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for TaskTableError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProcessScan { error } => {
                write!(formatter, "the processes could not be read, {error}")
            }
            Self::ProcessSignal {
                process_identifier,
                error,
            } => write!(
                formatter,
                "the process {process_identifier} could not be signalled, {error}"
            ),
        }
    }
}

impl error::Error for TaskTableError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_the_task_table_reads_as_a_phrase() {
        let error = [
            TaskTableError::ProcessScan {
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            TaskTableError::ProcessSignal {
                process_identifier: 7,
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "the processes could not be read, permission denied",
                "the process 7 could not be signalled, permission denied",
            ]
        );
    }
}
