# The checks of red-here, which checks.nix gathers with every other
# folder's.
{
  lib,
  pkgs,
  ...
}:
{
  # red-here names each mutant of a changed line no test fails, and none of
  # one a test pins, leaving a binary's main and the lines the change didn't
  # touch alone, refuses a checkout with changes or a call naming no commit,
  # and passes a change with no Rust (red-here-test.sh, over a stand-in
  # crate it commits).
  # It builds its crate, so it runs with a C compiler to link it.
  red-here-names-a-line-no-test-fails =
    pkgs.runCommandCC "red-here-names-a-line-no-test-fails"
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
