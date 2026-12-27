use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use lock_core_device_address::AddressError;
use lock_core_graphics_lock::GraphicsLockError;
use lock_core_name::NameError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockDocumentError {
    Name { error: NameError },
    DeviceAddress { error: AddressError },
    GraphicsLock { error: GraphicsLockError },
}

impl Layer for LockDocumentError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for LockDocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name { error } => write!(formatter, "{error}"),
            Self::DeviceAddress { error } => write!(formatter, "{error}"),
            Self::GraphicsLock { error } => write!(formatter, "{error}"),
        }
    }
}

impl error::Error for LockDocumentError {}

impl From<NameError> for LockDocumentError {
    fn from(error: NameError) -> Self {
        Self::Name { error }
    }
}

impl From<AddressError> for LockDocumentError {
    fn from(error: AddressError) -> Self {
        Self::DeviceAddress { error }
    }
}

impl From<GraphicsLockError> for LockDocumentError {
    fn from(error: GraphicsLockError) -> Self {
        Self::GraphicsLock { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_a_document_reads_as_the_error_it_contains() {
        let error = [
            LockDocumentError::from(NameError::LockName {
                text: String::from("host"),
            }),
            LockDocumentError::from(AddressError::AddressText {
                text: String::from("03:00.0"),
            }),
            LockDocumentError::from(GraphicsLockError::DefaultOwnerConflict {
                lock_text: String::from("rtx3080"),
                application_text: String::from("winix"),
            }),
        ];

        let text = error.map(|error| error.to_string());

        assert!(text[0].starts_with("`host` is no name of a lock"));
        assert!(text[1].starts_with("`03:00.0` is no PCI address"));
        assert_eq!(
            text[2],
            "The lock rtx3080 already has the default owner winix."
        );
    }
}
