use crate::pause::Pause;
use crate::signal_trap::SignalTrap;
use crate::spawner::Spawner;

pub trait SupervisionPorts {
    type Spawner: Spawner;
    type SignalTrap: SignalTrap;
    type Pause: Pause;

    fn spawner(&self) -> &Self::Spawner;

    fn signal_trap(&self) -> &Self::SignalTrap;

    fn pause(&self) -> &Self::Pause;
}
