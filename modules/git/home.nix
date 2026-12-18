# git in the account: who commits, by the identity module, the settings and
# ignores every machine shares, and where git reads them, after what
# programs write to ~/.gitconfig themselves (declared-last.sh).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (config.jitsusama) identity;
  declared = "${config.xdg.configHome}/git/declared.config";
  declaredLast = pkgs.writeShellApplication {
    name = "declared-last";
    runtimeInputs = [
      config.programs.git.package
      pkgs.coreutils
      pkgs.gnused
    ];
    text = builtins.readFile ./declared-last.sh;
  };
in
{
  imports = [ ../identity/home.nix ];

  options.jitsusama.git.emailByRemote = lib.mkOption {
    type = lib.types.attrsOf lib.types.str;
    default = { };
    example = {
      "https://github.com/someone/**" = "someone@example.org";
      "git@github.com:someone/**" = "someone@example.org";
    };
    description = ''
      Emails Joel commits under in a repository whose remote's URL matches
      the glob each is named by, in place of the identity's email, so work
      on his own repositories is attributed to the address he keeps for
      them on a machine that works under another. git matches each glob
      against every remote's URL, as includeIf's hasconfig:remote.*.url
      does.
    '';
  };

  options.jitsusama.git.programIncludes = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    description = ''
      Files programs keep their own git settings in and include from
      ~/.gitconfig themselves. Each switch includes them there ahead of the
      declared settings, where the program looks, so it finds its include
      and adds no other below them.
    '';
  };

  config = {
    # Programs change their own settings with git config --global, so the file
    # git writes, ~/.gitconfig, stays a plain file, and it includes what's
    # declared here at its end, where git reads it over what they wrote. Nothing
    # is linked at ~/.config/git/config, so an older generation's link there has
    # nothing in its way.
    xdg.configFile."git/config".target = "git/declared.config";
    home.activation.gitReadsTheDeclaredLast = lib.hm.dag.entryAfter [ "linkGeneration" ] ''
      run ${lib.getExe declaredLast} ${
        lib.escapeShellArgs (
          [
            declared
            "${config.home.homeDirectory}/.gitconfig"
          ]
          ++ config.jitsusama.git.programIncludes
        )
      }
    '';

    programs.git = {
      enable = true;
      settings = {
        user = {
          inherit (identity) name;
          email = lib.mkIf (identity.email != null) identity.email;
        };
        # Deletes the local branches whose upstream has gone, such as merged ones.
        aliases.prune-branches = lib.concatStringsSep " | " [
          "!git fetch --prune && git branch -vv"
          "grep ': gone]'"
          "awk '{print $1}'"
          "xargs -r git branch -D"
        ];
        core.autocrlf = "input";
        # A branch's change ends and its remote drops the branch, hundreds a week
        # where agents cut them: a fetch that only adds kept 10,336 of origin's
        # branches in one clone on 18 December 2026, where origin held 994.
        fetch.prune = true;
        filter.lfs = {
          clean = "git-lfs clean -- %f";
          smudge = "git-lfs smudge -- %f";
          process = "git-lfs filter-process";
          required = true;
        };
        init.defaultBranch = "main";
        pull.rebase = true;
        push.autoSetupRemote = true;
      };
      # Each comes after the identity's email in the file git reads last, so
      # where a remote matches, its email is the one git takes.
      includes = lib.mapAttrsToList (glob: email: {
        condition = "hasconfig:remote.*.url:${glob}";
        contents.user.email = email;
      }) config.jitsusama.git.emailByRemote;
      ignores = [
        ".tool-version"
        ".vscode/"
        "*.code-workspace"
        "*.idea/"
        "*.iml"
        "*.DS_Store"
        "**/.bundle/config"
        ".review/"
        ".worktrees/"
        "**/.pi/*"
        "!**/.pi/extensions/"
        "!**/.pi/prompts/"
        "!**/.pi/skills/"
        "!**/.pi/themes/"
      ];
    };
  };
}
