# The program a Mac's job says an error into the Mac's own log by
# (says-an-error.c), built under the name health is to file its lines
# by. A Mac's alone: the call is its system's, and Linux says a failed
# night to the journal.
{
  lib,
  stdenv,
  name ? "git-upkeep",
}:
stdenv.mkDerivation {
  pname = "${name}-says-an-error";
  version = "1";
  dontUnpack = true;
  buildPhase = ''
    $CC -Wall -Wextra -Werror -o ${name} ${./says-an-error.c}
  '';
  # In libexec and off every path: it is for the job's own agent, and
  # is no command of the account's.
  installPhase = ''
    install -D ${name} $out/libexec/${name}
  '';
  meta.platforms = lib.platforms.darwin;
}
