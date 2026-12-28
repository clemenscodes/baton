mod cause;

use crate::error::cause::RequestCause;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_device_address::AddressError;
use lock_core_name::NameError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestError {
    cause: RequestCause,
}

impl Layer for RequestError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for RequestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.cause {
            RequestCause::Name { error } => write!(formatter, "{error}"),
            RequestCause::DeviceAddress { error } => write!(formatter, "{error}"),
        }
    }
}

impl error::Error for RequestError {}

impl From<NameError> for RequestError {
    fn from(error: NameError) -> Self {
        let cause = RequestCause::Name { error };
        Self { cause }
    }
}

impl From<AddressError> for RequestError {
    fn from(error: AddressError) -> Self {
        let cause = RequestCause::DeviceAddress { error };
        Self { cause }
    }
}
