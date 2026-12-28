pub mod passthrough_presence;
pub mod persistence_presence;

use crate::device::address::DeviceAddress;
use crate::device::file::DeviceFile;
use crate::device::tree::persistence_presence::PersistencePresence;
use crate::graphics_user::GraphicsUser;
use domain_driven_design_application::port::DrivenPort;
use std::error;

pub trait DeviceTree: DrivenPort {
    type Error: error::Error;

    fn try_read_device_files(
        &self,
        device_address: &DeviceAddress,
    ) -> Result<Vec<DeviceFile>, Self::Error>;

    fn try_read_console_users(
        &self,
        device_address: &DeviceAddress,
    ) -> Result<Vec<GraphicsUser>, Self::Error>;

    fn try_unbind_console_user(&self, console_user: &GraphicsUser) -> Result<(), Self::Error>;

    fn try_bind_console_user(&self, console_user: &GraphicsUser) -> Result<(), Self::Error>;

    fn check_identity_presence(&self, device_file: &DeviceFile) -> bool;

    fn try_bind_passthrough(
        &self,
        device_address: &DeviceAddress,
    ) -> Result<PersistencePresence, Self::Error>;

    fn try_release_passthrough(
        &self,
        device_address: &DeviceAddress,
        persistence_presence: PersistencePresence,
    ) -> Result<(), Self::Error>;
}
