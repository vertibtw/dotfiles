{ ... }:
{
  programs.starship = {
    enable = true;
    settings = {
      add_newline = false;
      format = "$username$hostname$directory$git_branch$git_status\n$character";

      character = {
        format = "$symbol ";
        success_symbol = "[❯](#c48a94)";
        error_symbol = "[❯](#c48a94)";
      };

      username = {
        style_user = "#c48a94";
        style_root = "#c48a94";
        format = "[◇ ](#777984)[$user]($style)";
        disabled = false;
        show_always = true;
      };

      hostname = {
        ssh_only = false;
        format = "[@$hostname](#a6adc8)";
        style = "#a6adc8";
        trim_at = "";
        disabled = false;
      };

      directory = {
        truncation_length = 0;
        fish_style_pwd_dir_length = 1;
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
