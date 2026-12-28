# The ubiquitous language

| Word | What it means |
|---|---|
| Argument Texts | The arguments of the program of a guard run. |
| Check Interval | The time between two checks of the running program, 200 ms unless an option names another. |
| Configuration | The module of the runner configuration. |
| Lock Infrastructure Program Runner Process | The crate lock_infrastructure_program_runner_process, the adapter of the port ProgramRunner of lock_application over the supervision of a program in process_application. |
| Maybe Completion | The completion of the running program at a poll, none while it still runs. |
| Presence | The signal presence of a signal the trap caught. |
| Program Absence | The error of a guard run that names no program after --. |
| Program Runner | The adapter of the port ProgramRunner, which runs the program of a guard run through a spawner, forwards a trapped signal of an end to it as a request to end, and answers its exit code. |
| Program Runner Error | The error of a program that is absent, never started, could not be waited for or ended by a signal. |
| Program Runner Port | The port ProgramRunner as the adapter imports it. |
| Program Start | The error of a program that could not be started. |
| Program Supervisor | The handler of the supervision of a program that the runner hands every program to. |
| Program Text | The program of a guard run as a text in an error. |
| Program Wait | The error of a wait for a program that failed. |
| Runner Configuration | The configuration of a program runner, the interval between two checks of its running program. |
| Signal | The error of a program that a signal ended, so it has no exit code. |
| Signal Trap | The seam of the signals of an end the guard traps while its program runs, so a test raises no signal in its own process. |
| Spawner Type | The type of the spawner a program runner contains. |
| Status | The exit status of a program as the operating system reports it. |
| Supervisor Type | The type of the handler of a supervision a program runner contains. |
