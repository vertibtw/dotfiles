{ inputs, pkgs, ... }:
let
  # plugins.sunbird.tools is unreachable from here, so pull the same wasm
  # bundles from the upstream GitHub release instead.
  sunbirdPlugin =
    name: hash:
    pkgs.fetchurl {
      url = "https://github.com/sunbird-tools/plugins/releases/download/v0.5.1/${name}.wasm";
      inherit hash;
    };
in
{
  imports = [ inputs.nixcord.homeModules.nixcord ];

  programs.nixcord = {
    enable = true;
    useGlobalPkgs = false; # otherwise node breaks sometimes

    discord.electron.enable = false;

    discord.phoenix = {
      enable = true;
      clientMod = "sunbird";

      sunbird.userPlugins = {
        fakenitro = sunbirdPlugin "fakenitro" "sha256-MX//h1juyHsDyqW4dIkhWMn78f1U+Lh9rWRwJHk5B+w=";
        message-logger = sunbirdPlugin "message-logger" "sha256-RT3jGYr9MkSOuNmuZP1Lx3YcmaxVnIlCwl6ahcOR55A=";
        platform-indicators = sunbirdPlugin "platform-indicators" "sha256-Pkg85v3aar/cG0++zTIegBd4ezHaV2jUhnMuR6FtTfA=";
      };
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
