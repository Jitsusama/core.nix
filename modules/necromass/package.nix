# necromass as a command: the one Python file, run by this Python. It has no
# build and takes no library, so the file is the program.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "necromass" { meta.mainProgram = "necromass"; } ''
  mkdir -p $out/bin
  {
    echo '#!${lib.getExe python3}'
    cat ${./necromass.py}
  } > $out/bin/necromass
  chmod +x $out/bin/necromass
''
