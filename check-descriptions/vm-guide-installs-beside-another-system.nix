''
  the guide installs a machine with no TPM and no Secure Boot onto a disk laid out as Asahi's
  installer leaves a Mac, confirming only its own partition and running no Secure Boot step:
  it makes the machine's partition in the free space and names Asahi's boot partition for it,
  every other partition the same byte for byte and every other table entry unchanged, Asahi's
  files kept beside systemd-boot; the machine boots by a YubiKey's PIN, its guide with nothing
  to seal, and its disk opens by the recovery words alone
''
