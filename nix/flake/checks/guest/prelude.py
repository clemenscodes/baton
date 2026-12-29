def wait_for_owner(application):
    machine.wait_until_succeeds(f"baton status | grep --line-regexp '  owner {application}'")


def wait_for_demand(application):
    machine.wait_until_succeeds(f"baton status | grep '^  demands .*{application}'")


def wait_for_user(application):
    machine.wait_until_succeeds(
        f"test -n \"$(for process in $(cat /sys/fs/cgroup/baton/gpu/{application}/cgroup.procs);"
        " do find /proc/$process/fd -lname '/dev/dri/renderD*'; done)\""
    )


def expect_access(application, expectation):
    access = machine.succeed(f"access {application}").strip()
    assert access == expectation, f"{application or 'the host'} is {access}, not {expectation}"


def start_guard(application, options=""):
    machine.succeed(
        f"systemd-run --unit=guard-{application} --uid=member --property=KillMode=process"
        f" $(command -v baton) run --lock gpu --application {application} {options}"
        " -- $(command -v application)"
    )


def run_guard(application, options, program):
    return machine.execute(
        f"su member --command 'baton run --lock gpu --application {application} {options}"
        f" -- {program}' 2>&1"
    )


def end_guard(application):
    machine.succeed(f"systemctl stop guard-{application}")


def kill_guard(application):
    machine.succeed(f"systemctl kill --signal=KILL --kill-whom=main guard-{application}")
    machine.wait_until_fails(f"systemctl is-active guard-{application}")


def expect_default_owner():
    wait_for_owner("light")
    wait_for_user("light")
    expect_access("", "denied")
    for application in ["first", "second", "third"]:
        expect_access(application, "denied")
    expect_access("light", "permitted")


machine.start(allow_reboot=True)
machine.wait_for_unit("multi-user.target")
expect_default_owner()

