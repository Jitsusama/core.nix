# zsh's completion for portal, written here since a command that is its
# own leaf has no `completion` word to print it (docs/commands.md, Tab):
# the terminal kit's script under portal's name, which asks portal what
# to offer on each Tab. home.nix installs it. The build asks portal once
# as the script would, so a portal that stopped answering Tab fails here
# and is never installed beside a script that offers nothing.
{
  callPackage,
  lib,
  runCommandLocal,
}:
let
  portal = callPackage ./package.nix { };
  script = "$out/share/zsh/site-functions/_portal";
in
runCommandLocal "portal-zsh-completion" { } ''
  mkdir -p $out/share/zsh/site-functions
  sed s/NAME/portal/g ${../terminal-kit/src/completion.zsh} > ${script}
  grep -q '^#compdef portal$' ${script}
  ${lib.getExe portal} __complete -- - | grep -q '^--hold'
''
