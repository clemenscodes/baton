# The trial of a revision on a host

This plan proves a new revision of baton on a host whose installed revision already locks a GPU,
before the host takes the new one. It runs an acquisition, a deadline, the end of a guard and a
passthrough with the new programs, and it restores the state it found. It covers the steps of
`docs/ROADMAP.md` that a change of the ports of a lock can break.

The order of the demands and a guard that is killed need no GPU. They are proved before this trial with
real processes in a tree of their own, a cgroup below the root as `--hierarchy-directory`, directories
of their own for the system, the records and the pins, and a device file no driver serves. An open
answers there that the device is absent for the owner and that it is not permitted for everyone else.

## Why the host needs no switch

The programs run from the store under their full paths. The record of a lock, the device program and
its pinned maps must be the same in both revisions, which a comparison of `lock_document`,
`device/filter`, `instruction` and `system_kernel` between them shows before the trial. Where one of
them differs, this plan does not apply. The service of the default owner, the rules of udev and the
rule of sudo go on using the installed programs, so both revisions work on one record during the
trial.

## Before the trial

- The owner is present, agreed to the time and opens the root shell. Nobody else starts one.
- No other application owns the lock or waits for it, and no guest uses the GPU.
- The desktop of the owner runs on another GPU.
- No step passes `--force`. A step that waits for a user of the GPU ends at its deadline.

A user shell builds both programs, and their paths enter the root shell by hand.

```bash
nix build --no-link --print-out-paths .#baton .#baton_host
```

The root shell sets the names of the trial. The elevation program is `env`, since the shell already
runs as root, so the helper finds `con2fbmap` and `nvidia-smi` in the path of the shell. `installed` is
the helper of the installed revision, never the installed `baton`, since that program follows the
variables of the trial and would run the new helper.

```bash
set -u
lock=rtx3080
address=0000:03:00.0
application=resolve
guest=winix
installed="$(grep --only-matching "/nix/store/[^' ]*/bin/baton_host" "$(command -v baton)")"
new=<path of baton>/bin/baton
export BATON_HOST_PROGRAM=<path of baton_host>/bin/baton_host
export BATON_ELEVATION_PROGRAM="$(command -v env)"
export BATON_ELEVATION_ARGUMENT=--
state="$(mktemp --directory)"
drivers() {
  for function in /sys/bus/pci/devices/"${address%.*}".*; do
    echo "$function $(basename "$(readlink "$function/driver")") $(cat "$function/driver_override")"
  done
}
```

`command -v con2fbmap nvidia-smi` prints both paths, otherwise the trial does not start.

## The state to restore

```bash
"$BATON_HOST_PROGRAM" status | tee "$state/status"
drivers | tee "$state/drivers"
cp "/run/baton/$lock.json" "$state/record.json"
```

The trial starts only from this state, and it ends only in it.

- The owner is the default owner, the demands are empty and the passthrough is off.
- The eligible applications are the ones the configuration of the host names.
- Every function of the card has the driver of the host and no `driver_override`.
- The persistence of the GPU has its former value, which `persistence_presence` of the record
  remembers only during a passthrough.
- The service of the default owner runs, and its program uses the GPU again.

The numbers of the card and of its render node may differ after a passthrough, since the kernel
numbers them again. The files of the lock then name the new numbers, and that is no deviation.

## The steps

Every step ends the trial when its result differs, and the section about the way back follows.

1. **Reading.** `"$BATON_HOST_PROGRAM" status` prints what `"$installed" status` prints, and
   `"$BATON_HOST_PROGRAM" users --lock "$lock"` names the program of the default owner alone.
2. **Refresh.** `"$BATON_HOST_PROGRAM" refresh` exits with 0, and the status is unchanged.
3. **Denial.** `nvidia-smi --id="$address"` in the root shell, outside the lock, does not reach the
   GPU.
4. **Acquisition.** The default owner yields, the program reaches the GPU, and the guard passes the
   exit code on, so the second command prints 7.

   ```bash
   "$new" run --lock "$lock" --application "$application" --deadline 30000 -- nvidia-smi --id="$address"
   "$new" run --lock "$lock" --application "$application" --deadline 30000 -- sh -c 'exit 7'; echo $?
   ```

   After each of them the service of the default owner gets the GPU back, which the status shows.
5. **Deadline and signal.** The second run fails after its deadline and names the owner. The signal
   ends `sleep`, the guard releases the lock and `wait` returns.

   ```bash
   "$new" run --lock "$lock" --application "$application" --deadline 30000 -- sleep 120 &
   guard=$!
   until "$BATON_HOST_PROGRAM" status | grep --quiet "owner $application"; do sleep 1; done
   "$new" run --lock "$lock" --application "$guest" --deadline 1000 -- true; echo $?
   kill -TERM "$guard"
   wait "$guard"; echo $?
   ```

6. **Passthrough without a guest.** Inside the lock every function of the card has the driver
   `vfio-pci`, and `/dev/vfio` contains the file of its group. After the end the drivers are those of
   the recorded state.

   ```bash
   export -f drivers
   export address
   "$new" run --lock "$lock" --application "$guest" --deadline 30000 --passthrough -- \
     bash -c 'drivers; ls -l /dev/vfio'
   drivers | diff "$state/drivers" - && echo restored
   ```

7. **Acquisition after the passthrough.** Step 4 runs again, since the kernel numbered the card again.
8. **The end.** The status equals the recorded one but for the numbers of the device files, and the
   service of the default owner is active.

## After the switch

The trial runs the new programs beside the installed ones, so what the host itself starts is proved
only once it has the new revision. The generation before the switch remains the way back, and nobody
removes it before this list is done. The owner is present for every item.

1. **The programs.** `baton` and the rule of sudo name the new programs, `baton status` prints the
   lock as before, and the activation of the switch printed no refused admission.
2. **The service of the default owner.** Its guard is the new program, it owns the lock and uses the
   GPU. A service that the switch did not restart still runs the former guard, so the owner restarts
   it once. An acquisition ends it, and it gets the GPU back after the release.
3. **The rules of udev.** After a passthrough and its release the log of the kernel and of udev names
   no failed program, and the status names the files the GPU has now.
4. **A guest with the GPU.** The guest starts through its hypervisor, sees the GPU and shows a
   picture. The host reaches the GPU neither before the guest ends nor outside the lock after it.
   After the guest the functions have the driver of the host, the passthrough is off, and the default
   owner has the GPU again. The disk of the guest is a snapshot.
5. **A boot.** The owner restarts the host. Before anything else is started the status names the lock
   with its eligible applications and its default owner, `nvidia-smi` outside the lock does not reach
   the GPU, and the service of the default owner uses it. This proves the enclosure at the bind of the
   driver, since the record and the pinned maps end with the running system.

A deviation ends the list. The owner then returns to the generation before the switch and restarts the
host, so the GPU is enclosed anew by the former programs.

## The way back

- A lock whose owner no longer runs is released with
  `"$installed" release --lock "$lock" --application <owner>`, which also returns a GPU from
  vfio-pci.
- A function that has no driver after that release returns to the one of the host by hand.

  ```bash
  echo > "/sys/bus/pci/devices/$address/driver_override"
  echo "$address" > /sys/bus/pci/drivers_probe
  "$BATON_HOST_PROGRAM" refresh
  ```

- The default owner takes the lock again by itself, since its service starts it again.
- A restart of the host is the last way and only the owner starts it. The installed generation then
  encloses the GPU anew, since the switch has not happened.
