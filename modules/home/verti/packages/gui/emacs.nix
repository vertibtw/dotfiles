{ pkgs, theme, ... }:
{
  programs.emacs = {
    enable = true;
    package = pkgs.emacs-pgtk;

    extraPackages = epkgs: [
      # keep-sorted start
      epkgs.company
      epkgs.consult
      epkgs.consult-lsp
      epkgs.dashboard
      epkgs.diff-hl
      epkgs.eat
      epkgs.evil
      epkgs.evil-collection
      epkgs.evil-commentary
      epkgs.evil-surround
      epkgs.general
      epkgs.lsp-mode
      epkgs.lsp-ui
      epkgs.magit
      epkgs.marginalia
      epkgs.nerd-icons
      epkgs.neotree
      epkgs.nix-ts-mode
      epkgs.orderless
      epkgs.rainbow-delimiters
      epkgs.treesit-auto
      epkgs.treesit-grammars.with-all-grammars
      epkgs.ultra-scroll
      epkgs.undo-fu
      epkgs.undo-fu-session
      epkgs.vertico
      epkgs.which-key
      # keep-sorted end
    ];

    extraConfig = ''
      ;;; -*- lexical-binding: t; -*-
      ${theme.emacs}
      ${builtins.readFile ./emacs/init.el}
      (setq dashboard-banner-logo-title "${theme.editor-ascii}")
    '';
  };
}
