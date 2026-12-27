{
  pkgs,
  theme,
  ...
}:
let
  rgb = c: builtins.substring 1 6 c;
  hyprtoolkit-lua = pkgs.callPackage ./hyprtoolkit-lua.nix { };
in
{
  home.packages = [
    pkgs.hyprland
    hyprtoolkit-lua
  ];

  xdg.configFile."hypr/hyprland.lua".source = ./hyprland/hyprland.lua;
  xdg.configFile."hypr/gui/alt_tab_gui.lua".source = ./hyprland/gui/alt_tab_gui.lua;
  xdg.configFile."hypr/gui/alt_tab.lua".source = ./hyprland/gui/alt_tab.lua;
  xdg.configFile."hypr/shaders".source = ./shaders;
  xdg.configFile."hypr/colorscheme.lua".text = ''
    -- COLORSCHEME
    return {
      color1 = "rgb(${rgb theme.colors.blue})",
      color2 = "rgb(${rgb theme.colors.purple})",
      inactive = "rgb(${rgb theme.colors.background})"
    }
  '';
  xdg.configFile."hypr/gui/desktop_icons.qml".source = ./hyprland/gui/desktop_icons.qml;
}
