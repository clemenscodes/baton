# The ubiquitous language

| Word | What it means |
|---|---|
| Address Text | The PCI address of a function as a text. |
| Bind Absence | The text 0 that unbinds a console. |
| Bind File | The name bind of the file that binds a console or a device. |
| Bind Path | The file bind of a console, a driver or vfio-pci. |
| Bind Presence | The text 1 of a bound console and of a boot device. |
| Bind Text | The text of the file bind of a virtual console. |
| Binding Deadline | The time a write to sysfs and a change of a driver have at most. |
| Block Identity Directory | The directory sys/dev/block, which contains a link for the number of every block device. |
| Boot Name | The name boot_vga of the file that tells whether a GPU is the one the firmware drew on. |
| Boot Path | The file boot_vga of a function. |
| Boot Presence | Whether a function of a GPU is the one the firmware drew on. |
| Boot Text | The text of the file boot_vga of a function. |
| Bridge Class | The class 0x0604 of a PCI bridge, which is never passed through. |
| Character Identity Directory | The directory sys/dev/char, which contains a link for the number of every character device. |
| Check Driver | To tell whether a function is bound to a driver. |
| Check Identity Presence | To tell whether sys/dev contains the number of a device file, so the device exists now. |
| Check Input Presence | Whether a directory of sysfs is a device of the class input, such as a jack of the outputs of a GPU, whose holders never use the GPU. |
| Class Text | The class of a PCI function. |
| Command Text | The command of a program as a text in an error. |
| Compose Console Bind | To compose the file bind of a virtual console. |
| Compose Device File | To turn the identity of a device file into a character device file. |
| Compose Device Files | To turn the text of a file dev into its device file, or into nothing where it has no major and no minor. |
| Compose Device Path | To compose the directory of a PCI function in sysfs. |
| Compose System Path | To compose a path below the root of the system. |
| Configuration | The tree configuration of the adapter. |
| Console Limit | The highest virtual console the console program is asked about, 63. |
| Console Path | The directory of one virtual console. |
| Console Program | The program that tells which framebuffer a virtual console is drawn on, con2fbmap unless an option names another. |
| Dev Name | The name dev of the file of sysfs that contains the major and the minor of a device file. |
| Dev Text | The text of a file dev, the major and the minor joined by a colon. |
| Device Absence | The error of a PCI device that does not exist. |
| Device Directory | The directory sys/bus/pci/devices of the PCI devices. |
| Device Path | The directory of a PCI function in sysfs. |
| Device Tree | The adapter of the port DeviceTree, which reads a GPU in sysfs, unbinds and binds its consoles, and hands it to vfio-pci and back. |
| Device Tree Error | The error of a device, of its IOMMU group, of a file of sysfs or of a program that failed. |
| Device Tree Port | The port DeviceTree as the adapter imports it. |
| Directory Path | The directory whose files dev are gathered. |
| Drain Outcome | The outcome of a drain of an NVIDIA GPU or of its end. |
| Driver Directory | The directory sys/bus/pci/drivers of the PCI drivers. |
| Driver Link | The link driver of a function to its driver. |
| Driver Path | The directory of a driver in sysfs. |
| Driver Text | The name of a driver of a framebuffer of the firmware. |
| Entries | The entries of a directory of sysfs. |
| Entry | An entry of a directory of sysfs. |
| Entry Files | The device files below an entry of a directory. |
| Entry Path | The path of an entry of a directory of sysfs. |
| File Name | The name of an entry of a directory. |
| File Type | The type of an entry of a directory. |
| Firmware Drivers | The drivers of the framebuffers of the firmware, efi-framebuffer, simple-framebuffer and vesa-framebuffer. |
| Framebuffer Console | The text frame buffer in the name of the console of the framebuffers, fbcon. |
| Framebuffer Prefix | The prefix fb of the name of a framebuffer. |
| Framebuffer Text | The number of a framebuffer as a text. |
| Framebuffer Texts | The numbers of the framebuffers of a GPU. |
| Function Address | The PCI address of an entry of the directory of the devices. |
| Function Files | The device files of a function. |
| Function Path | The directory of a function in sysfs. |
| Function Text | The PCI address of a function as sysfs names it. |
| Function Texts | The functions of a slot or of a group. |
| Graphics Name | The name graphics of the directory of the framebuffers of a device. |
| Graphics Path | The directory of the framebuffers of a function. |
| Group Absence | The error of a GPU without an IOMMU group, so the IOMMU is off. |
| Group Bridge | The error of an IOMMU group that contains a bridge. |
| Group Directory | The directory dev/vfio of the files of the groups of vfio. |
| Group File | The device file of the IOMMU group of a function. |
| Group Link | The link iommu_group of a function to its group. |
| Group Member | The error of an IOMMU group that contains a function of another card. |
| Group Name | The number of the IOMMU group of a function. |
| Group Path | The file of the group of vfio of a function. |
| Identity Directory | The directory of the numbers of the kind of a device file. |
| Index Text | The index of a virtual console as a text. |
| Information Line | A line of the file information of the NVIDIA driver. |
| Information Name | The name information of the file of a GPU of the NVIDIA driver. |
| Information Path | The file of the information of a GPU of the NVIDIA driver. |
| Information Text | The text of the information of a GPU of the NVIDIA driver. |
| Input | The error of a read of a path of the system. |
| Input Subsystem | The class input of the kernel, the end of the link subsystem of an input device. |
| Line | A line of the information of a GPU of the NVIDIA driver. |
| Lock Infrastructure Device Tree System File System | The crate lock_infrastructure_device_tree_system_file_system, the adapter of the port DeviceTree of lock_application over sysfs, the information of the NVIDIA driver, con2fbmap and nvidia-smi. |
| Mapping Presence | Whether a virtual console is drawn on a framebuffer of the GPU. |
| Mapping Text | The answer of the console program for one virtual console. |
| Maybe Framebuffer Text | The number of the framebuffer a console is drawn on, where the console program names one. |
| Member Presence | Whether a function of a group belongs to the slot of the GPU. |
| Metadata | The metadata of the file of a group of vfio, whose identity is its major and its minor. |
| Minor Label | The label Device Minor of the minor in the information of a GPU of the NVIDIA driver. |
| Name File | The name name of the file of a virtual console. |
| Nvidia Directory | The directory proc/driver/nvidia/gpus of the information of the NVIDIA driver. |
| Nvidia Driver | The driver nvidia of an NVIDIA GPU. |
| Nvidia Major | The major 195 of the files of the NVIDIA driver. |
| Nvidia Presence | Whether a GPU is bound to the NVIDIA driver. |
| Override File | The name driver_override of the file that names the one driver a device may bind. |
| Override Path | The file driver_override of a function. |
| Path | The path of a file of sysfs. |
| Persistence Answer | The answer Enabled of nvidia-smi for a GPU in the persistence mode. |
| Persistence Outcome | The outcome of the request that turns the persistence mode on again. |
| Persistence Program | The program of the persistence mode and the drain of an NVIDIA GPU, nvidia-smi unless an option names another. |
| Platform Directory | The directory sys/bus/platform/drivers of the drivers of the framebuffers of the firmware. |
| Presence | The device files a test expects the tree of the system to list. |
| Probe File | The file sys/bus/pci/drivers_probe that lets the kernel find a driver for a device again. |
| Probe Path | The file drivers_probe of the PCI bus. |
| Program Completion | The error of a program that ended with a failure. |
| Program Start | The error of a program that could not be started. |
| Read Names | To read the names in a directory, or nothing where it cannot be read. |
| Read Text | To read a file without its surrounding white space, or nothing where it cannot be read. |
| Receiver | The end of the channel through which the outcome of a write arrives within the deadline. |
| Relative Text | A path below the root of the system. |
| Restoration | The error of a passthrough that failed and whose GPU could not be restored, with every error of the restoration. |
| Restoration Errors | The errors of the steps that restore an NVIDIA GPU after a failed drain. |
| Restoration Texts | The errors of a restoration as the texts a person reads. |
| Restore Nvidia | To end the drain of an NVIDIA GPU and turn its persistence mode on again after a failed passthrough. |
| Sender | The end of the channel through which a thread of a write sends its outcome. |
| Spawner | The spawner of process_core_invocation that starts the console program and the persistence program. |
| Spawner Type | The type of the spawner a device tree contains. |
| Start Instant | The moment a wait for the driver of a function began. |
| Status | The exit status of a program as the operating system reports it. |
| Subsystem Name | The name of the link subsystem of a directory of sysfs. |
| Subsystem Path | The target of the link subsystem of a directory of sysfs. |
| System Directory | The root below which sys, proc and dev are read, / unless an option names another. |
| Tree Configuration | The root of the system, the console program, the persistence program, the deadline of a binding and the interval of a check. |
| Try Check Console Map | To ask the console program whether a virtual console is drawn on one of the framebuffers of a GPU. |
| Try Move Function | To hand a function to vfio-pci, unbinding its driver, naming vfio-pci in its override and binding it within the deadline. |
| Try Read Group File | To find the device file of the IOMMU group of a function, which is absent without a driver of VFIO. |
| Try Read Group Functions | To find every function of the IOMMU group of a GPU. A group that is absent or contains a bridge or a function of another card is an error. |
| Try Read Slot Functions | To find every function of the slot of a GPU, refusing a device that does not exist. |
| Try Return Function | To give a function back from vfio-pci to the driver of the host. |
| Try Scan Directory | To find every device file below a directory of sysfs. |
| Try Scan Entry | To find every device file below one entry of a directory of sysfs. |
| Try Spawn Persistence | To run the persistence program with its arguments. |
| Try Spawn Program | To run a program with its arguments and answer its output. |
| Try Write Within Deadline | To write a file of sysfs in a thread of its own and give up at the deadline of the binding, since a write may block in the kernel. |
| Unbind File | The name unbind of the file that unbinds a device from its driver. |
| Unbind Path | The file unbind of a driver. |
| Vfio Driver | The driver vfio-pci of a function that is passed through. |
| Vfio Presence | Whether every function of a group is bound to vfio-pci. |
| Vtconsole Directory | The directory sys/class/vtconsole of the consoles of the kernel. |
| Vtconsole Name | The name of a virtual console, such as vtcon1. |
| Vtconsole Path | The directory of the virtual consoles. |
| Vtconsole Prefix | The prefix vtcon of the name of a virtual console. |
| Write Outcome | The outcome of a write in its own thread. |
| Write Path | The file a thread of a write writes. |
| Write Text | The text a thread of a write writes. |
