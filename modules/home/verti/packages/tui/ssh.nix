{ config, ... }:
{
  sops.secrets."suitcase/ssh-pv" = { };
  sops.secrets."suitcase/ssh-pub" = {
    path = "${config.home.homeDirectory}/.ssh/id_ed25519.pub";
  };

  programs.ssh = {
    enable = true;
    enableDefaultConfig = false;
    matchBlocks."github.com" = {
      hostname = "github.com";
      user = "git";
      identityFile = config.sops.secrets."suitcase/ssh-pv".path; # TODO: make it work for wilderness
      identitiesOnly = true;
    };
    matchBlocks."*" = {
      addKeysToAgent = "yes";
      serverAliveInterval = 60;
    };
  };
}
