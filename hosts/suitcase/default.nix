{ ... }:
{
  imports = [
    ./hardware-configuration.nix
  ];

  networking.hostName = "suitcase";
  system.stateVersion = "25.11";

  hardware.graphics.enable = true;

  xdg.portal.config.common.default = [
    "hyprland"
    "gtk"
  ];
}
