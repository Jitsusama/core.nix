# The checks of red-here, which checks.nix gathers with every other
# folder's.
{
  lib,
  pkgs,
  ...
}:
{
  # red-here names each mutant of a changed line no test fails, and refuses
  # or says whatever it couldn't judge; red-here-test.sh's opening lists
  # each case, over a stand-in crate and workspace it commits.
  # It builds its crate, so it runs with a C compiler to link it.
  red-here-names-a-mutant-no-test-fails =
    pkgs.runCommandCC "red-here-names-a-mutant-no-test-fails"
      {
        nativeBuildInputs = [
          pkgs.cargo
          pkgs.cargo-mutants
          pkgs.git
          pkgs.rustc
        ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./red-here-test.sh} ${./red-here.sh}
        touch $out
      '';
}
