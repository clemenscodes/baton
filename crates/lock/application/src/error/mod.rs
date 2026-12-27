use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use lock_core_device_address::AddressError;
use lock_core_name::NameError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestError {
    Name { error: NameError },
    DeviceAddress { error: AddressError },
}

impl Layer for RequestError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for RequestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name { error } => write!(formatter, "{error}"),
            Self::DeviceAddress { error } => write!(formatter, "{error}"),
        }
    }
}

impl error::Error for RequestError {}

impl From<NameError> for RequestError {
    fn from(error: NameError) -> Self {
        Self::Name { error }
    }
}

impl From<AddressError> for RequestError {
    fn from(error: AddressError) -> Self {
        Self::DeviceAddress { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_a_request_reads_as_the_error_it_contains() {
        let error = [
            RequestError::from(NameError::LockName {
                text: String::from("host"),
            }),
            RequestError::from(AddressError::AddressText {
                text: String::from("03:00.0"),
            }),
        ];

        let text = error.map(|error| error.to_string());

        assert!(text[0].starts_with("`host` is no name of a lock"));
        assert!(text[1].starts_with("`03:00.0` is no PCI address"));
    }
}
