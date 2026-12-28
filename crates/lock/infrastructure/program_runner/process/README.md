# lock_infrastructure_program_runner_process

The adapter of the port ProgramRunner of lock_application over the supervision of process_application. It hands the program of a guard run with the check interval of its `RunnerConfiguration` to the supervisor it contains, lets the guard live until the program ends, and turns the completion into an exit code. The supervisor forwards every signal of an end to the program as a request to end, so a supervisor of services or a terminal that ends the guard ends its program too and the guard still releases the lock. Its tests run with
`cargo nextest run --profile debug -p lock_infrastructure_program_runner_process`.

## The book

- [The crate](docs/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
