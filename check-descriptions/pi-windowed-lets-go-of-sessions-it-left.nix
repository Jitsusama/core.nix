''
  a windowed pi switched to another session in its own process lets go of the session it left,
  though it is the one pi started on and though work still running keeps that session's
  extension context, API and bus, as a background command keeps them, and the kept context
  still throws when read; started interactively on a pty, on Linux alone
''
