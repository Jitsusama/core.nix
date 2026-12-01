''
  pi built with the host's patches, applied exactly, runs work the host's agent starts itself as
  one of its own runs: busy from its start, before_agent_start told it carries on, the same prompt
  and sections a prompt's run sends with no change recorded, a handler's message held for the next
  prompt, and one agent_settled at its end; work inside a run already going joins it. After a
  restart that changed the sections, the run's first request carries them, sent once across its
  turns, a message sent as it starts lands after its first turn's tool results, and one held by a
  start that fails, or by work that fails or is aborted, waits for the next turn
''
