use domain_driven_design_application::layer::{Layer, PresentationLayer};
use lock_application::host_helper::HostHelper as HostHelperPort;
use lock_application::lock::guard::ports::GuardPorts;
use lock_application::program_runner::ProgramRunner as ProgramRunnerPort;
use lock_infrastructure_host_helper_elevation_program::HostHelper;
use lock_infrastructure_program_runner_process::ProgramRunner;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct GuardAdapters<SpawnerType, SupervisorType> {
    host_helper: HostHelper<SpawnerType>,
    program_runner: ProgramRunner<SupervisorType>,
}

impl<SpawnerType, SupervisorType> Layer for GuardAdapters<SpawnerType, SupervisorType> {
    type Layer = PresentationLayer;
}

impl<SpawnerType, SupervisorType> From<(HostHelper<SpawnerType>, ProgramRunner<SupervisorType>)>
    for GuardAdapters<SpawnerType, SupervisorType>
{
    fn from(
        (host_helper, program_runner): (HostHelper<SpawnerType>, ProgramRunner<SupervisorType>),
    ) -> Self {
        Self {
            host_helper,
            program_runner,
        }
    }
}

impl<SpawnerType, SupervisorType> GuardPorts for GuardAdapters<SpawnerType, SupervisorType>
where
    HostHelper<SpawnerType>: HostHelperPort,
    ProgramRunner<SupervisorType>: ProgramRunnerPort,
{
    type HostHelper = HostHelper<SpawnerType>;
    type ProgramRunner = ProgramRunner<SupervisorType>;

    fn host_helper(&self) -> &Self::HostHelper {
        &self.host_helper
    }

    fn program_runner(&self) -> &Self::ProgramRunner {
        &self.program_runner
    }
}
