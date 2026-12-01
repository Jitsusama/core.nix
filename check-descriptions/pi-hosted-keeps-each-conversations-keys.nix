''
  pi built with the host's patches, applied exactly, marks a model runtime that reads keys and
  headers through an auth context, gives each runtime the key, provider headers, model headers
  and OAuth headers its own context holds, never falls back to the process for one its context
  lacks, refuses header variables where it can't read the context, and reads the process for a
  runtime given none, as ordinary pi does
''
