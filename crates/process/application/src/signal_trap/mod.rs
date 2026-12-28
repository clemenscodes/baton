pub mod signal_presence;

use crate::signal_trap::signal_presence::SignalPresence;
use domain_driven_design_application::port::DrivenPort;
use std::io;

pub trait SignalTrap: DrivenPort {
    fn try_arm_trap(&self) -> io::Result<()>;

    fn poll_signal_presence(&self) -> SignalPresence;

    fn lift_trap(&self);
}
