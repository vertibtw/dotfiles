{ pkgs, ... }:
let
  # nix doesn't like this just being directly in the systemPackages array thing for some reason, I have no idea why tbh.
  scripts = [
    (pkgs.writeShellScriptBin "scripts.yuri" (import ./yuri.nix))
    (pkgs.writeShellScriptBin "scripts.yaoi" (import ./yaoi.nix))
    (pkgs.writeShellScriptBin "scripts.dirgrep" (import ./dirgrep.nix))
    (pkgs.writeShellScriptBin "scripts.wselector" (import ./wallpaper_selector.nix))
    (pkgs.stdenv.mkDerivation {
      name = "hyprland-ipc";
      src = ./hyprland_ipc.rs;
      dontUnpack = true;
      nativeBuildInputs = [ pkgs.rustc ];
      buildPhase = "rustc $src -O -o hyprland-ipc";
      installPhase = "install -Dm755 hyprland-ipc $out/bin/scripts.hyprland_ipc";
    })
  ];
in
{
  environment.systemPackages = scripts;
}
