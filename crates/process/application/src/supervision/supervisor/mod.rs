use crate::completion::Completion;
use crate::pause::Pause;
use crate::program_state::ProgramState;
use crate::running_program::RunningProgram;
use crate::signal_trap::SignalTrap;
use crate::signal_trap::signal_presence::SignalPresence;
use crate::spawner::Spawner;
use crate::supervision::Supervision;
use crate::supervision::error::SupervisionError;
use crate::supervision::ports::SupervisionPorts;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProgramSupervisor<PortsType> {
    supervision_ports: PortsType,
}

impl<PortsType> Layer for ProgramSupervisor<PortsType> {
    type Layer = ApplicationLayer;
}

impl<PortsType> ApplicationService for ProgramSupervisor<PortsType> {}

impl<PortsType> From<PortsType> for ProgramSupervisor<PortsType> {
    fn from(supervision_ports: PortsType) -> Self {
        Self { supervision_ports }
    }
}

impl<PortsType: SupervisionPorts> SynchronousCommandHandler<Supervision>
    for ProgramSupervisor<PortsType>
{
    type Outcome = Result<Completion, SupervisionError>;

    fn dispatch_command(&self, supervision: Supervision) -> Self::Outcome {
        let signal_trap = self.supervision_ports.signal_trap();
        signal_trap
            .try_arm_trap()
            .map_err(|error| SupervisionError::SignalTrap { error })?;
        let completion_outcome = self.try_supervise_program(&supervision);
        signal_trap.lift_trap();
        completion_outcome
    }
}

impl<PortsType: SupervisionPorts> ProgramSupervisor<PortsType> {
    fn try_supervise_program(
        &self,
        supervision: &Supervision,
    ) -> Result<Completion, SupervisionError> {
        let mut running_program = self
            .supervision_ports
            .spawner()
            .try_start_invocation(supervision.invocation())
            .map_err(|error| SupervisionError::ProgramStart { error })?;
        let signal_trap = self.supervision_ports.signal_trap();
        loop {
            let program_state = running_program
                .try_poll_state()
                .map_err(|error| SupervisionError::ProgramWait { error })?;
            running_program = match program_state {
                ProgramState::Completion { completion } => return Ok(completion),
                ProgramState::Execution { running_program } => running_program,
            };
            running_program = match signal_trap.poll_signal_presence() {
                SignalPresence::Presence => running_program
                    .try_request_end()
                    .map_err(|error| SupervisionError::ProgramWait { error })?,
                SignalPresence::Absence => running_program,
            };
            self.supervision_ports
                .pause()
                .wait_duration(supervision.check_interval());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::Invocation;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::layer::InfrastructureLayer;
    use domain_driven_design_application::port::{DrivenPort, Port};
    use std::collections::VecDeque;
    use std::io;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    mod fixture {
        use super::*;

        type CompletionOutcome = Result<Option<Completion>, io::ErrorKind>;

        #[derive(Debug)]
        pub(crate) struct FixturePorts {
            pub(crate) entries: Arc<Mutex<Vec<String>>>,
            pub(crate) signal_trap_outcome: Result<(), io::ErrorKind>,
            pub(crate) spawner_outcome: Result<(), io::ErrorKind>,
            pub(crate) request_outcome: Result<(), io::ErrorKind>,
            pub(crate) completion_outcomes: Vec<CompletionOutcome>,
            pub(crate) signal_presences: Mutex<VecDeque<SignalPresence>>,
        }

        impl Default for FixturePorts {
            fn default() -> Self {
                Self {
                    entries: Arc::new(Mutex::new(Vec::new())),
                    signal_trap_outcome: Ok(()),
                    spawner_outcome: Ok(()),
                    request_outcome: Ok(()),
                    completion_outcomes: Vec::new(),
                    signal_presences: Mutex::new(VecDeque::new()),
                }
            }
        }

        impl FixturePorts {
            fn push_entry(&self, entry: &str) {
                self.entries.lock().unwrap().push(String::from(entry));
            }

            pub(crate) fn entries_factory(&self) -> Vec<String> {
                self.entries.lock().unwrap().clone()
            }
        }

        impl Layer for FixturePorts {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for FixturePorts {}

        impl Port for FixturePorts {}

        impl DrivenPort for FixturePorts {}

        impl Spawner for FixturePorts {
            type RunningProgram = FixtureProgram;

            fn try_spawn_invocation(&self, _: &Invocation) -> io::Result<Completion> {
                Err(io::Error::from(io::ErrorKind::Unsupported))
            }

            fn try_start_invocation(&self, _: &Invocation) -> io::Result<FixtureProgram> {
                self.push_entry("start");
                let completions = VecDeque::from(self.completion_outcomes.clone());
                let request_outcome = self.request_outcome;
                let entries = Arc::clone(&self.entries);
                self.spawner_outcome
                    .map_err(io::Error::from)
                    .map(|()| FixtureProgram {
                        completions,
                        request_outcome,
                        entries,
                    })
            }
        }

        impl SignalTrap for FixturePorts {
            fn try_arm_trap(&self) -> io::Result<()> {
                self.push_entry("trap");
                self.signal_trap_outcome.map_err(io::Error::from)
            }

            fn poll_signal_presence(&self) -> SignalPresence {
                self.signal_presences
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(SignalPresence::Absence)
            }

            fn lift_trap(&self) {
                self.push_entry("lift");
            }
        }

        impl Pause for FixturePorts {
            fn wait_duration(&self, duration: Duration) {
                self.push_entry(&format!("pause {}", duration.as_millis()));
            }
        }

        impl SupervisionPorts for &FixturePorts {
            type Spawner = FixturePorts;
            type SignalTrap = FixturePorts;
            type Pause = FixturePorts;

            fn spawner(&self) -> &FixturePorts {
                self
            }

            fn signal_trap(&self) -> &FixturePorts {
                self
            }

            fn pause(&self) -> &FixturePorts {
                self
            }
        }

        #[derive(Debug)]
        pub(crate) struct FixtureProgram {
            completions: VecDeque<CompletionOutcome>,
            request_outcome: Result<(), io::ErrorKind>,
            entries: Arc<Mutex<Vec<String>>>,
        }

        impl RunningProgram for FixtureProgram {
            fn try_wait_completion(self) -> io::Result<Completion> {
                Err(io::Error::from(io::ErrorKind::Unsupported))
            }

            fn try_request_end(self) -> io::Result<Self> {
                self.entries.lock().unwrap().push(String::from("request"));
                self.request_outcome.map_err(io::Error::from).map(|()| self)
            }

            fn try_poll_state(mut self) -> io::Result<ProgramState<Self>> {
                self.entries.lock().unwrap().push(String::from("poll"));
                let completion_outcome = self.completions.pop_front().unwrap();
                completion_outcome
                    .map_err(io::Error::from)
                    .map(|completion| match completion {
                        Some(completion) => ProgramState::Completion { completion },
                        None => ProgramState::Execution {
                            running_program: self,
                        },
                    })
            }
        }

        pub(crate) fn supervision_factory() -> Supervision {
            Supervision::from((Invocation::default(), Duration::from_millis(200)))
        }

        pub(crate) fn failure_factory(code: i32) -> Completion {
            Completion::Failure {
                status: format!("exit status: {code}"),
                maybe_code: Some(code),
            }
        }

        pub(crate) fn signal_factory(
            completion_outcomes: Vec<CompletionOutcome>,
            signal_presences: &[SignalPresence],
        ) -> FixturePorts {
            let signal_presences = VecDeque::from_iter(signal_presences.iter().copied());
            FixturePorts {
                completion_outcomes,
                signal_presences: Mutex::new(signal_presences),
                ..FixturePorts::default()
            }
        }
    }

    #[test]
    fn a_program_that_ends_by_itself_answers_its_completion_and_gets_no_request() {
        let output = Vec::new();
        let success = Completion::Success { output };
        let completions = [success, fixture::failure_factory(3)];

        let outcomes = completions.clone().map(|completion| {
            let fixture_ports = fixture::signal_factory(vec![Ok(None), Ok(Some(completion))], &[]);
            let program_supervisor = ProgramSupervisor::from(&fixture_ports);
            let outcome = program_supervisor.dispatch_command(fixture::supervision_factory());
            (outcome.unwrap(), fixture_ports.entries_factory())
        });

        let entries = ["trap", "start", "poll", "pause 200", "poll", "lift"].map(String::from);
        let entries = Vec::from(entries);
        let expectations = completions.map(|completion| (completion, entries.clone()));
        assert_eq!(outcomes, expectations);
    }

    #[test]
    fn a_signal_that_arrives_before_the_start_reaches_the_program_once_it_runs() {
        let completion = fixture::failure_factory(143);
        let fixture_ports = fixture::signal_factory(
            vec![Ok(None), Ok(Some(completion.clone()))],
            &[SignalPresence::Presence],
        );

        let outcome = ProgramSupervisor::from(&fixture_ports)
            .dispatch_command(fixture::supervision_factory());

        assert_eq!(outcome.unwrap(), completion);
        assert_eq!(
            fixture_ports.entries_factory(),
            [
                "trap",
                "start",
                "poll",
                "request",
                "pause 200",
                "poll",
                "lift"
            ]
        );
    }

    #[test]
    fn every_signal_while_the_program_runs_is_one_request_and_the_completion_is_awaited() {
        let completion = fixture::failure_factory(42);
        let signal_trap_sequences = [
            vec![SignalPresence::Absence, SignalPresence::Presence],
            vec![
                SignalPresence::Presence,
                SignalPresence::Absence,
                SignalPresence::Presence,
            ],
        ];

        let outcomes = signal_trap_sequences.map(|signal_presences| {
            let completion_outcomes = vec![
                Ok(None),
                Ok(None),
                Ok(None),
                Ok(None),
                Ok(Some(completion.clone())),
            ];
            let fixture_ports = fixture::signal_factory(completion_outcomes, &signal_presences);
            let program_supervisor = ProgramSupervisor::from(&fixture_ports);
            let outcome = program_supervisor.dispatch_command(fixture::supervision_factory());
            let entries = fixture_ports.entries_factory();
            let request_count = entries.iter().filter(|entry| *entry == "request").count();
            assert!(entries.last().is_some_and(|entry| entry == "lift"));
            (outcome.unwrap(), request_count)
        });

        assert_eq!(outcomes, [(completion.clone(), 1), (completion, 2)]);
    }

    #[test]
    fn a_trap_that_cannot_be_armed_starts_nothing_and_lifts_nothing() {
        let fixture_ports = fixture::FixturePorts {
            signal_trap_outcome: Err(io::ErrorKind::InvalidInput),
            ..fixture::FixturePorts::default()
        };

        let outcome = ProgramSupervisor::from(&fixture_ports)
            .dispatch_command(fixture::supervision_factory());

        assert!(matches!(outcome, Err(SupervisionError::SignalTrap { .. })));
        assert_eq!(fixture_ports.entries_factory(), ["trap"]);
    }

    #[test]
    fn a_program_that_never_starts_is_an_error_and_lifts_the_trap() {
        let fixture_ports = fixture::FixturePorts {
            spawner_outcome: Err(io::ErrorKind::NotFound),
            ..fixture::FixturePorts::default()
        };

        let outcome = ProgramSupervisor::from(&fixture_ports)
            .dispatch_command(fixture::supervision_factory());

        assert!(matches!(
            outcome,
            Err(SupervisionError::ProgramStart { .. })
        ));
        assert_eq!(fixture_ports.entries_factory(), ["trap", "start", "lift",]);
    }

    #[test]
    fn a_poll_or_a_request_that_fails_is_an_error_and_lifts_the_trap() {
        let fixture_ports = [
            fixture::signal_factory(vec![Err(io::ErrorKind::Other)], &[]),
            fixture::FixturePorts {
                request_outcome: Err(io::ErrorKind::PermissionDenied),
                ..fixture::signal_factory(vec![Ok(None)], &[SignalPresence::Presence])
            },
        ];

        let outcomes = fixture_ports.map(|fixture_ports| {
            let program_supervisor = ProgramSupervisor::from(&fixture_ports);
            let outcome = program_supervisor.dispatch_command(fixture::supervision_factory());
            (outcome, fixture_ports.entries_factory())
        });

        assert!(outcomes.iter().all(|(outcome, entries)| {
            matches!(outcome, Err(SupervisionError::ProgramWait { .. }))
                && entries.last().is_some_and(|entry| entry == "lift")
        }));
    }
}
