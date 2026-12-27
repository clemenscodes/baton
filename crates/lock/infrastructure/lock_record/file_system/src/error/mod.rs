use crate::lock_document::LockDocumentError;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum LockRecordError {
    RecordLease {
        path: PathBuf,
        error: io::Error,
    },
    Input {
        path: PathBuf,
        error: io::Error,
    },
    Output {
        path: PathBuf,
        error: io::Error,
    },
    Document {
        path: PathBuf,
        error: serde_json::Error,
    },
    Lock {
        path: PathBuf,
        error: LockDocumentError,
    },
}

impl Layer for LockRecordError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for LockRecordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RecordLease { path, error } => {
                write!(formatter, "{} could not be leased, {error}", path.display())
            }
            Self::Input { path, error } => {
                write!(formatter, "{} could not be read, {error}", path.display())
            }
            Self::Output { path, error } => {
                write!(
                    formatter,
                    "{} could not be written, {error}",
                    path.display()
                )
            }
            Self::Document { path, error } => {
                write!(formatter, "{} contains no lock, {error}", path.display())
            }
            Self::Lock { path, error } => {
                write!(formatter, "{} contains no lock, {error}", path.display())
            }
        }
    }
}

impl error::Error for LockRecordError {}

#[cfg(test)]
mod tests {
    use super::*;
    use lock_core_name::NameError;

    #[test]
    fn every_error_of_the_record_reads_as_a_phrase() {
        let path = PathBuf::from("/run/baton/rtx3080.json");
        let error = [
            LockRecordError::RecordLease {
                path: path.clone(),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            LockRecordError::Input {
                path: path.clone(),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            LockRecordError::Output {
                path: path.clone(),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            LockRecordError::Document {
                path: path.clone(),
                error: serde_json::from_str::<u32>("lock").unwrap_err(),
            },
            LockRecordError::Lock {
                path,
                error: LockDocumentError::from(NameError::LockName {
                    text: String::from("host"),
                }),
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text[..3],
            [
                "/run/baton/rtx3080.json could not be leased, permission denied",
                "/run/baton/rtx3080.json could not be read, permission denied",
                "/run/baton/rtx3080.json could not be written, permission denied",
            ]
        );
        assert!(text[3].starts_with("/run/baton/rtx3080.json contains no lock, "));
        assert!(text[4].starts_with("/run/baton/rtx3080.json contains no lock, `host`"));
    }
}
