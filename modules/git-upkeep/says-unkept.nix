# The program a Mac says its unkept nights into its own log by
# (says-unkept.c), built under the name health is to file the line by.
# A Mac's alone: the call is its system's, and Linux says a failed
# night to the journal.
{
  lib,
  stdenv,
  name ? "git-upkeep",
}:
stdenv.mkDerivation {
  pname = "${name}-says-unkept";
  version = "1";
  dontUnpack = true;
  buildPhase = ''
    $CC -Wall -Wextra -Werror -o ${name} ${./says-unkept.c}
  '';
  # In libexec and off every path: it is for the job's own agent, and
  # is no command of the account's.
  installPhase = ''
    install -D ${name} $out/libexec/${name}
  '';
  meta.platforms = lib.platforms.darwin;
}
