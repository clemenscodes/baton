# The ubiquitous language

| Word | What it means |
|---|---|
| Argument | One word an invocation hands its program after the name of the program. |
| Capture | The stream whose standard output the spawner collects and hands back in the completion, while the standard error stays inherited. |
| Check Interval | The time between two checks of a program under supervision. |
| Completion | How a program ended, a success with its captured output or a failure with its status. |
| Completion Outcome | The completion of a program under supervision, or the error of its start or of its wait. |
| Duration | The time a pause waits. |
| Execution | The state of a program that still runs, with the program itself. |
| Failure | The completion of a program that ended with a status other than zero. |
| Inheritance | The stream that hands the program the terminal of the caller, so a person sees and types into it. |
| Invocation | A program with its arguments, its variables and the stream it writes its output to, everything a spawner needs to start it. |
| Lift Trap | To hand every later signal back to its default action, once the program ended. |
| Maybe Code | The exit code of a program that ended in a failure, if the system names one. |
| Name | The name of a variable of the environment. |
| Output | The bytes a program wrote to its standard output under a capture. |
| Pause | The driven port that waits the interval between two checks of a program. |
| Poll Signal Presence | To look whether a signal of an end arrived since the last look and to clear it. |
| Presence | The signal presence of a signal the trap caught. |
| Process Application | The crate process_application, the start of a program, its supervision and its end, with the ports of the spawner, the signals and the pause. |
| Program | The name or the path of the executable an invocation starts, such as qemu-system-x86_64 or ssh. |
| Program Start | The error of a program that could not be started. |
| Program State | The state of a started program at one poll, its completion or its execution. |
| Program Supervisor | The application service that starts the program of a supervision, asks it to end whenever a signal of an end arrives, and answers its completion. |
| Program Wait | The error of a wait for a program that failed. |
| Request End | To ask a running program to end, with the signal of termination where the host has one, and never with a kill. |
| Running Program | A program a spawner started and that may still run, which the caller waits for once its own work beside it is done. |
| Signal Presence | Whether a signal of an end arrived since the last look, its presence or its absence. |
| Signal Trap | The driven port that catches the signals of an end a supervisor gets while its program runs. |
| Spawn Invocation | To start the program of an invocation and to wait until it ends. |
| Spawner | The driven port that starts the program of an invocation, the one seam between baton and the processes of the operating system. |
| Start Invocation | To start the program of an invocation and to hand back the running program without waiting for it. |
| Status | The text of the exit status of a program that did not end with zero, as the operating system reports it. |
| Stream | Where the output of a program goes, captured for the caller or inherited from the terminal of the caller. |
| Success | The completion of a program that ended with the status zero, with the output it wrote where its stream was a capture. |
| Supervision | The command to run a program to its end under a supervisor, with its invocation and the interval between two checks. |
| Supervision Error | The error of a supervision whose signals could not be trapped, whose program never started or could not be waited for. |
| Supervision Ports | The ports a supervisor drives, the spawner, the signal trap and the pause. |
| Supervisor | The module of the program supervisor. |
| Try Arm Trap | To start to catch the signals of an end, before the program starts. |
| Try Poll State | To read the state of a started program without a wait. |
| Try Supervise Program | To start a program, to check it every interval, to ask it to end once a signal arrived, and to answer its completion. |
| Value | The value of a variable of the environment. |
| Variable | One variable of the environment an invocation sets for its program, with its name and its value. |
| Wait Completion | To wait until a running program ends and to hand back its completion. |
| Wait Duration | To wait for the duration of a pause. |
