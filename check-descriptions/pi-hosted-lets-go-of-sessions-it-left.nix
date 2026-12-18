''
  pi built with the host's patches, applied exactly, lets go of a session its runtime switched away
  from, though work begun there still keeps that session's extension context, API and bus, as a
  background command keeps them, and the kept context throws when read; unpatched, the session stayed
  reachable for as long as the work kept them
''
