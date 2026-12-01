''
  pi built with the host's patches, applied exactly, writes one line to stderr for each
  extension whose handlers for one session event, or resources_discover, took 250 ms or
  more on its clock, and none at 249, each timed from its own start, its path quoted on one
  line, for session_start, a cancelling event, once, and resources_discover alike, a
  throwing handler too, two slow extensions on a line each, and none for a turn's streamed
  events though their handlers ran; a cancel still returns when stderr's write throws
''
