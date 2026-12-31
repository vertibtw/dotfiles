{
  lib,
  profile,
  ...
}:
lib.mkIf (profile == "desktop") {
  services.displayManager.ly = {
    enable = true;
    settings = {
      animation = "dur_file";
      dur_file_path = "/etc/ly/blackhole-smooth-240x67.dur";
      full_color = true;
    };
  };

  environment.etc."ly/blackhole-smooth-240x67.dur".source =
    ./ly/blackhole-smooth-240x67.dur;

  environment.etc."X11/sessions/dwm.desktop".text = ''
    [Desktop Entry]
    Name=DWM
    Exec=/home/verti/.local/bin/dwm.sh
    Type=Application
  '';

}
