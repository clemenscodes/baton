use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_device_file::DeviceKind as DeviceKindModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum DeviceKind {
    CharacterDevice,
    BlockDevice,
}

impl Layer for DeviceKind {
    type Layer = ApplicationLayer;
}

impl From<DeviceKindModel> for DeviceKind {
    fn from(device_kind: DeviceKindModel) -> Self {
        match device_kind {
            DeviceKindModel::CharacterDevice => Self::CharacterDevice,
            DeviceKindModel::BlockDevice => Self::BlockDevice,
        }
    }
}

impl From<DeviceKind> for DeviceKindModel {
    fn from(device_kind: DeviceKind) -> Self {
        match device_kind {
            DeviceKind::CharacterDevice => Self::CharacterDevice,
            DeviceKind::BlockDevice => Self::BlockDevice,
        }
    }
}
