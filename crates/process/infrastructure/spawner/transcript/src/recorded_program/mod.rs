use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use process_application::completion::Completion;
use process_application::invocation::Invocation;
use process_application::program_state::ProgramState;
use process_application::running_program::RunningProgram;
use std::io;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct RecordedProgram {
    invocation: Invocation,
    completion: Completion,
    end_requests: Arc<Mutex<Vec<Invocation>>>,
}

impl Layer for RecordedProgram {
    type Layer = InfrastructureLayer;
}

impl From<(Invocation, Completion, Arc<Mutex<Vec<Invocation>>>)> for RecordedProgram {
    fn from(
        (invocation, completion, end_requests): (
            Invocation,
            Completion,
            Arc<Mutex<Vec<Invocation>>>,
        ),
    ) -> Self {
        Self {
            invocation,
            completion,
            end_requests,
        }
    }
}

impl RunningProgram for RecordedProgram {
    fn try_wait_completion(self) -> io::Result<Completion> {
        Ok(self.completion)
    }

    fn try_request_end(self) -> io::Result<Self> {
        match self.end_requests.lock() {
            Ok(mut end_requests) => end_requests.push(self.invocation.clone()),
            Err(poison) => poison.into_inner().push(self.invocation.clone()),
        }
        Ok(self)
    }

    fn try_poll_state(self) -> io::Result<ProgramState<Self>> {
        let completion = self.completion;
        Ok(ProgramState::Completion { completion })
    }
}
