{ inputs, ... }:
let
  themes = [
    "https://raw.githubusercontent.com/IloThePyro/NoRoundedCorners/refs/heads/main/No%20Rounded%20Corners.css"
    "https://raw.githubusercontent.com/catppuccin/discord/refs/heads/main/themes/mocha.theme.css"
  ];
in
{
  imports = [ inputs.nixcord.homeModules.nixcord ];

  programs.nixcord = {
    enable = true;
    useGlobalPkgs = false; # otherwise node breaks sometimes

    discord.enable = false;

    discord.phoenix = {
      enable = true;
      sunbird = {
        enable = true;
        config.plugins = {
            #keep-sorted start
            blur-nsfw.enable = true;
            call-timer.enable = true;
            collapse-channels.enable = true;
            desktop-themes.enable = true;
            emoji-spam.enable = true;
            fakenitro.enable = true;
            fix-embeds.enable = true;
            global-badges.enable = true;
            message-logger.enable = true;
            native-titlebar.enable = true;
            no-accidental-calls.enable = true;
            no-ads.enable = true;
            no-profile-themes.enable = true;
            platform-indicators.enable = true;
            reverse-image-search.enable = true;
            send-timestamps.enable = true;
            silent-typing.enable = true;
            translate.enable = true;
            #keep-sorted end
        };
      };
    };


    goofcord = {
      enable = true;
      clientMod = "equicord";

      autoscroll.enable = true;
      settings = {
        minimizeToTray = true;
        hardwareAcceleration = true;
      };
    };

    config = {
      themeLinks = themes;
      enabledThemeLinks = themes;
      plugins = {
        silentTyping = {
          enable = true;
          chatIcon = true;
        };
        platformIndicators = {
          enable = true;
          badges = true;
          colorMobileIndicator = true;
        };
        messageLogger = {
          enable = true;
          ignoreBots = true;
          collapseDeleted = true;
        };
        shikiCodeblocks = {
          enable = true;
          useDevIcon = "COLOR";
        };
        collapsibleUi.enable = true;
        reverseImageSearch.enable = true;
        declutter.enable = true;
        betterGifAltText.enable = true;
        betterGifPicker.enable = true;
        blurNsfw.enable = true;
        consoleJanitor.enable = true;
        fakeNitro.enable = true;
        gifPaste.enable = true;
        imageZoom.enable = true;
        plainFolderIcon.enable = true;
        imageFilename.enable = true;
        messageLatency.enable = true;
      };
    };
  };
}
