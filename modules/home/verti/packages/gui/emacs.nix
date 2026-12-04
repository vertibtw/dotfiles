{ pkgs, theme, ... }:
{
  programs.emacs = {
    enable = true;
    package = pkgs.emacs-pgtk;

    # this is really cool, basically nix manages my packages instead of (m)elpa
    extraPackages = epkgs: [
      epkgs.evil
      epkgs.evil-collection
      epkgs.undo-fu
      epkgs.treesit-auto
      epkgs.treesit-grammars.with-all-grammars
      epkgs.nix-ts-mode
      epkgs.which-key
      epkgs.general
      epkgs.lsp-mode
      epkgs.lsp-ui
      epkgs.company
      epkgs.vertico
      epkgs.consult
      epkgs.orderless
      epkgs.marginalia
      epkgs.neotree
      epkgs.ultra-scroll
      epkgs.dashboard
    ];

    extraConfig = ''
        ${theme.emacs}
        ${builtins.readFile ./emacs/init.el}
        (setq dashboard-banner-logo-title "${theme.editor-ascii}")
    '';
  };
}
