{ pkgs, theme, ... }:
{
  services.dunst = {
    enable = true;
    settings = {
      global = {
        follow = "keyboard";
        origin = "top-right";
        offset = "(14,14)";
        width = "(280,420)";
        height = "(0,180)";
        alignment = "center";
        font = "JetBrainsMono Nerd Font 10";
        line_height = 3;
        format = "<b>%s</b>\n%b";

        padding = 10;
        horizontal_padding = 14;
        text_icon_padding = 10;
        gap_size = 8;
        corner_radius = 10;
        icon_corner_radius = 6;
        icon_theme = "Tela-purple-dark";
        enable_recursive_icon_lookup = true;

        frame_width = 1;
        frame_color = theme.colors.surface0;
        separator_color = theme.colors.surface0;
      };

      urgency_normal = {
        background = theme.colors.background;
        foreground = theme.colors.text1;
        frame_color = theme.colors.blue;
        highlight = theme.colors.blue;
        timeout = 10;
      };

      urgency_critical = {
        background = theme.colors.background;
        foreground = theme.colors.text1;
        frame_color = theme.colors.red;
        highlight = theme.colors.red;
        timeout = 10;
      };

      urgency_low = {
        background = theme.colors.background;
        foreground = theme.colors.text2;
        frame_color = theme.colors.background2;
        highlight = theme.colors.purple;
        timeout = 5;
      };
    };
  };
}
