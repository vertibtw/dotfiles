{ ... }:
let
  esc = builtins.fromJSON ''"\u001b"''; # I have absolutely no idea why this works but it does
  reset   = "${esc}[0m";
  magenta = "${esc}[35m";
  yellow = "${esc}[1;33m";
  cyan   = "${esc}[1;36m";
  dim    = "${esc}[2m";
in {
  security.sudo.extraConfig = ''
    Defaults passprompt="${dim}[sudo]${reset} ${cyan} h-hi can I h-have y-y-y-y-your ${yellow}p-passphrase${cyan}, pleas~ >_<${reset} : "
    Defaults passprompt_override
  '';
}
