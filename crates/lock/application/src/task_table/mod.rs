use crate::device::file::DeviceFile;
use crate::graphics_user::GraphicsUser;
use domain_driven_design_application::port::DrivenPort;
use std::error;

pub trait TaskTable: DrivenPort {
    type Error: error::Error;

    fn try_scan_process_users(
        &self,
        device_files: &[DeviceFile],
    ) -> Result<Vec<GraphicsUser>, Self::Error>;

    fn check_process_presence(&self, process_identifier: u32) -> bool;

    fn try_request_end(&self, process_identifier: u32) -> Result<(), Self::Error>;

    fn try_force_end(&self, process_identifier: u32) -> Result<(), Self::Error>;
}
