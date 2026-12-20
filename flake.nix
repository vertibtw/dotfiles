{
  description = "have a nice day <3";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nur.url = "github:nix-community/NUR";
    vbar.url = "github:vertibtw/vbar";
    # Pinned: Phoenix >= 2.0.101905 no longer contains the
    # "desktop_access_gate_blocked" anchor that Equicord's NoAccountGate patch
    # searches for, so the access-gate patch fails and Discord stays blank.
    # This revision pairs Equicord e8c9014d with Phoenix 2.0.101828.
    nixcord.url = "github:4evy/nixcord/da8c73cb59a36564e815a04cbfb106f8611a71fd";

    qs-git = {
      url = "git+https://git.outfoxxed.me/outfoxxed/quickshell";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    qml-niri = {
      url = "github:imiric/qml-niri/main";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    home-manager = {
      url = "github:nix-community/home-manager";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    sops-nix = {
      url = "github:Mic92/sops-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    nixos-wsl = {
      url = "github:nix-community/NixOS-WSL";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    dwm = {
      url = "git+https://git.suckless.org/dwm?rev=f63cde9354504ee9cfecc07517c03736d0f90c26";
      flake = false;
    };

    sni-watcher = {
      url = "github:NBonaparte/gdbus-sni-watcher";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      home-manager,
      ...
    }@inputs:
    let
      mkHost = import ./lib/mkHost.nix { inherit inputs home-manager nixpkgs; };
    in
    {
      nixosConfigurations = {
        reimu = mkHost {
          hostname = "reimu";
          extraArgs = {
            profile = "desktop";
          };
        };
        marisa = mkHost {
          hostname = "marisa";
          extraArgs = {
            profile = "wsl";
          };
        };
      };
    };
}
