# open-work-page as a command: the one Python file, run by this Python. It
# has no build and takes no library, so the file is the program.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "open-work-page" { meta.mainProgram = "open-work-page"; } ''
  mkdir -p $out/bin
  {
    echo '#!${lib.getExe python3}'
    cat ${./open-work-page.py}
  } > $out/bin/open-work-page
  chmod +x $out/bin/open-work-page
''
