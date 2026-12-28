{
  pkgs,
  lib,
  profile,
  ...
}:
{
  imports = [
    # keep-sorted start
    ./tui
    # keep-sorted end
  ]
  ++ lib.optionals (profile == "desktop") [
    # keep-sorted start
    ./cursors
    ./gui
    ./icons
    ./wm
    # keep-sorted end
  ];
  fonts.fontconfig.enable = true;
  home.packages =
    with pkgs;
    [
      # keep-sorted start
      bear
      cargo
      clang-tools
      cmake
      curl
      curl.dev
      delta
      fd
      ffmpeg
      fzf
      gcc
      glow
      gnumake
      hare
      imagemagick
      jq
      just
      keep-sorted
      nil
      nixfmt
      openssl
      pkg-config
      pkgs.nerd-fonts.ubuntu
      psmisc
      pyright
      python3
      ripgrep
      rust-analyzer
      rustc
      scanmem
      sops
      tree
      tty-clock
      typescript-language-server
      unzip
      vim
      wget
      yq
      yt-dlp
      # keep-sorted end
    ]
    ++ lib.optionals (profile == "desktop") [
      #keep-sorted start
      alsa-lib
      amberol
      audacity
      blueman
      #brave
      brightnessctl
      cliphist
      dconf
      dmenu
      feh
      grim
      gtk4-layer-shell
      gtkmm4
      htop
      hyprpicker
      hyprshade
      kdePackages.dolphin
      kdePackages.qt6ct
      libnotify
      libreoffice
      libsForQt5.qt5ct
      libvirt
      libxkbcommon
      lmms
      lxqt.pcmanfm-qt
      mission-center
      nautilus
      networkmanagerapplet
      nwg-displays
      nwg-look
      obs-studio
      onlyoffice-desktopeditors
      osu-lazer-bin
      picom
      pkgs.kopuz
      pkgs.python3Packages.matplotlib
      playerctl
      qemu
      qt6.qtdeclarative
      qt6.qttools
      simple-scan
      slurp
      spotify # deps broken
      spotify-qt
      swaylock
      system-config-printer
      texstudio
      thunar
      usbutils
      virt-manager
      wayland
      wayland-scanner
      wev
      wf-recorder
      wl-clipboard
      wl-gammactl
      xev
      xrandr
      xsetroot
      ghidra
      vulkan-tools
      # keep-sorted end
    ];
}
