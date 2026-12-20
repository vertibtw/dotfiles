{ pkgs, ... }:
let
  icons = pkgs.stdenvNoCC.mkDerivation {
    name = "elysia-icons";
    src = ./ElysiaOS;
    dontUnpack = true;

    installPhase = ''
      mkdir -p $out/share/icons
      cp -a $src $out/share/icons/ElysiaOS
    '';
  };
in
{
  gtk.iconTheme = {
    name = "ElysiaOS";
    package = icons;
  };
}
