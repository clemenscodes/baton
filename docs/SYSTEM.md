# What baton needs from the system

This page states everything baton expects from a Linux system, whatever builds that system. The module
of NixOS in `nix/flake/modules/baton` provides the part of it that belongs to baton. A system without
that module provides the same things in its own way, and the last section names who provides each of
them on NixOS.

## The kernel

| Option | Why baton needs it |
|---|---|
| `CONFIG_CGROUPS` | every application of a lock has a cgroup of its own |
| `CONFIG_BPF_SYSCALL` | loads the device program and its maps, and provides the file system bpffs |
| `CONFIG_CGROUP_BPF` | attaches the device program to the root of the unified hierarchy |
| `CONFIG_VT`, `CONFIG_FRAMEBUFFER_CONSOLE`, `CONFIG_VT_HW_CONSOLE_BINDING` | unbind a console of the kernel from a GPU and bind it again, on a system that draws consoles |
| `CONFIG_VFIO`, `CONFIG_VFIO_GROUP`, `CONFIG_VFIO_PCI` | bind a GPU to vfio-pci, only for an acquisition with `--passthrough` |
| `CONFIG_AMD_IOMMU` or `CONFIG_INTEL_IOMMU` | put the functions of a GPU into an IOMMU group, only for an acquisition with `--passthrough` |

`CONFIG_BPF_SYSCALL` and `CONFIG_CGROUP_BPF` are off unless a configuration names them. Without them no
lock exists at all, while a kernel without VFIO still locks a GPU for the programs of the host.

The IOMMU has to be on in the firmware. An Intel system also needs `intel_iommu=on` on the command line
of the kernel unless its configuration turns the IOMMU on. `iommu=pt` only makes the devices of the
host faster, and baton does not depend on it.

baton loads no module. The modules `vfio`, `vfio_pci` and `vfio_iommu_type1` are loaded before the
first acquisition with `--passthrough`. `vfio_pci` claims no device by itself, neither through its
option `ids` nor through a `driver_override` of the system, since baton binds the GPU to it and back.

baton does not use kvmfr, huge pages or KVM. They are the matter of the program that runs a guest.

## The file systems

| Mount | What baton does there |
|---|---|
| cgroup2 on `/sys/fs/cgroup` | creates the cgroups below `/sys/fs/cgroup/baton` and attaches the device program to the root |
| bpf on `/sys/fs/bpf` | pins the device program and its maps below `/sys/fs/bpf/baton` |
| a tmpfs on `/run` | stores one record per lock below `/run/baton` |
| sysfs on `/sys` | reads the GPU, binds and unbinds its driver, so it is mounted writable |
| proc on `/proc` | finds the users of a GPU and the minor of an NVIDIA GPU |
| devtmpfs on `/dev` | the driver and VFIO create the device files there |

The cgroups are those of the unified hierarchy alone. The records on `/run` end with the start of the
system, as the program and its maps do. A record that survives a restart would describe a lock the
kernel no longer enforces.

The device files of a lock come from sysfs and from the driver. baton creates no device file and
changes no mode and no owner of one. The file of an IOMMU group below `/dev/vfio` belongs to root
alone, so the system gives it to the group of the accounts that run a guest, with the rule of udev
below. That rule opens nothing by itself, since the lock still denies the file to every process outside
its owner.

```
SUBSYSTEM=="vfio", KERNEL=="[0-9]*", GROUP="kvm", MODE="0660"
```

## The programs

| Program | Who runs it | What for |
|---|---|---|
| `baton_host` | root | administers the locks |
| `baton` | every member of the group of baton | runs a program inside a lock |
| `sudo` | `baton` | runs `baton_host` as root |
| `con2fbmap` | `baton_host` | reads which framebuffer a console draws on, for a GPU with a framebuffer |
| `nvidia-smi` | `baton_host` | reads and sets the persistence of an NVIDIA GPU and drains it around a passthrough |

`baton` and `baton_host` load no library that belongs to a GPU, so both link statically against musl as
well as dynamically against glibc.

`baton_host` starts from a rule of udev and through sudo, and neither hands it a `PATH` that finds the
other programs. The system therefore states the paths itself, either through a fixed `PATH` around
`baton_host` or through `BATON_CONSOLE_PROGRAM` and `BATON_PERSISTENCE_PROGRAM`. The program sudo
allows and the program `BATON_HOST_PROGRAM` names are the same path.

## The accounts and the grants

- One group exists whose members use the locks.
- Its members run `baton_host acquire`, `baton_host release` and `baton_host status` as root without a
  password. They run no other request of `baton_host` as root, since `enclose`, `admit`, `dismiss` and
  `remove` change who may use a GPU.
- The grant asks for nothing, since `baton` runs `sudo -n` and a question would end the acquisition.

## The start and its order

1. The mounts exist before udev starts.
2. The rules of udev exist before udev handles the first event of the GPU. An event that came earlier,
   such as one from the initial file system in memory, is triggered again with the action `add`.
3. The first rule runs the enclosure of the lock when a driver other than vfio-pci binds the GPU.
4. The second rule runs `baton_host refresh` when a node with a device file appears below the slot of the GPU.
5. Every service that could open a GPU starts after udev has handled its events, among them the
   desktop, the sound server and a service that is the default owner of a lock.

The rules have this form, with `enclosure` as the program of the next section.

```
ACTION=="add|bind", SUBSYSTEM=="pci", KERNEL=="0000:03:00.0", DRIVER=="?*", DRIVER!="vfio-pci", RUN+="/usr/bin/enclosure"
ACTION=="add", KERNELS=="0000:03:00.*", ENV{DEVNAME}=="?*", RUN+="/usr/bin/baton_host refresh"
```

baton has no daemon, so no service of its own starts. A program that is the yielding default owner of
a lock is a service of the system. It runs under `baton run` and is started again whenever it ends.

## The enclosure and the admission

The enclosure is a short program of the system, since only the system knows its locks. It asks
`baton_host status` whether the lock exists. If it does, it runs `baton_host refresh`. Otherwise it runs
`baton_host enclose` with the address of the GPU and then `baton_host admit` for every eligible
application, with `--default-owner` and `--yielding` where they apply. An admission that fails is
printed, and the next application is admitted regardless.

A system may also run `enclose` and every `admit` without the question. Both succeed again for what the
lock already contains, and `enclose` then finds the device files of the GPU again, as `refresh` does
for every lock. Requests that run at the same time wait for each other, so a step of the start and a
rule of udev may run together. Only a GPU that belongs to another lock is an error.

A change of the configuration while the system runs admits the new applications of a lock that already
exists with the same `baton_host admit`.

## What the rest of the system has to know

- **The driver of NVIDIA beside a second NVIDIA GPU.** Its libraries read a list of every GPU, and the
  library of NVENC fails when it may not open one of them. The open kernel module leaves a denied GPU
  out of that list only with a patch, so NVENC on the free GPU needs that patch.
- **`nvidia-persistenced`.** It is denied a locked GPU like every other process.
- **The seat.** After a passthrough udev announces the card of the GPU again. A login manager then
  offers it to the desktop unless a rule takes the tags `seat`, `master-of-seat` and `uaccess` from it.
- **The desktop.** A compositor that is told which cards it uses never waits for a locked one.

## Who provides it on NixOS

| Need | Who provides it |
|---|---|
| the group, the rule of sudo, the rules of udev, the enclosure and the admission at a rebuild | the module of baton |
| the paths of `con2fbmap` and `nvidia-smi` for `baton_host`, and the path of `baton_host` for `baton` | the module of baton, which wraps both programs |
| `CONFIG_BPF_SYSCALL`, `CONFIG_CGROUP_BPF` and VFIO as modules | the kernel of nixpkgs |
| the mounts of cgroup2 and bpf | the init of NixOS |
| `nvidia-smi` | the module `hardware.nvidia` |
| the modules of VFIO at the start, the parameters of the IOMMU, the rule for the files below `/dev/vfio` | the configuration of the host |
| the service of a default owner, the members of the group, the rule of the seat, the patch of the driver | the configuration of the host |
