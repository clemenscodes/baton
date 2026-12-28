{
  name = "process_infrastructure_spawner_standard_library";
  check =
    { gates }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${gates}/bin/gates test";
      };
    };
}
