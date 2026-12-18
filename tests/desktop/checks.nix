# The checks of what the desktop test's areas judge by, apart from any VM,
# which checks.nix gathers with every other folder's; README.md beside this
# says what each file here is.
{ pkgs, ... }:
let
  python = pkgs.python3.withPackages (python: [ python.pytest ]);
in
{
  # How keeps-pace counts what its builder stole from the guest in each turn,
  # and the share that gives, proven on the figures of a VM held back on a
  # builder; and how it reads, from a stand-in for the builder's /proc, where
  # the VM's memory lies, which each load must pass, and what the builder's
  # NUMA balancing took under a load; and that none of the area's tests but
  # the storm's has anything made or taken away while its load runs, read
  # from the area's own file. Only the four files are copied, so a change
  # to another area's file rebuilds none of this.
  a-loaded-desktop-counts-what-its-builder-took =
    pkgs.runCommandLocal "a-loaded-desktop-counts-what-its-builder-took" { }
      ''
        cp ${./keeps_pace.py} keeps_pace.py
        cp ${./keeps-pace-test.py} keeps-pace-test.py
        cp ${./keeps-pace-proc-test.py} keeps-pace-proc-test.py
        cp ${./desktop-keeps-pace-vm-test.py} desktop-keeps-pace-vm-test.py
        PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 ${python}/bin/python -m pytest \
          -p no:cacheprovider --import-mode=importlib --quiet \
          keeps-pace-test.py keeps-pace-proc-test.py
        touch $out
      '';

  # What outlives-a-switch counts as a load of the shell's files in the old
  # shell's journal, on the lines the net's two failed runs held: Quickshell's
  # own line, and never a line of the shell's QML that names the word. Only
  # the two files are copied, so a change to another area's file rebuilds none
  # of this.
  a-switch-counts-only-quickshells-own-loads =
    pkgs.runCommandLocal "a-switch-counts-only-quickshells-own-loads" { }
      ''
        cp ${./switch_loads.py} switch_loads.py
        cp ${./switch-loads-test.py} switch-loads-test.py
        PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 ${python}/bin/python -m pytest \
          -p no:cacheprovider --import-mode=importlib --quiet switch-loads-test.py
        touch $out
      '';
}
# The reader only ever runs on the Linux VM, in its UTF-8 locale, which a Mac
# may not have, so its check is built only where the VM is.
// pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
  # How an area's wait on what the launcher reports ends, and what one that
  # never passes says, apart from any VM, with the reader it waits through
  # run against a stand-in journal on the shell and tools the VM gives it.
  # Only those three files are copied, for the same reason.
  a-desktop-wait-says-what-it-last-heard =
    pkgs.runCommandLocal "a-desktop-wait-says-what-it-last-heard"
      {
        REPORTS_SHELL = pkgs.lib.getExe pkgs.bash;
        REPORTS_TOOLS = pkgs.lib.makeBinPath (import ./reports-tools.nix pkgs);
      }
      ''
        cp ${./heard.py} heard.py
        cp ${./heard-test.py} heard-test.py
        cp ${./reports.sh} reports.sh
        PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 ${python}/bin/python -m pytest \
          -p no:cacheprovider --import-mode=importlib --quiet heard-test.py
        touch $out
      '';
}
