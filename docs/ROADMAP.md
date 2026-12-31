# Roadmap

This page states the finished product, what it must do and how it is proved on a host. How the lock
works and why lives in `docs/designs/BATON.md`. A decision of the owner is recorded here and remains
valid until the owner changes it.

## The goal

Every GPU of a host that is under a lock is used by exactly one eligible application at a time, and
by no other process. An application gets the GPU when it needs it, around the problems of the driver
and of the operating system, whether it runs on the host or is a guest of a virtual machine, and on a system
with a single GPU as on one with a second GPU.

## The requirements

- The kernel enforces a lock with one device program at the root of the unified hierarchy, and no
  service manager can lift it.
- A lock knows its eligible applications, and only one of them owns it.
- An acquisition is a demand. It waits for the GPU, gives up after a deadline, or with `--force` ends
  the users of the GPU, as its caller chooses.
- A process that uses the GPU is never ended without `--force`.
- An acquisition with `--passthrough` binds the GPU to vfio-pci, and its release gives the GPU back
  to the driver of the host.
- No daemon stores the state, and an owner that ends without a release lets the lock pass on.
- baton writes no persistent host configuration and depends on no init system.
- The whole tree is green under `moon ci --downstream deep --include-relations`, and every crate
  obeys `docs/STYLE.md` and `docs/ARCHITECTURE.md`.

## The proof on a host

The proof runs on a host with a GPU under a lock, with the owner present, since it changes who may
open that GPU.

The one gap no lock closes is a descriptor a program opened before the enclosure, since the program
never revokes a descriptor. The rule of udev therefore encloses a GPU at the bind of its driver,
before any service starts.

1. With the GPU locked and one eligible application under `run`, a shell outside the lock cannot open
   the file of the driver of the GPU or its render node, and the application uses the GPU.
2. A `run` of another eligible application waits and gets the GPU once the first ends, with a
   `--deadline` it fails and names the owner, and with `--force` it ends the owner and gets the GPU.
   Two waiting demands are served in their order. A `run` of an application that is not eligible is
   refused, and a guard killed with `SIGKILL` lets the lock pass on. A guard ended with `SIGTERM`,
   `SIGINT` or `SIGHUP` ends its program with `SIGTERM`, waits for it and releases the lock.
3. A unit of a service manager with a device policy, a program started from a terminal multiplexer and
   a program a portal starts are all denied the GPU.
4. A `run --passthrough` of a hypervisor binds the GPU to vfio-pci with no user outside its owner,
   starts the guest inside the lock, and `refresh` follows the renumbered card after the release.
5. A single GPU is proved with a cgroup of a trial as the default owner, which plays the desktop. A
   `run` of another eligible application waits for it or, with `--force`, ends it, and the end of the
   `run` gives the GPU back to the default owner.

The checks `virtual_machine-<case>` of the flake prove the lock without a host and without the owner, in a
guest with a virtual GPU. They cover the enclosure at the boot and its repetition, the order of the demands, a deadline,
every killed guard, a single GPU and the binding to vfio-pci. A host proves what a virtual GPU does not
have, the driver of NVIDIA with its persistence and its drain, a guest that uses the GPU, and the
device policies, multiplexers and portals of a desktop.

## Decided by the owner

- A default owner may yield, chosen per lock, so a controller of the lights of a card ends at every
  acquisition and gets the GPU back after the release.
- The helper reaches a locked GPU through a cgroup of its own, `baton/host`, which no lock is named
  after.
- A host encloses its locks through a rule of udev of the module of NixOS, never through an init,
  and other projects reach a lock through the module.
- The lock is an allowlist, never a denylist.
- The lock is a mutex around GPUs and works for a system with a single GPU.
- An acquisition is a demand, waiting or forcing is the choice of the caller, and only `--force` ends
  a process that uses the GPU.
- The binding to vfio-pci is the only knowledge of a passthrough.
- The cgroups of the applications live in the tree `/sys/fs/cgroup/baton`.
- The group of vfio of a bound GPU is locked too.
- The name is `baton`.
- The one call of the system call `bpf` lives in a crate of its own, `berkeley_packet_filter`, with a
  safe API, so baton forbids `unsafe` without an exception.

## Open until the owner decides

- `baton_host` reads the map of the consoles itself, through one call of the kernel in a crate of its
  own with a safe API, and no longer needs the program `con2fbmap`. The crate lives in a repository of
  its own, whose name the owner decides.
