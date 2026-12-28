use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_device_address::AddressError;
use lock_core_graphics_lock::GraphicsLockError;
use lock_core_name::NameError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StateCause {
    Name { error: NameError },
    DeviceAddress { error: AddressError },
    GraphicsLock { error: GraphicsLockError },
}

impl Layer for StateCause {
    type Layer = ApplicationLayer;
}

impl fmt::Display for StateCause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name { error } => write!(formatter, "{error}"),
            Self::DeviceAddress { error } => write!(formatter, "{error}"),
            Self::GraphicsLock { error } => write!(formatter, "{error}"),
        }
    }
}

impl From<NameError> for StateCause {
    fn from(error: NameError) -> Self {
        Self::Name { error }
    }
}

impl From<AddressError> for StateCause {
    fn from(error: AddressError) -> Self {
        Self::DeviceAddress { error }
    }
}

impl From<GraphicsLockError> for StateCause {
    fn from(error: GraphicsLockError) -> Self {
        Self::GraphicsLock { error }
    }
}
