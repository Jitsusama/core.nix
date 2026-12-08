# open-quests as a command: the one Python file, run by this Python. It has
# no build and takes no library, so the file is the program.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "open-quests" { meta.mainProgram = "open-quests"; } ''
  mkdir -p $out/bin
  {
    echo '#!${lib.getExe python3}'
    cat ${./open-quests.py}
  } > $out/bin/open-quests
  chmod +x $out/bin/open-quests
''
