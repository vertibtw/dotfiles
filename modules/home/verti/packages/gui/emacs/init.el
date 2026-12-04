;;; -*- lexical-binding: t; -*-
(setq use-package-always-ensure nil)

(menu-bar-mode -1)
(tool-bar-mode -1)
(scroll-bar-mode -1)
(fringe-mode 0)
(blink-cursor-mode -1)
(column-number-mode 1)
(global-hl-line-mode 1)
(show-paren-mode 1)
(setq show-paren-style 'mixed)

(add-to-list 'default-frame-alist '(undecorated . t))
(set-face-attribute 'default nil
                    :family "JetBrainsMono Nerd Font"
                    :height 140)

(setq inhibit-startup-screen t
      initial-scratch-message nil
      ring-bell-function #'ignore
      use-short-answers t
      use-dialog-box nil
      sentence-end-double-space nil
      uniquify-buffer-name-style 'forward
      kill-do-not-save-duplicates t)

(setq-default indent-tabs-mode nil
              tab-width 2
              fill-column 80)
(setq-default evil-shift-width 2)


(delete-selection-mode 1)
(electric-pair-mode 1)
(electric-indent-mode 1)
(global-auto-revert-mode 1)
(global-so-long-mode 1)
(savehist-mode 1)
(save-place-mode 1)
(recentf-mode 1)
(winner-mode 1)
(add-hook 'prog-mode-hook #'display-line-numbers-mode)
(setq display-line-numbers-type 'relative)

(setq global-auto-revert-non-file-buffers t
      auto-revert-verbose nil
      recentf-max-saved-items 200
      recentf-max-menu-items 20
      xref-auto-jump-to-first-definition t
      compilation-scroll-output 'first-error)

(setq scroll-step 1
      scroll-margin 4
      scroll-conservatively 10000
      auto-window-vscroll nil
      mouse-wheel-scroll-amount '(1 ((shift) . 1))
      mouse-wheel-progressive-speed nil
      mouse-wheel-follow-mouse t
      scroll-preserve-screen-position t)

(use-package ultra-scroll
  :config
  (ultra-scroll-mode 1))

(use-package evil
  :init
  (setq evil-want-keybinding nil
        evil-want-integration t
        evil-want-C-u-scroll t
        evil-undo-system 'undo-fu
        evil-search-module 'evil-search
        evil-ex-substitute-global t
        evil-split-window-below t
        evil-vsplit-window-right t)
  :config
  (evil-mode 1))

(use-package evil-collection
  :after evil
  :config
  (evil-collection-init))

(use-package undo-fu)

(use-package undo-fu-session
  :config
  (undo-fu-session-global-mode 1))

(use-package evil-surround
  :after evil
  :config
  (global-evil-surround-mode 1))

(use-package evil-commentary
  :after evil
  :config
  (evil-commentary-mode 1))

(setq completion-ignore-case t
      read-buffer-completion-ignore-case t
      read-file-name-completion-ignore-case t
      enable-recursive-minibuffers t)

(use-package vertico
  :config
  (vertico-mode 1)
  (setq vertico-cycle t))

(use-package orderless
  :config
  (setq completion-styles '(orderless basic)
        completion-category-overrides
        '((file (styles basic partial-completion)))))

(use-package marginalia
  :config
  (marginalia-mode 1)
  (define-key minibuffer-local-map (kbd "M-A") #'marginalia-cycle))

(use-package consult
  :bind (("C-x b" . consult-buffer)
         ("C-x C-r" . consult-recent-file)
         ("M-g g" . consult-goto-line)
         ("M-g i" . consult-imenu))
  :config
  (setq consult-narrow-key "<"
        consult-line-numbers-widen t
        consult-async-min-input 2))

(use-package company
  :hook ((prog-mode . company-mode)
         (lsp-mode . company-mode))
  :bind (:map company-active-map
              ("C-n" . company-select-next)
              ("C-p" . company-select-previous)
              ("<tab>" . company-complete-selection))
  :config
  (setq company-idle-delay 0.15
        company-minimum-prefix-length 1
        company-selection-wrap-around t
        company-tooltip-align-annotations t
        company-tooltip-limit 12
        company-show-numbers t))

(use-package treesit-auto
  :config
  (setq treesit-auto-install nil
        treesit-font-lock-level 4)
  (global-treesit-auto-mode 1)
  (treesit-auto-add-to-auto-mode-alist 'all))

(use-package lsp-mode
  :commands lsp lsp-deferred
  :hook ((python-ts-mode . lsp-deferred)
         (c-ts-mode . lsp-deferred)
         (c++-ts-mode . lsp-deferred)
         (js-ts-mode . lsp-deferred)
         (typescript-ts-mode . lsp-deferred)
         (tsx-ts-mode . lsp-deferred)
         (nix-ts-mode . lsp-deferred))
  :config
  (setq read-process-output-max (* 1024 1024)
        lsp-idle-delay 0.2
        lsp-auto-guess-root t
        lsp-headerline-breadcrumb-enable t
        lsp-headerline-breadcrumb-segments '(project file symbols)
        lsp-modeline-code-actions-enable t
        lsp-modeline-diagnostics-enable t
        lsp-completion-provider :none
        lsp-diagnostics-provider :flymake
        lsp-enable-snippet nil
        lsp-enable-on-type-formatting t
        lsp-signature-auto-activate t
        lsp-eldoc-render-all t))

(use-package lsp-ui
  :hook (lsp-mode . lsp-ui-mode)
  :config
  (setq lsp-ui-doc-enable t
        lsp-ui-doc-show-with-cursor nil
        lsp-ui-doc-show-with-mouse t
        lsp-ui-doc-position 'at-point
        lsp-ui-doc-delay 0.3
        lsp-ui-sideline-enable t
        lsp-ui-sideline-show-diagnostics t
        lsp-ui-sideline-show-code-actions t
        lsp-ui-sideline-show-hover nil
        lsp-ui-sideline-show-symbol nil
        lsp-ui-peek-enable t))

(use-package consult-lsp
  :commands (consult-lsp-symbols
             consult-lsp-file-symbols
             consult-lsp-diagnostics))

(use-package diff-hl
  :hook ((prog-mode . diff-hl-mode)
         (text-mode . diff-hl-mode)
         (dired-mode . diff-hl-dired-mode))
  :config
  (require 'diff-hl-margin)
  (require 'diff-hl-flydiff)
  (setq diff-hl-side 'left)
  (diff-hl-margin-mode 1)
  (diff-hl-flydiff-mode 1))

(use-package rainbow-delimiters
  :hook (prog-mode . rainbow-delimiters-mode))

(use-package magit
  :commands (magit-status
             magit-log-current
             magit-blame
             magit-commit
             magit-diff-unstaged)
  :config
  (setq magit-display-buffer-function
        #'magit-display-buffer-same-window-except-diff-v1
        magit-diff-refine-hunk 'all))

(use-package neotree
  :commands neotree-toggle
  :config
  (setq neo-theme 'nerd-icons
        neo-autorefresh t
        neo-smart-open t
        neo-window-width 30
        neo-banner-message nil
        neo-show-hidden-files nil
        neo-vc-integration '(face)
        neo-hide-cursor t)
  (add-hook 'neo-after-create-hook
            (lambda (&rest _)
              (display-line-numbers-mode -1))))

(use-package eat
  :commands eat)

(require 'general)

(evil-set-leader 'normal (kbd "SPC"))
(evil-set-leader 'visual (kbd "SPC"))

(general-create-definer verti/leader
  :states '(normal visual)
  :prefix "SPC")

(defun verti/lookup-doc ()
  "LSP docs."
  (interactive)
  (if (bound-and-true-p lsp-mode)
      (lsp-describe-thing-at-point)
    (call-interactively #'evil-lookup)))

(evil-define-key 'normal 'global (kbd "K") #'verti/lookup-doc)

(verti/leader
  "f"  '(:ignore t :which-key "files")
  "ff" '(find-file :which-key "find file")
  "fr" '(consult-recent-file :which-key "recent files")
  "fb" '(consult-bookmark :which-key "bookmarks")
  "fg" '(consult-ripgrep :which-key "grep project")
  "fG" '(consult-grep :which-key "grep directory")
  "fd" '(consult-find :which-key "find in directory")
  "fs" '(save-buffer :which-key "save buffer")
  "fS" '(write-file :which-key "save as")

  "b"  '(:ignore t :which-key "buffers")
  "bb" '(consult-buffer :which-key "switch buffer")
  "bd" '(kill-current-buffer :which-key "kill buffer")
  "bk" '(kill-current-buffer :which-key "kill buffer")
  "bn" '(next-buffer :which-key "next buffer")
  "bp" '(previous-buffer :which-key "previous buffer")
  "br" '(revert-buffer :which-key "revert buffer")
  "bl" '(consult-line :which-key "search buffer")

  "p"  '(:ignore t :which-key "projects")
  "pp" '(project-switch-project :which-key "switch project")
  "pf" '(project-find-file :which-key "find file")
  "pg" '(project-find-regexp :which-key "find regexp")
  "pb" '(consult-project-buffer :which-key "project buffers")
  "pc" '(project-compile :which-key "compile")
  "p!" '(project-shell-command :which-key "shell command")

  "g"  '(:ignore t :which-key "git")
  "gs" '(magit-status :which-key "status")
  "gl" '(magit-log-current :which-key "log")
  "gb" '(magit-blame :which-key "blame")
  "gc" '(magit-commit :which-key "commit")
  "gd" '(magit-diff-unstaged :which-key "diff")

  "l"  '(:ignore t :which-key "code")
  "la" '(lsp-execute-code-action :which-key "code action")
  "lr" '(lsp-rename :which-key "rename symbol")
  "lf" '(lsp-format-buffer :which-key "format buffer")
  "lo" '(lsp-organize-imports :which-key "organize imports")
  "ld" '(lsp-describe-thing-at-point :which-key "documentation")
  "ls" '(consult-lsp-symbols :which-key "workspace symbols")
  "li" '(lsp-find-implementation :which-key "find implementation")
  "lt" '(lsp-find-type-definition :which-key "find type definition")
  "lR" '(lsp-restart-workspace :which-key "restart workspace")

  "x"  '(:ignore t :which-key "errors")
  "xx" '(consult-flymake :which-key "list errors")
  "xn" '(flymake-goto-next-error :which-key "next error")
  "xp" '(flymake-goto-prev-error :which-key "previous error")

  "w"  '(:ignore t :which-key "windows")
  "wv" '(split-window-right :which-key "split right")
  "ws" '(split-window-below :which-key "split below")
  "wd" '(delete-window :which-key "close window")
  "wk" '(delete-window :which-key "close window")
  "wo" '(delete-other-windows :which-key "close others")
  "ww" '(other-window :which-key "other window")
  "w=" '(balance-windows :which-key "balance")
  "wu" '(winner-undo :which-key "undo layout")
  "wr" '(winner-redo :which-key "redo layout")

  "e"  '(neotree-toggle :which-key "file tree")
  "o"  '(:ignore t :which-key "open")
  "oe" '(neotree-toggle :which-key "file tree")
  "ot" '(eat :which-key "terminal")

  "t"  '(:ignore t :which-key "toggle")
  "tl" '(display-line-numbers-mode :which-key "line numbers")
  "tw" '(whitespace-mode :which-key "whitespace")
  "tt" '(toggle-truncate-lines :which-key "truncate lines")
  "td" '(toggle-debug-on-error :which-key "debug on error")

  "h"  '(:ignore t :which-key "help")
  "hk" '(describe-key :which-key "describe key")
  "hf" '(describe-function :which-key "describe function")
  "hv" '(describe-variable :which-key "describe variable")
  "hm" '(describe-mode :which-key "describe mode")
  "hb" '(describe-bindings :which-key "bindings")

  "/"  '(consult-line :which-key "search buffer")

  "q"  '(:ignore t :which-key "quit")
  "qq" '(save-buffers-kill-emacs :which-key "quit emacs")
  "qQ" '(kill-emacs :which-key "quit without saving"))

(use-package which-key
  :config
  (which-key-mode 1)
  (setq which-key-idle-delay 0.3
        which-key-add-column-padding 1
        which-key-max-description-length 40
        which-key-separator " → ")
  (which-key-setup-side-window-bottom))

(use-package dashboard
  :config
  (setq dashboard-center-content t
        dashboard-vertically-center-content t
        dashboard-startup-banner 'none
        dashboard-show-shortcuts nil
        dashboard-set-heading-icons t
        dashboard-set-file-icons t
        dashboard-icon-type 'nerd-icons
        dashboard-projects-backend 'project-el
        dashboard-items '((recents . 6)
                          (bookmarks . 4)
                          (projects . 4))
        dashboard-startupify-list '(dashboard-insert-newline
                                    dashboard-insert-banner-title
                                    dashboard-insert-items
                                    dashboard-insert-newline
                                    dashboard-insert-footer))
  (dashboard-setup-startup-hook))
