use crate::completion::Completion;
use crate::invocation::Invocation;
use crate::running_program::RunningProgram;
use domain_driven_design_application::port::DrivenPort;
use std::io;

pub trait Spawner: DrivenPort + Send + Sync {
    type RunningProgram: RunningProgram;

    fn try_spawn_invocation(&self, invocation: &Invocation) -> io::Result<Completion>;

    fn try_start_invocation(&self, invocation: &Invocation) -> io::Result<Self::RunningProgram>;
}
