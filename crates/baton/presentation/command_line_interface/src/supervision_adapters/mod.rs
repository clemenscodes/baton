use domain_driven_design_application::layer::{Layer, PresentationLayer};
use process_application::spawner::Spawner;
use process_application::supervision::ports::SupervisionPorts;
use process_infrastructure_pause_standard_library::Pause;
use process_infrastructure_signal_trap_signal_hook::SignalTrap;

#[derive(Clone, Debug)]
pub(crate) struct SupervisionAdapters<SpawnerType> {
    spawner: SpawnerType,
    signal_trap: SignalTrap,
    pause: Pause,
}

impl<SpawnerType> Layer for SupervisionAdapters<SpawnerType> {
    type Layer = PresentationLayer;
}

impl<SpawnerType> From<SpawnerType> for SupervisionAdapters<SpawnerType> {
    fn from(spawner: SpawnerType) -> Self {
        Self {
            spawner,
            signal_trap: SignalTrap::from(()),
            pause: Pause::from(()),
        }
    }
}

impl<SpawnerType: Spawner> SupervisionPorts for SupervisionAdapters<SpawnerType> {
    type Spawner = SpawnerType;
    type SignalTrap = SignalTrap;
    type Pause = Pause;

    fn spawner(&self) -> &Self::Spawner {
        &self.spawner
    }

    fn signal_trap(&self) -> &Self::SignalTrap {
        &self.signal_trap
    }

    fn pause(&self) -> &Self::Pause {
        &self.pause
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_application::pause::Pause as PausePort;
    use process_application::signal_trap::SignalTrap as SignalTrapPort;
    use process_application::signal_trap::signal_presence::SignalPresence;
    use std::time::Duration;

    #[test]
    fn the_adapters_start_without_a_signal_and_without_a_program() {
        let supervision_adapters = SupervisionAdapters::from(
            process_infrastructure_spawner_transcript::Spawner::from(()),
        );

        supervision_adapters.pause().wait_duration(Duration::ZERO);

        assert!(supervision_adapters.spawner().invocations().is_empty());
        assert_eq!(
            supervision_adapters.signal_trap().poll_signal_presence(),
            SignalPresence::Absence
        );
    }
}
