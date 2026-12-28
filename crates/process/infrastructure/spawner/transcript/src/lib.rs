mod completion_record;
mod recorded_program;

pub use completion_record::CompletionRecord;
pub use recorded_program::RecordedProgram;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use process_application::completion::Completion;
use process_application::invocation::Invocation;
use process_application::spawner::Spawner as SpawnerPort;
use std::collections::VecDeque;
use std::io;
use std::sync::{Arc, Mutex};

#[derive(Debug, Default)]
pub struct Spawner {
    invocations: Mutex<Vec<Invocation>>,
    completions: Mutex<VecDeque<Option<Completion>>>,
    end_requests: Arc<Mutex<Vec<Invocation>>>,
}

impl Layer for Spawner {
    type Layer = InfrastructureLayer;
}

impl Adapter for Spawner {}

impl Port for Spawner {}

impl DrivenPort for Spawner {}

impl From<Vec<Option<Completion>>> for Spawner {
    fn from(completion_sequence: Vec<Option<Completion>>) -> Self {
        let invocations = Mutex::new(Vec::new());
        let completion_queue = VecDeque::from(completion_sequence);
        let completions = Mutex::new(completion_queue);
        let end_requests = Arc::new(Mutex::new(Vec::new()));
        Self {
            invocations,
            completions,
            end_requests,
        }
    }
}

impl From<Vec<CompletionRecord>> for Spawner {
    fn from(completion_records: Vec<CompletionRecord>) -> Self {
        let completion_sequence = Vec::<Option<Completion>>::from_iter(
            completion_records.into_iter().map(Option::from),
        );
        Self::from(completion_sequence)
    }
}

impl From<()> for Spawner {
    fn from(_: ()) -> Self {
        let completion_sequence = Vec::<Option<Completion>>::new();
        Self::from(completion_sequence)
    }
}

impl SpawnerPort for Spawner {
    type RunningProgram = RecordedProgram;

    fn try_spawn_invocation(&self, invocation: &Invocation) -> io::Result<Completion> {
        self.try_record_invocation(invocation)
    }

    fn try_start_invocation(&self, invocation: &Invocation) -> io::Result<RecordedProgram> {
        let completion = self.try_record_invocation(invocation)?;
        let end_requests = Arc::clone(&self.end_requests);
        let recorded_program = RecordedProgram::from((
            invocation.clone(),
            completion,
            end_requests,
        ));
        Ok(recorded_program)
    }
}

impl Spawner {
    pub fn invocations(&self) -> Vec<Invocation> {
        match self.invocations.lock() {
            Ok(invocations) => invocations.clone(),
            Err(poison) => poison.into_inner().clone(),
        }
    }

    pub fn end_requests(&self) -> Vec<Invocation> {
        match self.end_requests.lock() {
            Ok(end_requests) => end_requests.clone(),
            Err(poison) => poison.into_inner().clone(),
        }
    }

    fn try_record_invocation(&self, invocation: &Invocation) -> io::Result<Completion> {
        let mut invocations = match self.invocations.lock() {
            Ok(invocations) => invocations,
            Err(poison) => poison.into_inner(),
        };
        invocations.push(invocation.clone());
        let mut completions = match self.completions.lock() {
            Ok(completions) => completions,
            Err(poison) => poison.into_inner(),
        };
        let maybe_completion = completions.pop_front();
        match maybe_completion {
            Some(Some(completion)) => Ok(completion),
            Some(None) => Err(io::Error::from(io::ErrorKind::NotFound)),
            None => {
                let output = Vec::new();
                Ok(Completion::Success { output })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_application::invocation::stream::Stream;
    use process_application::program_state::ProgramState;
    use process_application::running_program::RunningProgram;
    use std::ffi::OsString;

    mod fixture {
        use super::*;

        pub(crate) fn invocation_factory(program: &str) -> Invocation {
            let arguments = Vec::new();
            Invocation::from((OsString::from(program), arguments, Stream::Capture))
        }
    }

    #[test]
    fn a_recording_spawner_hands_out_its_completions_in_order_and_records_every_invocation() {
        let status = String::from("exit status: 2");
        let failure = Completion::Failure {
            status,
            maybe_code: None,
        };
        let completion_sequence = vec![Some(failure.clone()), None];
        let spawner = Spawner::from(completion_sequence);
        let failure_invocation = fixture::invocation_factory("ip");
        let absence_invocation = fixture::invocation_factory("ssh");
        let success_invocation = fixture::invocation_factory("scp");

        let failure_outcome = spawner.try_spawn_invocation(&failure_invocation);
        let absence_outcome = spawner.try_start_invocation(&absence_invocation);
        let success_outcome = spawner
            .try_start_invocation(&success_invocation)
            .and_then(|recorded_program| recorded_program.try_wait_completion());

        let output = Vec::new();
        let success = Completion::Success { output };
        let absence_kind = absence_outcome.err().map(|error| error.kind());
        assert_eq!(failure_outcome.ok(), Some(failure));
        assert_eq!(absence_kind, Some(io::ErrorKind::NotFound));
        assert_eq!(success_outcome.ok(), Some(success));
        assert_eq!(
            spawner.invocations(),
            vec![failure_invocation, absence_invocation, success_invocation]
        );
    }

    #[test]
    fn a_spawner_of_records_replays_the_completion_of_every_record() {
        let output = vec![102, 98];
        let completion_records = vec![
            CompletionRecord::Output {
                output: output.clone(),
            },
            CompletionRecord::Absence,
        ];
        let spawner = Spawner::from(completion_records);
        let invocation = fixture::invocation_factory("con2fbmap");

        let success_outcome = spawner.try_spawn_invocation(&invocation);
        let absence_outcome = spawner.try_spawn_invocation(&invocation);

        let absence_kind = absence_outcome.err().map(|error| error.kind());
        assert_eq!(success_outcome.ok(), Some(Completion::Success { output }));
        assert_eq!(absence_kind, Some(io::ErrorKind::NotFound));
    }

    #[test]
    fn a_recorded_program_records_every_request_to_end_and_polls_its_completion() {
        let spawner = Spawner::from(());
        let invocation = fixture::invocation_factory("framelink");

        let program_state = spawner
            .try_start_invocation(&invocation)
            .and_then(RunningProgram::try_request_end)
            .and_then(RunningProgram::try_poll_state)
            .unwrap();

        let output = Vec::new();
        let expectation = Completion::Success { output };
        assert!(matches!(
            program_state,
            ProgramState::Completion { completion } if completion == expectation
        ));
        assert_eq!(spawner.end_requests(), vec![invocation]);
    }

    #[test]
    fn a_spawner_without_completions_succeeds_with_an_empty_output() {
        let spawner = Spawner::from(());
        let invocation = fixture::invocation_factory("qemu-img");

        let completion = spawner.try_spawn_invocation(&invocation).unwrap();

        let output = Vec::new();
        assert_eq!(completion, Completion::Success { output });
    }

    #[test]
    fn a_spawner_whose_locks_are_poisoned_still_records_and_answers() {
        let spawner = Spawner::from(());
        let invocation = fixture::invocation_factory("ip");

        let poison_outcome = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let _invocations = spawner.invocations.lock();
                    let _completions = spawner.completions.lock();
                    let _end_requests = spawner.end_requests.lock();
                    panic!("the lock holder fails.");
                })
                .join()
        });
        let outcome = spawner.try_spawn_invocation(&invocation);
        let recorded_program = spawner.try_start_invocation(&invocation).unwrap();
        let program_outcome = recorded_program.try_request_end();

        let output = Vec::new();
        let success = Completion::Success { output };
        assert!(poison_outcome.is_err());
        assert_eq!(outcome.ok(), Some(success));
        assert!(program_outcome.is_ok());
        assert_eq!(
            spawner.invocations(),
            vec![invocation.clone(), invocation.clone()]
        );
        assert_eq!(spawner.end_requests(), vec![invocation]);
    }
}
