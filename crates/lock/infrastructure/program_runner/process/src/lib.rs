mod configuration;
mod error;

pub use configuration::RunnerConfiguration;
pub use error::ProgramRunnerError;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use lock_application::program_runner::ProgramRunner as ProgramRunnerPort;
use process_application::completion::Completion;
use process_application::invocation::Invocation;
use process_application::invocation::stream::Stream;
use process_application::supervision::Supervision;
use process_application::supervision::error::SupervisionError;
use std::ffi::OsString;
use std::process;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProgramRunner<SupervisorType> {
    runner_configuration: RunnerConfiguration,
    program_supervisor: SupervisorType,
}

impl<SupervisorType> Layer for ProgramRunner<SupervisorType> {
    type Layer = InfrastructureLayer;
}

impl<SupervisorType> Adapter for ProgramRunner<SupervisorType> {}

impl<SupervisorType> Port for ProgramRunner<SupervisorType> {}

impl<SupervisorType> DrivenPort for ProgramRunner<SupervisorType> {}

impl<SupervisorType> From<(RunnerConfiguration, SupervisorType)> for ProgramRunner<SupervisorType> {
    fn from(
        (runner_configuration, program_supervisor): (RunnerConfiguration, SupervisorType),
    ) -> Self {
        Self {
            runner_configuration,
            program_supervisor,
        }
    }
}

impl<SupervisorType> ProgramRunnerPort for ProgramRunner<SupervisorType>
where
    SupervisorType: SynchronousCommandHandler<Supervision, Outcome = Result<Completion, SupervisionError>>,
{
    type Error = ProgramRunnerError;

    fn guard_identifier(&self) -> u32 {
        process::id()
    }

    fn try_spawn_program(&self, program_texts: &[String]) -> Result<i32, ProgramRunnerError> {
        let Some((program_text, argument_texts)) = program_texts.split_first() else {
            return Err(ProgramRunnerError::ProgramAbsence);
        };
        let program = OsString::from(program_text);
        let arguments = Vec::from_iter(argument_texts.iter().map(OsString::from));
        let invocation = Invocation::from((program, arguments, Stream::Inheritance));
        let check_interval = self.runner_configuration.check_interval();
        let supervision = Supervision::from((invocation, check_interval));
        let program_text = String::from(program_text);
        match self.program_supervisor.dispatch_command(supervision) {
            Ok(Completion::Success { .. }) => Ok(0),
            Ok(Completion::Failure {
                maybe_code: Some(exit_code),
                ..
            }) => Ok(exit_code),
            Ok(Completion::Failure {
                maybe_code: None,
                status,
            }) => Err(ProgramRunnerError::Signal {
                program_text,
                status,
            }),
            Err(error) => Err(ProgramRunnerError::from((program_text, error))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_driven_design_application::layer::ApplicationLayer;
    use std::collections::VecDeque;
    use std::io;
    use std::sync::Mutex;
    use std::time::Duration;

    mod fixture {
        use super::*;

        type SupervisionOutcome = Result<Completion, SupervisionError>;

        #[derive(Debug)]
        pub(crate) struct FixtureProgramSupervisor {
            pub(crate) supervisions: Mutex<Vec<Supervision>>,
            supervision_outcomes: Mutex<VecDeque<SupervisionOutcome>>,
        }

        impl Layer for FixtureProgramSupervisor {
            type Layer = ApplicationLayer;
        }

        impl SynchronousCommandHandler<Supervision> for FixtureProgramSupervisor {
            type Outcome = SupervisionOutcome;

            fn dispatch_command(&self, supervision: Supervision) -> SupervisionOutcome {
                self.supervisions.lock().unwrap().push(supervision);
                let mut supervision_outcomes = self.supervision_outcomes.lock().unwrap();
                supervision_outcomes.pop_front().unwrap()
            }
        }

        pub(crate) fn program_runner_factory(
            supervision_outcomes: Vec<SupervisionOutcome>,
        ) -> ProgramRunner<FixtureProgramSupervisor> {
            let runner_configuration = RunnerConfiguration::from(Duration::from_millis(200));
            let fixture_program_supervisor = FixtureProgramSupervisor {
                supervisions: Mutex::new(Vec::new()),
                supervision_outcomes: Mutex::new(VecDeque::from(supervision_outcomes)),
            };
            ProgramRunner::from((runner_configuration, fixture_program_supervisor))
        }

        pub(crate) fn failure_factory(status: &str, maybe_code: Option<i32>) -> Completion {
            let status = String::from(status);
            Completion::Failure { status, maybe_code }
        }
    }

    #[test]
    fn a_program_runs_under_supervision_with_its_arguments_and_answers_its_exit_code() {
        let output = Vec::new();
        let program_runner = fixture::program_runner_factory(vec![
            Ok(Completion::Success { output }),
            Ok(fixture::failure_factory("exit status: 3", Some(3))),
        ]);
        let program_texts = [String::from("davinci-resolve"), String::from("--render")];

        let exit_code = [
            program_runner.try_spawn_program(&program_texts).unwrap(),
            program_runner.try_spawn_program(&program_texts).unwrap(),
        ];

        assert_eq!(exit_code, [0, 3]);
        let supervisions = program_runner
            .program_supervisor
            .supervisions
            .lock()
            .unwrap();
        let invocation = supervisions[0].invocation();
        assert_eq!(invocation.program(), "davinci-resolve");
        assert_eq!(invocation.arguments(), [OsString::from("--render")]);
        assert_eq!(invocation.stream(), Stream::Inheritance);
        assert_eq!(supervisions[0].check_interval(), Duration::from_millis(200));
        assert_eq!(program_runner.guard_identifier(), process::id());
    }

    #[test]
    fn a_program_a_signal_ended_and_no_program_are_errors() {
        let status = "signal: 9 (SIGKILL)";
        let program_runner = fixture::program_runner_factory(vec![Ok(fixture::failure_factory(
            status, None,
        ))]);

        let error = [
            program_runner.try_spawn_program(&[String::from("davinci-resolve")]),
            program_runner.try_spawn_program(&[]),
        ];

        assert_eq!(
            error[0].as_ref().unwrap_err().to_string(),
            "davinci-resolve ended with signal: 9 (SIGKILL)"
        );
        assert!(matches!(error[1], Err(ProgramRunnerError::ProgramAbsence)));
    }

    #[test]
    fn a_supervision_that_fails_is_an_error_that_names_the_program() {
        let error = io::Error::from(io::ErrorKind::NotFound);
        let program_runner = fixture::program_runner_factory(vec![Err(
            SupervisionError::ProgramStart { error },
        )]);

        let error = program_runner.try_spawn_program(&[String::from("openrgb")]);

        assert_eq!(
            error.unwrap_err().to_string(),
            "openrgb could not be started, entity not found"
        );
    }
}
