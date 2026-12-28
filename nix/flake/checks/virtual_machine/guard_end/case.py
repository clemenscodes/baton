start_guard("first")
wait_for_user("first")
start_guard("second")
wait_for_demand("second")
kill_guard("first")

wait_for_owner("first")
wait_for_user("first")
wait_for_demand("second")
expect_access("second", "denied")

machine.succeed("kill $(cat /sys/fs/cgroup/baton/gpu/first/cgroup.procs)")
wait_for_owner("second")
wait_for_user("second")
expect_access("first", "denied")

end_guard("second")
expect_default_owner()
