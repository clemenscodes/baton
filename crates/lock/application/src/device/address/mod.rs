use crate::RequestError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_device_address::DeviceAddress as DeviceAddressModel;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DeviceAddress {
    device_address: DeviceAddressModel,
}

impl Layer for DeviceAddress {
    type Layer = ApplicationLayer;
}

impl DeviceAddress {
    pub fn share_slot(&self, function_text: &str) -> bool {
        DeviceAddressModel::try_from(String::from(function_text))
            .is_ok_and(|function_address| function_address.share_slot(&self.device_address))
    }
}

impl From<DeviceAddressModel> for DeviceAddress {
    fn from(device_address: DeviceAddressModel) -> Self {
        Self { device_address }
    }
}

impl TryFrom<String> for DeviceAddress {
    type Error = RequestError;

    fn try_from(address_text: String) -> Result<Self, Self::Error> {
        let device_address = DeviceAddressModel::try_from(address_text)?;
        Ok(Self { device_address })
    }
}

impl fmt::Display for DeviceAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.device_address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_shares_its_slot_with_every_function_of_its_card_and_with_nothing_else() {
        let device_address = DeviceAddress::try_from(String::from("0000:03:00.0")).unwrap();

        let presences = ["0000:03:00.1", "0000:04:00.0", "03:00"]
            .map(|function_text| device_address.share_slot(function_text));

        assert_eq!(presences, [true, false, false]);
        assert_eq!(device_address.to_string(), "0000:03:00.0");
    }

    #[test]
    fn a_text_that_is_no_address_is_an_error_of_the_request() {
        let error = DeviceAddress::try_from(String::from("03:00.0")).unwrap_err();

        assert!(error.to_string().starts_with("`03:00.0` is no PCI address"));
    }
}
