device = "/sys/bus/pci/devices/0000:01:00.0"
driver = machine.succeed(f"readlink {device}/driver")
machine.succeed(
    "systemd-run --unit=guard-first --uid=member $(command -v baton)"
    " run --lock gpu --application first --passthrough -- $(command -v sleep) infinity"
)
machine.wait_until_succeeds("baton status | grep --line-regexp '  passthrough on'")
machine.succeed(f"readlink {device}/driver | grep '/vfio-pci$'")
group = machine.succeed(f"basename $(readlink {device}/iommu_group)").strip()
minor = int(machine.succeed(f"stat --format=%Lr /dev/vfio/{group}"))
major = int(machine.succeed(f"stat --format=%Hr /dev/vfio/{group}"))
machine.succeed(f"baton status | grep 'device files .*character {major}:{minor}\\b'")

end_guard("first")
machine.wait_until_succeeds("baton status | grep --line-regexp '  passthrough off'")
assert machine.succeed(f"readlink {device}/driver") == driver
expect_default_owner()
