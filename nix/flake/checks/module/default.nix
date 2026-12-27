{
  lib,
  nixos,
  self,
  stdenvNoCC,
}:
let
  system = nixos {
    imports = [ self.nixosModules.default ];
    baton = {
      enable = true;
      locks.rtx3080 = {
        device = "0000:03:00.0";
        applications = [ "guest" ];
        defaultOwner = "desktop";
        yieldingDefaultOwner = true;
      };
    };
    boot.loader.grub.enable = false;
    fileSystems."/" = {
      device = "none";
      fsType = "tmpfs";
    };
    system.stateVersion = "26.05";
  };
  inherit (system) config;
  sudoRules = lib.concatMapStringsSep "\n" (
    rule: lib.concatMapStringsSep "\n" (command: command.command) rule.commands
  ) (lib.filter (rule: rule ? groups && rule.groups == [ "baton" ]) config.security.sudo.extraRules);
in
stdenvNoCC.mkDerivation {
  name = "module";
  dontUnpack = true;
  dontInstall = true;
  udevRules = config.services.udev.extraRules;
  inherit sudoRules;
  activationText = config.system.activationScripts.baton.text;
  batonProgram = config.baton.program;
  hostProgram = config.baton.hostProgram;
  passAsFile = [
    "udevRules"
    "sudoRules"
    "activationText"
  ];
  buildPhase = ''
    runHook preBuild
    require_line() {
      if ! grep --quiet -- "$1" "$2"; then
        echo "[MODULE] $3"
        exit 1
      fi
    }
    require_line 'KERNEL=="0000:03:00.0"' "$udevRulesPath" "the rule of the udev of the lock rtx3080 is missing."
    require_line 'KERNELS=="0000:03:00.\*"' "$udevRulesPath" "the rule of the udev that refreshes the slot 0000:03:00 is missing."
    enclosure="$(sed --quiet 's/.*RUN+="\([^"]*baton-enclosure-rtx3080\)".*/\1/p' "$udevRulesPath")"
    require_line "enclose --lock rtx3080 --device 0000:03:00.0" "$enclosure" "the enclosure does not enclose the GPU."
    require_line "--application guest;" "$enclosure" "the enclosure does not admit guest."
    require_line "--application desktop --default-owner --yielding;" "$enclosure" "the enclosure does not admit desktop as the default owner."
    if test "$(grep --count "" "$sudoRulesPath")" != 3; then
      echo "[MODULE] the sudo rules allow more than acquire, release and status."
      exit 1
    fi
    require_line 'baton_host status$' "$sudoRulesPath" "the sudo rules do not allow the status."
    require_line "$hostProgram acquire" "$sudoRulesPath" "baton.hostProgram is not the program sudo allows."
    require_line 'baton-admission-rtx3080' "$activationTextPath" "the activation does not admit the applications."
    require_line 'BATON_HOST_PROGRAM' "$batonProgram" "baton is not wrapped with the path of baton_host."
    host="$(sed --quiet 's/.*RUN+="\([^" ]*baton_host\) refresh".*/\1/p' "$udevRulesPath")"
    require_line 'fbset' "$host" "baton_host is not wrapped with the path of con2fbmap."
    echo "[MODULE] the module encloses every lock at the bind of its driver, refreshes its slot and allows only acquire, release and status."
    touch "$out"
    runHook postBuild
  '';
}
