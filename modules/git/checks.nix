# The checks of git, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
onLinux {
  # A code host drops a branch when its change ends, and a clone goes on
  # tracking it until a fetch prunes, which git's own doesn't unasked. The
  # declared settings ask, so a clone tracks what its remote holds and no
  # sweep has to come for the rest. tests/a-fetch-drops-what-the-remote-dropped.sh
  # fetches under them from a remote that dropped a branch.
  a-fetch-drops-what-the-remote-dropped =
    let
      home = account (bareNixos [ self.nixosModules.workstation ]);
    in
    pkgs.runCommandLocal "a-fetch-drops-what-the-remote-dropped" { nativeBuildInputs = [ pkgs.git ]; }
      ''
        ${lib.getExe pkgs.bash} ${./tests/a-fetch-drops-what-the-remote-dropped.sh} \
          ${home.home-files}
        touch $out
      '';

  # Programs change their own git settings with git config --global, which
  # fails on a file the store holds, and what's declared still has to win
  # over what they wrote. So the check runs the switch's own step, with the
  # account's home moved here, then writes as programs do, an include of
  # their own file among them, and switches again. A program that includes
  # its file itself has to find it ahead of the declared settings after the
  # first switch, once, or it adds another below them, as dev does. Neither
  # global file may be a link, or an older generation's link would be in
  # the way of a rollback. tests/git-settings-stay-writable.sh runs it.
  git-settings-stay-writable =
    let
      home = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone =
            { config, ... }:
            {
              jitsusama.git.programIncludes = [ "${config.xdg.configHome}/program/gitconfig" ];
            };
        }
      ]);
    in
    pkgs.runCommandLocal "git-settings-stay-writable" { nativeBuildInputs = [ pkgs.git ]; } ''
      ${lib.getExe pkgs.bash} ${./tests/git-settings-stay-writable.sh} \
        ${home.home-files} ${home.home.activationPackage}/activate \
        ${lib.escapeShellArgs [
          home.home.homeDirectory
          home.programs.git.settings.user.name
        ]}
      touch $out
    '';

  # A repository whose remote matches a glob emailByRemote names commits
  # under that glob's email, and every other under the identity's, as git
  # itself reads the declared settings. tests/email-follows-the-remote.sh
  # runs git over them.
  email-follows-the-remote =
    let
      identity = "work@example.com";
      remote = "own@example.org";
      home = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama = {
            identity.email = identity;
            git.emailByRemote = {
              "https://github.com/someone/**" = remote;
              "git@github.com:someone/**" = remote;
            };
          };
        }
      ]);
    in
    pkgs.runCommandLocal "email-follows-the-remote" { nativeBuildInputs = [ pkgs.git ]; } ''
      ${lib.getExe pkgs.bash} ${./tests/email-follows-the-remote.sh} \
        ${home.home-files} ${
          lib.escapeShellArgs [
            identity
            remote
            "https://github.com/someone/repository.git"
            "git@github.com:someone/repository.git"
          ]
        }
      touch $out
    '';
}
