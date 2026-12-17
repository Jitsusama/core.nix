''
  two machines a cloud provider makes, skiff and tern, built from this repository's outputs
  alone, and kestrel, a third whose node made them, linked to both through a stand-in
  provider: kestrel passes each the other's way, gives skiff a quest to write and starts a
  session on it, which runs as worker in the agent fence through skiff's launcher, and is
  then shut down for the rest of the test; the session asks its own carry to tern at skiff's
  worker socket, and skiff's node takes it on skiff's own word; tern lets the arrival and
  starts it as worker in the agent fence it declares; the handover the session left and the
  quest's README are tern's byte for byte; and skiff reads the session as running on tern,
  kestrel still down. Nothing is held of kestrel started again, and pi, the launchers'
  programs, the provider and the metadata server are stand-ins
''
