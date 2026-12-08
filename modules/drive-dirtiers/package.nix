# What names the cgroups and lays the file of who dirtied the drive's pages:
# the one Python file, run by this Python. It has no build and takes no
# library, so the file is the program. Only drive-dirtiers' unit runs it,
# by its path, so it is on no account's PATH.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "drive-dirtiers-lay" { meta.mainProgram = "drive-dirtiers-lay"; } ''
  mkdir -p $out/bin
  {
    echo '#!${lib.getExe python3}'
    cat ${./dirtiers.py}
  } > $out/bin/drive-dirtiers-lay
  chmod +x $out/bin/drive-dirtiers-lay
''
