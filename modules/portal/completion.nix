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
  scripts = "$out/share/zsh/site-functions";
in
# One script for each name the program is installed under, which asks
# the program by that name.
# Kept in Nix because each line reads what Nix gives it by a path only
# Nix knows: the kit's script, the program's build and this one's output.
runCommandLocal "portal-zsh-completion" { } ''
  mkdir -p ${scripts}
  for name in portal ostiole; do
    sed s/NAME/$name/g ${../terminal-kit/src/completion.zsh} > ${scripts}/_$name
    grep -q "^#compdef $name\$" ${scripts}/_$name
    ${lib.getBin portal}/bin/$name __complete -- - | grep -q '^--hold'
  done
''
