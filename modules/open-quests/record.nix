# open-work-record as a command: the one Python file, run by this Python.
# It has no build and takes no library, so the file is the program.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "open-work-record" { meta.mainProgram = "open-work-record"; } ''
  mkdir -p $out/bin
  {
    echo '#!${lib.getExe python3}'
    cat ${./open-work-record.py}
  } > $out/bin/open-work-record
  chmod +x $out/bin/open-work-record
''
