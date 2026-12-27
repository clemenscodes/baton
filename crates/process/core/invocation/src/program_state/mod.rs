use crate::Completion;
use domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProgramState<RunningProgramType> {
    Completion { completion: Completion },
    Execution { running_program: RunningProgramType },
}

impl<RunningProgramType> Layer for ProgramState<RunningProgramType> {
    type Layer = DomainLayer;
}
