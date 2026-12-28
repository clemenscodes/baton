pub mod device_kind;

use crate::device::file::device_kind::DeviceKind;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_device_file::{DeviceFile as DeviceFileModel, DeviceKind as DeviceKindModel};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DeviceFile {
    device_kind: DeviceKind,
    major: u32,
    minor: u32,
}

impl Layer for DeviceFile {
    type Layer = ApplicationLayer;
}

impl DeviceFile {
    pub fn device_kind(&self) -> DeviceKind {
        self.device_kind
    }

    pub fn major(&self) -> u32 {
        self.major
    }

    pub fn minor(&self) -> u32 {
        self.minor
    }
}

impl From<(DeviceKind, u32, u32)> for DeviceFile {
    fn from((device_kind, major, minor): (DeviceKind, u32, u32)) -> Self {
        Self {
            device_kind,
            major,
            minor,
        }
    }
}

impl From<&DeviceFileModel> for DeviceFile {
    fn from(device_file: &DeviceFileModel) -> Self {
        Self {
            device_kind: DeviceKind::from(device_file.device_kind()),
            major: device_file.major(),
            minor: device_file.minor(),
        }
    }
}

impl From<DeviceFile> for DeviceFileModel {
    fn from(device_file: DeviceFile) -> Self {
        let device_kind = DeviceKindModel::from(device_file.device_kind);
        Self::from((device_kind, device_file.major, device_file.minor))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_file_becomes_the_file_of_the_core_it_was_made_from() {
        let device_files = [
            DeviceFile::from((DeviceKind::CharacterDevice, 195, 1)),
            DeviceFile::from((DeviceKind::BlockDevice, 8, 0)),
        ];

        let round = device_files
            .map(DeviceFileModel::from)
            .map(|device_file| DeviceFile::from(&device_file));

        assert_eq!(round, device_files);
        assert_eq!(device_files[1].device_kind(), DeviceKind::BlockDevice);
        assert_eq!(device_files[0].major(), 195);
        assert_eq!(device_files[0].minor(), 1);
    }
}
