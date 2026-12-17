# The program call-transcripts asks a summary's questions of, made of
# `asks`, the command that loads the model and answers, as a shell
# reads it: that command run in a group of its own under
# background.slice, held to a soft bar.
#
# A load reads the model's files, about 15 GB of them, while the
# graphics driver takes the model's own memory, some 14 GB charged to no
# group. In the daemon's group with no bar, the cache those reads leave
# stands until the kernel takes it back for everything else that waits
# on memory. Held to a bar, the group gives its own read cache back on
# its own time as it reads.
#
# Measured on the XPS 14 on 12 December 2026, two summaries of one
# call, nobody at the desk: with no bar the group held 4130 MiB of the
# files and the Normal zone's free memory fell to 259 MiB under the
# load; held to 2 GiB it held 1801 MiB of them at most and the zone's
# least was 3687 MiB, the load 7.2 s against 7.0 s, the group a quarter
# of a second stalled in all. The second began with more of its room
# made, which by the rows is about 1.5 GiB of that difference, the bar
# about 2.9 GiB.
#
# The bar is a first figure. The model's process held 810 MiB of its
# own memory at most and 346 MiB mapped, which the bar leaves; raise it
# if that memory nears the bar or a load takes much over ten seconds.
# It's wrong if a load ever fails to end. A soft bar only: a hard one
# would end a load where this one slows it.
#
# Both summaries loaded the compiled model kept. A load that compiles
# first, as after the graphics driver changes, takes minutes and was
# never measured under a bar, so the model's process, told here the bar
# is its own, lifts it once a load has run half a minute and says so in
# the journal (modules/dictation/src/bin/call-transcripts/load/bar.rs).
#
# The daemon's stops are the group's too, which a group of its own
# otherwise outlasts: stopped or started again through systemd, as a
# switch does, the daemon takes its summary with it. Not PartOf, which
# carries a restart to the group as a restart and a stop as nothing,
# and a scope, starting only once, takes no restart: the group stayed
# (tests/vm/sound/call-transcripts.nix). A daemon that dies on its own
# leaves the model's process to end no later than its next read of the
# pipe the daemon held, where the daemon's own group ended it at once.
{ systemd, writeShellScript }:
asks:
writeShellScript "call-summarizer" ''
  # Said so the model's process knows the bar is its own to lift.
  export SUMMARIZER_BARRED=1
  exec ${systemd}/bin/systemd-run --user --scope --quiet --collect \
    --slice=background.slice \
    --property=MemoryHigh=2G \
    --property=StopPropagatedFrom=call-transcripts.service \
    -- ${asks}
''
