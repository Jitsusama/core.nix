# necromass as two commands, each one Python file run by this Python, with
# no build and no library, so the file is the program: necromass itself, and
# necromass-gather, which brings home the lines of machines this one made.
# The gatherer reads what it asks of such a machine, far.sh, from beside its
# own file, so both lie in libexec and bin holds a link to it.
{
  lib,
  python3,
  runCommandLocal,
}:
runCommandLocal "necromass" { meta.mainProgram = "necromass"; } ''
  mkdir -p $out/bin $out/libexec/necromass
  (echo '#!${lib.getExe python3}'; cat ${./necromass.py}) > $out/bin/necromass
  (echo '#!${lib.getExe python3}'; cat ${./gather.py}) > $out/libexec/necromass/necromass-gather
  cp ${./far.sh} $out/libexec/necromass/far.sh
  chmod +x $out/bin/necromass $out/libexec/necromass/necromass-gather
  ln -s $out/libexec/necromass/necromass-gather $out/bin/necromass-gather
''
