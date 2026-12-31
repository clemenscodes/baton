{
  coreutils,
  lib,
  self,
  testers,
  writeShellApplication,
}:
let
  address = "0000:01:00.0";
  renderNode = "/dev/dri/by-path/pci-${address}-render";
  application = writeShellApplication {
    name = "application";
    runtimeInputs = [ coreutils ];
    text = ''
      exec 3< ${renderNode}
      exec sleep infinity
    '';
  };
  access = writeShellApplication {
    name = "access";
    text = ''
      if test "$#" -gt 0; then
        echo "$BASHPID" > "/sys/fs/cgroup/baton/gpu/$1/cgroup.procs"
      fi
      if message="$( (exec 3< ${renderNode}) 2>&1)"; then
        echo permitted
      elif grep --quiet "Operation not permitted" <<< "$message"; then
        echo denied
      else
        echo "$message"
      fi
    '';
  };
  startProgram =
    hostProgram:
    writeShellApplication {
      name = "start";
      text = ''
        ${hostProgram} enclose --lock gpu --device ${address}
        for application in first second third; do
          ${hostProgram} admit --lock gpu --application "$application"
        done
        ${hostProgram} admit --lock gpu --application light --default-owner --yielding
      '';
    };
  host =
    { config, pkgs, ... }:
    {
      imports = [ self.nixosModules.default ];
      baton = {
        enable = true;
        locks.gpu = {
          device = address;
          applications = [
            "first"
            "second"
            "third"
          ];
          defaultOwner = "light";
          yieldingDefaultOwner = true;
        };
      };
      boot.kernelParams = [ "intel_iommu=on" ];
      boot.kernelModules = [ "vfio-pci" ];
      environment.systemPackages = [
        access
        application
        (startProgram config.baton.hostProgram)
        pkgs.fbset
      ];
      environment.variables.HOST_PROGRAM = config.baton.hostProgram;
      systemd.services.light = {
        wantedBy = [ "multi-user.target" ];
        startLimitIntervalSec = 0;
        serviceConfig = {
          ExecStart = "${config.baton.program} run --lock gpu --application light -- ${lib.getExe application}";
          Restart = "always";
        };
      };
      users.users.member = {
        isNormalUser = true;
        extraGroups = [ config.baton.group ];
      };
      virtualisation.vlans = [ ];
      virtualisation.qemu.options = [
        "-machine q35,kernel-irqchip=split"
        "-device intel-iommu,intremap=on"
        "-device pcie-root-port,id=graphics_port,chassis=1"
        "-device virtio-gpu-pci,bus=graphics_port,iommu_platform=on"
      ];
    };
  prelude = builtins.readFile ./prelude.py;
  composeCheck =
    caseName: caseModule:
    lib.nameValuePair "virtual_machine-${caseName}" (
      testers.runNixOSTest {
        name = "virtual_machine-${caseName}";
        nodes.machine = {
          imports = [
            host
            caseModule
          ];
        };
        globalTimeout = 178;
        testScript = prelude + builtins.readFile (./. + "/${caseName}/case.py");
      }
    );
in
lib.mapAttrs' composeCheck {
  boot_enclosure = { };
  demand_order = { };
  enclosure_repetition = { };
  guard_end = { };
  passthrough.boot.kernelParams = [ "fbcon=map:1" ];
  single_gpu = {
    baton.locks.gpu.yieldingDefaultOwner = lib.mkForce false;
    virtualisation.qemu.options = [ "-vga none" ];
  };
  waiter_end = { };
}
