{
  nix.settings = {
    experimental-features = [
      "nix-command"
      "flakes"
    ];
    # parallel builds
    max-jobs = "auto";
    cores = 0;

    auto-optimise-store = true;
    show-trace = true;

    substituters = [ "https://cache.nixos.org/" ];

    trusted-public-keys = [
      "cache.nixos.org-1:6NCHdD59X431o0gWypbMrAURkbJ16ZPMQFGspcDShjY="
    ];

    trusted-users = [
      "root"
      "@wheel"
    ];
  };

  nix.gc = {
    automatic = true;
    dates = "weekly";
    options = "--delete-older-than 5d";
  };

  nixpkgs.overlays = [
    (final: prev: {
      # fuck turns out nixpkgs unstable is actually unstable, kill me.
      # clanker came up with this, idk what it does tbh but it works now so idc
      mission-center = prev.mission-center.overrideAttrs (old: {
        postPatch =
          old.postPatch
          + ''
            mkdir -p $SRC_DIR/build/subprojects/magpie/src/debug/build/magpie-platform-linux/native
            ln -s $SRC_DIR/build/subprojects/magpie/src/debug/build/native/nvtop-src \
              $SRC_DIR/build/subprojects/magpie/src/debug/build/magpie-platform-linux/native/nvtop-src
          '';
      });
    })
  ];

  nixpkgs.config = {
    allowUnfree = true;
  };

  programs.nix-ld.enable = true;
}
