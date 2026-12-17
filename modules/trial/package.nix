# trial as a command: its Python files, run by this Python. It has no build
# and takes no library, so the files are the program. The one that is run
# reads the others beside it by name, and lays a new trial's folder from
# new/ beside it, so they all lie in libexec and bin holds a link to it,
# which Python follows to find them.
{
  lib,
  python3,
  runCommandLocal,
}:
let
  # The parts the command reads beside it, each named, so an edit to its
  # tests or its guide builds no command again.
  parts = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./new
      ./trial_ask.py
      ./trial_best.py
      ./trial_folder.py
      ./trial_held.py
      ./trial_makes.py
      ./trial_panel.py
      ./trial_person.py
      ./trial_prose.py
      ./trial_publish.py
      ./trial_queue.py
      ./trial_records.py
      ./trial_report.py
      ./trial_run.py
      ./trial_says.py
      ./trial_session.py
      ./trial_stats.py
      ./trial_work.py
    ];
  };
in
runCommandLocal "trial" { meta.mainProgram = "trial"; } ''
  mkdir -p $out/bin $out/libexec/trial
  (echo '#!${lib.getExe python3}'; cat ${./trial.py}) > $out/libexec/trial/trial
  chmod +x $out/libexec/trial/trial
  cp -r ${parts}/. $out/libexec/trial/
  ln -s $out/libexec/trial/trial $out/bin/trial
''
