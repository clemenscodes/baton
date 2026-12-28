# process_application

The application of the start of a program and its end. `ProgramSupervisor` handles the command `Supervision`. It starts the program of an `Invocation`, checks it every interval, asks it to end whenever a signal of an end arrives, and answers its `Completion`. `SupervisionPorts` names the three driven ports it needs, the `Spawner` that starts a program, the `SignalTrap` that catches the signals and the `Pause` between two checks. The adapter of another family that starts a program names this crate. The family has no core, since every value of it crosses a port. Its tests run with
`cargo nextest run --profile debug -p process_application`.

## The book

- [The crate](docs/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
