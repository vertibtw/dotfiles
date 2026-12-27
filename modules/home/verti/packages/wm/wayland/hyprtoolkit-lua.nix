{
  lib,
  gcc16Stdenv,
  fetchFromGitHub,
  cmake,
  pkg-config,
  hyprtoolkit,
  libdrm,
  lua5_5,
}:
gcc16Stdenv.mkDerivation (finalAttrs: {
  pname = "hyprtoolkit-lua";
  version = "0.1.0-unstable-2026-12-14";

  src = fetchFromGitHub {
    owner = "hyprwm";
    repo = "hyprtoolkit-lua";
    rev = "71f36adbbc6a7bde43b662d0db268f06ed5b14bf";
    hash = "sha256-znRhiMHLoSMROb5QzTlM31zLMyFhsIFkVUg/SRZ+H1E=";
  };

  nativeBuildInputs = [
    cmake
    pkg-config
    lua5_5
  ];

  propagatedBuildInputs = [
    hyprtoolkit
    lua5_5
  ];

  buildInputs = hyprtoolkit.buildInputs ++ [ libdrm ];

  strictDeps = true;

  cmakeBuildType = "RelWithDebInfo";

  meta = {
    homepage = "https://github.com/hyprwm/hyprtoolkit-lua";
    description = "Lua 5.5 bindings for Hyprtoolkit";
    license = lib.licenses.bsd3;
    platforms = lib.platforms.linux;
  };
})
