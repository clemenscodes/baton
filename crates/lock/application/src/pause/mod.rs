use domain_driven_design_application::port::DrivenPort;
use std::time::Duration;

pub trait Pause: DrivenPort {
    fn wait_duration(&self, duration: Duration);
}
