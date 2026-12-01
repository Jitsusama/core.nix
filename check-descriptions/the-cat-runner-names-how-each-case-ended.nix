''
  the margin cat's case runner fails a run with a case that failed, ran past its own processor
  time, was killed from outside or hung past the clock's guard, names each by how it ended and
  says every case's time, and stops at a hang, naming the cases it left unrun; it refuses
  limits that aren't whole seconds before any case runs, and, where the builder holds the run
  below a case's hard limit, says so once with the hard limit in force, what would fit and
  ulimit's reason, and runs no case; the check fails where that can't be shown; a case
  whose limits are refused as it is run fails unrun rather than running with none; and a run
  that can't make both its scratch files stops before any case, saying mktemp's reason and
  leaving neither behind, while one that makes both lets both go as it ends
''
