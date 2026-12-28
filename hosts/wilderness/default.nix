{ inputs, ... }:

{
  imports = [
    inputs.nixos-wsl.nixosModules.default
  ];

  wsl.enable = true;
  wsl.defaultUser = "verti";

  networking.hostName = "wilderness";
  system.stateVersion = "25.11";
}
