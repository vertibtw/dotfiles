{ pkgs, ... }:
{
  environment.systemPackages = [
    (pkgs.stdenv.mkDerivation {
      name = "nc";
      src = ./src/nc.rs;
      dontUnpack = true;
      nativeBuildInputs = [ pkgs.rustc ];
      buildPhase = "rustc $src -O -o nc";
      installPhase = "install -Dm755 nc $out/bin/nc";
    })
  ];
}
