# modified from https://github.com/p3rception/dotfiles-p/blob/main/starship.toml
{ ... }:
{
  programs.starship = {
    enable = true;
    settings = {
      add_newline = true;
      command_timeout = 2000;
      format = "$username$hostname$directory$git_branch$git_status\n$character";

      character = {
        format = "$symbol ";
        success_symbol = "[❯](#cba6f7)";
        error_symbol = "[❯](#c48a94)";
      };

      username = {
        style_user = "#cdd6f4";
        style_root = "#c48a94";
        format = "[◇ ](#777984)[$user]($style)";
        disabled = false;
        show_always = true;
      };

      hostname = {
        ssh_only = false;
        format = "[@$hostname](#a6adc8)";
        style = "#a6adc8";
        disabled = false;
      };

      directory = {
        truncation_length = 0;
        truncation_symbol = "…/";
        home_symbol = "~";
        read_only = " 󰌾";
        read_only_style = "#c48a94";
        format = "  [$path]($style)[$read_only]($read_only_style)";
        style = "#9eb4c7";
      };

      git_branch = {
        symbol = "⎇ ";
        style = "#8fb3c4";
        format = "  [$symbol$branch]($style)";
      };

      git_status = {
        style = "#c48a94";
        format = "([$all_status$ahead_behind]($style))";
      };
    };
  };
}
