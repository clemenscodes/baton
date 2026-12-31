# guest

The checks `virtual_machine-<case>`. Each boots a NixOS guest with `nixosModules.default` and proves one
case of a lock there with real processes, real cgroups, the real device program and the real rules of
udev and sudo. The guest has a virtual GPU behind a PCIe root port of its own, and nothing of a check
touches a GPU of the host.

| Case | What it proves |
|---|---|
| `boot_enclosure` | the boot and a restart of the same guest enclose the GPU, permit the default owner and deny every other process |
| `demand_order` | two waiting demands are served in their order, a deadline names the owner, and a guard passes the exit code of its program on |
| `enclosure_repetition` | starts of the host, refreshes and events of udev at the same time all succeed and leave one complete lock, with and without a lock before them, and a second lock never takes the GPU |
| `guard_end` | a program whose guard was killed owns the GPU until it ends, and the waiting demand gets it then |
| `passthrough` | a run with `--passthrough` binds the GPU to vfio-pci, the lock contains the file of its group, and the GPU returns to its driver and its default owner |
| `single_gpu` | with the locked GPU as the only one, a run waits for the default owner, a run with `--force` ends it and unbinds the console, and the default owner gets the GPU back |
| `waiter_end` | a guard that was killed while it waited never gets the GPU, and no permission remains with its application |

`prelude.py` contains what every case calls, and `<case>/case.py` its steps. A guard runs as a member of
the group of the module, so every case also uses the rule of sudo. A step waits for a state, never for a
time, and `globalTimeout` only ends a guest that hangs. It is half above the longest run of all guests
together on one core.

The guest of `passthrough` draws its console on its other GPU, `fbcon=map:1`. The kernel of the guest
crashes in `fbcon` when the virtual GPU returns to its driver as the only one with a console, with baton
and without it.

The builder needs the feature `kvm` of Nix.
