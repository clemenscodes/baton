use crate::completion::Completion;
use crate::program_state::ProgramState;
use std::io;

pub trait RunningProgram: Send + Sized {
    fn try_wait_completion(self) -> io::Result<Completion>;

    fn try_request_end(self) -> io::Result<Self>;

    fn try_poll_state(self) -> io::Result<ProgramState<Self>>;
}
