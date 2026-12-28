{ inputs, lib, ... }:
{
  home.packages = [ inputs.vbar.packages.x86_64-linux.default ];
  home.file.".vbar.ini".text =
    lib.generators.toINIWithGlobalSection
      {
        mkKeyValue = lib.generators.mkKeyValueDefault { } " = ";
      }
      {
        globalSection = {
          theme = "catppuccin mocha";
          fonts = "Scientifica, JetBrainsMono NF";
          "font-size" = 15;
        };

        sections = {
          bar = {
            position = "top";
            thickness = 10;
            margin-top = 5;
            margin-left = 10;
            margin-right = 10;
            "modules-left" = "$launcher,$separator,title,$separator,layout";
            "modules-center" = "workspaces";
            "modules-right" =
              "media,$separator,$cpicker,$recorder,volume,$separator,battery,clock,$separator,systray";
            rounding = 5;
          };

          workspaces = {
            "ws-indicator-type" = "id";
          };

          title = {
            icon = false;
          };

          "custom.cpicker" = {
            label = "󰈊";
            exec = "hyprpicker | wl-copy";
          };

          "custom.launcher" = {
            label = "";
            exec = "if pgrep -x rofi > /dev/null; then pkill -x rofi; else rofi -show drun ; fi";
          };

          "custom.recorder" = {
            label = "󰑋";
            exec = "kitty wf-recorder --audio-backend=pipewire --audio /home/verti/r.mp4";
          };

          "custom.separator" = {
            label = "|";
            type = "subtext";
            rotate = true;
          };
        };
      };
}
