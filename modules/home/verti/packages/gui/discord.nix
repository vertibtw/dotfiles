{ inputs, ... }:
{
  imports = [ inputs.nixcord.homeModules.nixcord ];

  programs.nixcord = {
    enable = true;
    useGlobalPkgs = false; # otherwise node breaks sometimes

    discord.electron.enable = false;

    discord.phoenix = {
      enable = true;
      clientMod = "sunbird";
    };

    config.plugins.sunbird = {
      #keep-sorted start block=yes
      blur-nsfw.enable = true;
      collapse-channels.enable = true;
      desktop-themes = {
        enable = true;
        theme = "Catppuccin Mocha";
      };
      fakenitro.enable = true;
      gif-paste.enable = true;
      message-latency.enable = true;
      message-logger = {
        enable = true;
        ignoreBots = true;
        keepDeleted = true;
      };
      no-ads.enable = true;
      no-profile-themes.enable = true;
      platform-indicators.enable = true;
      reverse-image-search.enable = true;
      silent-typing = {
        enable = true;
        show_button = true;
      };
      #keep-sorted end
    };
  };
}
