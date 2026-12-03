# zsh's completion for omni, as `omni completion zsh` writes it: what
# home.nix installs, so Tab offers what omni's help lists.
{
  callPackage,
  lib,
  runCommandLocal,
}:
let
  omni = callPackage ./package.nix { };
in
runCommandLocal "omni-zsh-completion" { } ''
  mkdir -p $out/share/zsh/site-functions
  ${lib.getExe omni} completion zsh > $out/share/zsh/site-functions/_omni
  grep -q '^#compdef omni$' $out/share/zsh/site-functions/_omni
''
