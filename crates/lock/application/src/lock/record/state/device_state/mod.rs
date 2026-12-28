use crate::device::file::DeviceFile;
use crate::lock::record::state::error::cause::StateCause;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_device_address::DeviceAddress as DeviceAddressModel;
use lock_core_device_file::DeviceFile as DeviceFileModel;
use lock_core_graphics_lock::GraphicsLock;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceState {
    device_addresses: Vec<String>,
    device_files: Vec<DeviceFile>,
}

impl Layer for DeviceState {
    type Layer = ApplicationLayer;
}

impl DeviceState {
    pub fn device_addresses(&self) -> &[String] {
        &self.device_addresses
    }

    pub fn device_files(&self) -> &[DeviceFile] {
        &self.device_files
    }

    pub(crate) fn try_restore_devices(
        self,
        graphics_lock: GraphicsLock,
    ) -> Result<GraphicsLock, StateCause> {
        let device_files = Vec::from_iter(self.device_files.into_iter().map(DeviceFileModel::from));
        let mut enclosed_lock = graphics_lock;
        for address_text in self.device_addresses {
            let device_address = DeviceAddressModel::try_from(address_text)?;
            enclosed_lock = enclosed_lock.try_add_device(device_address)?;
        }
        Ok(enclosed_lock.replace_device_files(device_files))
    }
}

impl From<(Vec<String>, Vec<DeviceFile>)> for DeviceState {
    fn from((device_addresses, device_files): (Vec<String>, Vec<DeviceFile>)) -> Self {
        Self {
            device_addresses,
            device_files,
        }
    }
}

impl From<&GraphicsLock> for DeviceState {
    fn from(graphics_lock: &GraphicsLock) -> Self {
        let device_addresses = graphics_lock.device_addresses().iter();
        let device_files = graphics_lock.device_files().iter();
        Self {
            device_addresses: Vec::from_iter(device_addresses.map(DeviceAddressModel::to_string)),
            device_files: Vec::from_iter(device_files.map(DeviceFile::from)),
        }
    }
}
