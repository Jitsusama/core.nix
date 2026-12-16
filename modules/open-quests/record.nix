# open-work-record as a command: its Python files, run by this Python.
# It has no build and takes no library, so the files are the program. The
# one that is run reads the two beside it by name, so all three lie in
# libexec and bin holds a link to it, which Python follows to find them.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "open-work-record" { meta.mainProgram = "open-work-record"; } ''
  mkdir -p $out/bin $out/libexec/open-work-record
  {
    echo '#!${lib.getExe python3}'
    cat ${./open-work-record.py}
  } > $out/libexec/open-work-record/open-work-record
  cp ${./record_list.py} $out/libexec/open-work-record/record_list.py
  cp ${./record_text.py} $out/libexec/open-work-record/record_text.py
  chmod +x $out/libexec/open-work-record/open-work-record
  ln -s $out/libexec/open-work-record/open-work-record $out/bin/open-work-record
''
