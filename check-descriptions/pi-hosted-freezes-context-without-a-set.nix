''
  pi built with the host's patches, applied exactly, freezes a context entry it reads and everything
  in it without putting any of its objects in a weak set, where unpatched every object went into one
  set for the process's life
''
