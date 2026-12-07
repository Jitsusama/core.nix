# The checks of bat, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  lib,
  onLinux,
  pkgs,
  workstation,
  ...
}:
# What follows runs the Linux workstation's own bat, which a Mac can't run.
onLinux {
  # bat colours code in the account's theme from a cache built once, with
  # nothing to say, and delta finds the theme through it too; a switch
  # builds no cache of its own (tests/bat-reads-its-theme.sh).
  bat-reads-its-theme =
    let
      home = account workstation;
      step = home.home.activation.batCache.data or "";
    in
    assert lib.assertMsg (!lib.hasInfix "cache --build" step) "A switch still builds bat's cache.";
    pkgs.runCommandLocal "bat-reads-its-theme" { } ''
      ${lib.getExe pkgs.bash} ${./tests/bat-reads-its-theme.sh} ${
        lib.escapeShellArgs [
          home.home-files
          (lib.getExe home.programs.bat.package)
          (lib.getExe home.programs.delta.package)
          home.jitsusama.theme.terminal.magenta
        ]
      }
      touch $out
    '';

  # Two builds of bat's cache on one machine are the same bytes, which two
  # machines that each build it need before they can hold the same one. bat
  # writes the moment it built a cache into it, which nothing reads, and
  # the build puts back to none.
  bat-builds-its-cache-the-same-twice =
    let
      cache = (account workstation).xdg.cacheFile.bat.source;
      # The same build told one thing more, which makes it a second build.
      again = cache.overrideAttrs { again = true; };
    in
    # Were the second build the first, the two would agree whatever it wrote.
    assert cache.drvPath != again.drvPath;
    pkgs.runCommandLocal "bat-builds-its-cache-the-same-twice" { } ''
      diff -r ${cache} ${again} || {
        echo "two builds of bat's cache differ"
        exit 1
      }
      touch $out
    '';
}
