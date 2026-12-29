machine.succeed("test \"$(ls -d /sys/class/graphics/fb[0-9]*)\" = /sys/class/graphics/fb0")
machine.succeed("readlink /sys/class/graphics/fb0 | grep 0000:01:00.0")

start_guard("first")
wait_for_demand("first")
wait_for_owner("light")
expect_access("light", "permitted")
expect_access("first", "denied")
end_guard("first")

start_guard("second", "--force")
wait_for_owner("second")
wait_for_user("second")
expect_access("light", "denied")
machine.succeed(
    "for console in $(grep --files-with-matches 'frame buffer' /sys/class/vtconsole/*/name);"
    " do grep 0 $(dirname $console)/bind; done"
)

end_guard("second")
expect_default_owner()
