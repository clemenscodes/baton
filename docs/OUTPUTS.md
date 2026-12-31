# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`, and one whose name contains `<core>` is a row for every core.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `clippy-<crate>` | check | the lints of clippy over the crate and its tests |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `gates` | check | every gate that judges the tree |
| `compilation-web_assembly-<core>` | check | the core, compiled for a target without the standard library |
| `module` | check | the module of NixOS, evaluated on a host with one lock |
| `virtual_machine-boot_enclosure` | check | the enclosure of a GPU at the boot of a guest and at its restart |
| `virtual_machine-demand_order` | check | the order of two waiting demands, a deadline and an exit code in a guest |
| `virtual_machine-enclosure_repetition` | check | starts, refreshes and events of udev at the same time in a guest |
| `virtual_machine-guard_end` | check | a guard killed while its program runs in a guest |
| `virtual_machine-passthrough` | check | the binding of the GPU of a guest to vfio-pci and back |
| `virtual_machine-single_gpu` | check | a lock around the only GPU of a guest |
| `virtual_machine-waiter_end` | check | a guard killed while it waits in a guest |
| `baton` | package | the program without a privilege, which runs a program inside a lock |
| `baton_host` | package | the helper that runs as root and enforces the locks |
| `default` | module | the module of NixOS, `nixosModules.default` |
| `default` | shell | the dev shell `baton` |
| `formatter` | formatter | the formatter of `nix fmt` |

Another crate that builds without the standard library adds a row of its own,
`compilation-web_assembly-<name of the crate>`.
