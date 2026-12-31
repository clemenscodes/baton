def start_together():
    machine.succeed(
        "processes=();"
        " for position in 1 2 3 4; do"
        " start & processes+=($!);"
        " $HOST_PROGRAM refresh & processes+=($!);"
        " udevadm trigger --action=bind --settle /sys/bus/pci/devices/0000:01:00.0"
        " & processes+=($!);"
        " done;"
        " for process in ${processes[@]}; do wait $process || exit 1; done"
    )


status = machine.succeed("baton status")
start_together()
assert machine.succeed("baton status") == status, machine.succeed("baton status")
expect_default_owner()

message = machine.fail("$HOST_PROGRAM enclose --lock other --device 0000:01:00.0 2>&1")
assert "The lock gpu already contains the device 0000:01:00.0." in message, message
assert machine.succeed("baton status") == status, machine.succeed("baton status")
expect_default_owner()

machine.succeed("systemctl stop light")
machine.succeed("$HOST_PROGRAM remove --lock gpu")
start_together()
machine.succeed("systemctl start light")
expect_default_owner()
assert machine.succeed("baton status") == status, machine.succeed("baton status")
