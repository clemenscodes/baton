use crate::completion::Completion;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProgramState<RunningProgramType> {
    Completion { completion: Completion },
    Execution { running_program: RunningProgramType },
}

impl<RunningProgramType> Layer for ProgramState<RunningProgramType> {
    type Layer = ApplicationLayer;
}
