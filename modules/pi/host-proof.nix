# A runtime's proof as the harness's host-prove writes it, for a check
# that builds an account with pi hosts: FIELDS over what every proof
# says, written without building anything, so reading it back needs no
# build at evaluation.
fields:
builtins.toFile "pi-host-proof.json" (
  builtins.toJSON (
    {
      kind = "pi-host-runtime-proof";
      version = 1;
      harness = "0000000000000000000000000000000000000000";
      files = 14;
      cases = 71;
      provenAt = "2026-11-10T11:00:00.000Z";
    }
    // fields
  )
)
