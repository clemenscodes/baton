use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_device_address::AddressError;
use lock_core_name::NameError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RequestCause {
    Name { error: NameError },
    DeviceAddress { error: AddressError },
}

impl Layer for RequestCause {
    type Layer = ApplicationLayer;
}
