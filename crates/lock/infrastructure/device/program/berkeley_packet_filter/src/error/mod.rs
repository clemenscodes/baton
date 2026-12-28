use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum DeviceProgramError {
    PinDirectory {
        path: PathBuf,
        error: io::Error,
    },
    Hierarchy {
        path: PathBuf,
        error: io::Error,
    },
    Call {
        operation_text: String,
        error: io::Error,
    },
}

impl Layer for DeviceProgramError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for DeviceProgramError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PinDirectory { path, error } => write!(
                formatter,
                "the directory of the pins {} could not be reached, {error}, is bpffs mounted",
                path.display()
            ),
            Self::Hierarchy { path, error } => write!(
                formatter,
                "the root of the unified hierarchy {} could not be opened, {error}",
                path.display()
            ),
            Self::Call {
                operation_text,
                error,
            } => write!(formatter, "the bpf {operation_text} failed, {error}"),
        }
    }
}

impl error::Error for DeviceProgramError {}

impl From<(String, io::Error)> for DeviceProgramError {
    fn from((operation_text, error): (String, io::Error)) -> Self {
        Self::Call {
            operation_text,
            error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_the_program_reads_as_a_phrase() {
        let error = [
            DeviceProgramError::PinDirectory {
                path: PathBuf::from("/sys/fs/bpf/baton"),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            DeviceProgramError::Hierarchy {
                path: PathBuf::from("/sys/fs/cgroup"),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            DeviceProgramError::Call {
                operation_text: String::from("attachment"),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "the directory of the pins /sys/fs/bpf/baton could not be reached, permission denied, is bpffs mounted",
                "the root of the unified hierarchy /sys/fs/cgroup could not be opened, permission denied",
                "the bpf attachment failed, permission denied",
            ]
        );
    }
}
