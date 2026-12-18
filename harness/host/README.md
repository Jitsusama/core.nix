# Shared pi Host

The runtime that holds several pi conversations in one process. It is not
an auto-discovered extension. Hosts install the session seam before loading
extensions and dispatch every callback within its conversation.

- cutover/: moving every live pi into the realm's host, each ending
  itself once free, for `scripts/host-cutover.ts`, and taking up one
  session's `/host` move, for `scripts/host-take-up.ts`.
- engine/: conversation ownership and pi's durable agent adapter.
- screen/: one persistent pi screen per conversation, which viewers join.
- service/: socket protocol, transport and the persistent restart roster.
- tender/: the light program a hold keeps for a session that runs here
  with no screen of pi's, so the hold lasts as long as the session.
- generation: the host generation, a whole number. A running host keeps
  the host code it started with while its conversations follow the
  install, until it restarts: for the minutes its conversations take
  to settle, through a call, and on a machine whose hosts wait for
  their person to leave (service/quiet.ts, a probe that holds `code`)
  for the hours they sit there. Raise the number in a change whose
  conversations can't run in a host of the version before it, as one
  that has an extension ask the host for something that host doesn't
  answer. A swap between two numbers still waits for the person to
  leave before it goes in, so the host restarts soon after it
  (core's modules/pi/harness-swap/restarts-hosts.sh). Nothing checks
  that a change which needs it raises it.

Service transport and persistent screens are separate pieces built beside
the engine. The engine's first landing owns identity, environment and the
live registry only; it does not yet run durable generations or claim parity.
