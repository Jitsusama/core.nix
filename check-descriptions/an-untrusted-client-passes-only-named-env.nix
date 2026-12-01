''
  the Nix daemon hands a client that isn't trusted only the impure-env variables the machine
  names, and only to fixed-output builds, however the client asks, and logs no value, so a
  private fetch works without trusting the account that asks; the daemon's and the door's
  units carry the names, and nix.conf, which other Nixes read, none
''
