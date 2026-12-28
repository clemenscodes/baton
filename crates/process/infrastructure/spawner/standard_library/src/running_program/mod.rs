use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use process_application::completion::Completion;
use process_application::program_state::ProgramState;
use process_application::running_program::RunningProgram;
use std::io;
use std::process::{Child, ExitStatus, Output};

#[derive(Debug)]
pub struct ChildProgram {
    child: Child,
}

impl Layer for ChildProgram {
    type Layer = InfrastructureLayer;
}

impl From<Child> for ChildProgram {
    fn from(child: Child) -> Self {
        Self { child }
    }
}

impl RunningProgram for ChildProgram {
    fn try_wait_completion(self) -> io::Result<Completion> {
        self.try_read_completion()
    }

    fn try_request_end(mut self) -> io::Result<Self> {
        let status_outcome = self.child.try_wait();
        status_outcome
            .and_then(|maybe_status| match maybe_status {
                Some(_) => Ok(()),
                None => Self::try_send_termination(&self.child),
            })
            .map(|()| self)
    }

    fn try_poll_state(mut self) -> io::Result<ProgramState<Self>> {
        let status_outcome = self.child.try_wait();
        status_outcome.map(|maybe_status| match maybe_status {
            Some(exit_status) => {
                let completion = Self::compose_status_completion(exit_status, Vec::new());
                ProgramState::Completion { completion }
            }
            None => ProgramState::Execution {
                running_program: self,
            },
        })
    }
}

impl ChildProgram {
    pub(crate) fn try_read_completion(self) -> io::Result<Completion> {
        let Self { child } = self;
        child.wait_with_output().map(Self::compose_completion)
    }

    #[cfg(unix)]
    fn try_send_termination(child: &Child) -> io::Result<()> {
        rustix::process::kill_process(
            rustix::process::Pid::from_child(child),
            rustix::process::Signal::TERM,
        )
        .map_err(io::Error::from)
    }

    #[cfg(not(unix))]
    fn try_send_termination(_child: &Child) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    fn compose_completion(child_output: Output) -> Completion {
        Self::compose_status_completion(child_output.status, child_output.stdout)
    }

    fn compose_status_completion(exit_status: ExitStatus, output: Vec<u8>) -> Completion {
        match exit_status.success() {
            true => Completion::Success { output },
            false => {
                let status_text = exit_status.to_string();
                let maybe_code = exit_status.code();
                Completion::Failure {
                    status: status_text,
                    maybe_code,
                }
            }
        }
    }
}
