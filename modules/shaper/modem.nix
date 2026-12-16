# The option naming a network's cable modem, for the shaper's networks
# (nixos.nix), whose recorder keeps what the modem says of the line beside
# the reflectors' delays (src/record/modem.rs).
lib:
lib.mkOption {
  type = lib.types.nullOr (lib.types.strMatching "http://[^/@ ]+/?");
  default = null;
  example = "http://192.168.100.1";
  description = ''
    Where this network's cable modem answers its status pages, or null to
    read none. Set, shaper-record keeps the modem's word on the line in its
    record: each channel's power, signal to noise and error counts, and its
    log where it changed, every five minutes and at once when reflector
    probes start being lost, so a fault says in the same file whether the
    line saw it. The pages read are a Hitron CODA's; another make's are
    recorded as null. Only this network's recording reads it, since the
    address is anything's on another.
  '';
}
