start_guard("first")
wait_for_user("first")
wait_for_demand("light")
code, message = run_guard("third", "--deadline 1000", "true")
assert code == 1 and "stayed in use by the owner first" in message, message

start_guard("second")
wait_for_demand("second")
start_guard("third")
wait_for_demand("third")
wait_for_owner("first")
expect_access("second", "denied")

end_guard("first")
wait_for_owner("second")
wait_for_user("second")
wait_for_demand("third")
expect_access("first", "denied")
expect_access("third", "denied")

end_guard("second")
wait_for_owner("third")
wait_for_user("third")
expect_access("second", "denied")

end_guard("third")
expect_default_owner()

code, message = run_guard("first", "", "sh -c \"exit 7\"")
assert code == 7, message
expect_default_owner()
