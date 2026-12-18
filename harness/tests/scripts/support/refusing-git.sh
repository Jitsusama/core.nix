#!/usr/bin/env bash
# A git for a test machine's path whose origin refuses connections: it
# fails the first FAKE_REFUSES of each kind of read of origin, a
# clone, a fetch and an ls-remote, in the words git had for a host
# that answered 503 on 18 December 2026, writing the kind down in
# FAKE_REFUSED, and is the machine's own git, FAKE_GIT, for every
# read after those and for all else.
case " $* " in
  *" clone "*" file://"*) kind=clone ;;
  *" fetch "*" origin "*) kind=fetch ;;
  *" ls-remote origin "*) kind=ls-remote ;;
  *) kind= ;;
esac
if [[ -n $kind && $(grep -cx "$kind" "$FAKE_REFUSED") -lt $FAKE_REFUSES ]]; then
  echo "$kind" >> "$FAKE_REFUSED"
  echo "fatal: unable to access 'https://example.com/owner/name.git/': The requested URL returned error: 503" >&2
  exit 128
fi
exec "$FAKE_GIT" "$@"
