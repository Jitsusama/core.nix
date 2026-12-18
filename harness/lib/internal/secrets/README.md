# Secrets

Credentials kept from what the model and the disk see, for the
scrubber, the stored results and the secret-run tool.

## Files

- **`echoed-words.ts`**: the words a command's `echo` or `printf`
  only prints, taken out before the command is asked whether it
  prints the environment, so `echo "env rc=$?"` is no `env`.
- **`marks.ts`**: the scrub's marks a write or an edit would add to
  a file that doesn't hold them, where they would replace the
  credentials they stand for, and why such a call is refused.
- **`secret-ask.ts`**: an agent's ask for one work secret as core's
  passwords daemon, or the secret-asks daemon before it, reads it, and
  the answer it writes beside it; only
  pi asks, from outside the fence, and an ask the daemon would refuse is
  refused before it's written.
- **`machine-ask.ts`**: a secret ask sent from another machine, filed
  here for Joel as that machine's own, and what is refused before he
  sees it.
- **`ask-home.ts`**: the same ask as the machine that sends it says
  it, as a want the node carries, and the one line that answers it.
- **`sealed.ts`**: the key a session makes for one such ask, what the
  value is sealed to at home and bound to, and its one opening.
- **`hpke.ts`**: the opening side of RFC 9180's HPKE for the one
  suite a sealed value crosses in, held to the RFC's vector.
- **`given-run.ts`**: a command run on this machine with a released
  value in its one variable, handed over a pipe, inside the wrap the
  session's commands run in.
- **`masked.ts`**: that command's output with the value masked, as
  the daemon masks it, and cut at its cap.
- **`machine-ask-bounds.ts`**: the two bounds home holds a machine to:
  one ask waiting at a time, and none again within the hour of Joel's
  no.
- **`saved-output.ts`**: the file pi or pi-durable saved a long
  command's whole output to, scrubbed as its answer is, by the
  secret-scrub extension and by a host's tool round alike.
- **`scrubbed-reread.ts`**: a reader that keeps what a file read as,
  for a parse that scrubs: what it kept is answered only while the
  credentials known are those it was scrubbed by; and how a folder's
  mirror reads such files, with what says so once for all it keeps,
  each parsed as its text lands by the one listing its ask took.
- **`secrets.ts`**: the shapes a credential takes in a tool's output,
  and how one is replaced by a mark naming its kind, for the answers,
  the saved output and the stored results that hold them; and one
  scrub of a tool's whole answer, read by the call's input.
- **`words.ts`**: the words of a printing of the environment, each
  judged on its own (which is a variable's name, which could be a
  credential), and the mark that stands where one was.
