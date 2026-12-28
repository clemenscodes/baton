# process_infrastructure_signal_trap_signal_hook

The adapter of the port SignalTrap of process_application over the safe API of the crate signal-hook. It traps SIGTERM, SIGINT and SIGHUP from the start of a supervision until the program ended, and after the lift every later signal runs its default action. Its tests run with
`cargo nextest run --profile debug -p process_infrastructure_signal_trap_signal_hook`.

## The book

- [The crate](docs/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
