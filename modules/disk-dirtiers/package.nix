# What names the cgroups and lays the file of who dirtied the disk's pages:
# the one Python file, run by this Python. It has no build and takes no
# library, so the file is the program. Only disk-dirtiers' unit runs it,
# by its path, so it is on no account's PATH.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "disk-dirtiers-lay" { meta.mainProgram = "disk-dirtiers-lay"; } ''
  mkdir -p $out/bin
  {
    echo '#!${lib.getExe python3}'
    cat ${./dirtiers.py}
  } > $out/bin/disk-dirtiers-lay
  chmod +x $out/bin/disk-dirtiers-lay
''
