# The Programs That Hear and See

Four programs built from this crate, each a folder with its `main.rs`,
on what the crate's library and dictation's own crate
([service](../../service)) hold between them:

- `call-transcripts/` writes down what's said on Joel's calls with
  Parakeet, each side heard apart, and sums a call up once it ends.
- `meaning/` says what the launcher's things and what's typed into it
  mean, and what pictures show, so the launcher lists what Joel meant
  beside what he typed.
- `noise-cancelled/` offers each microphone again as one of its own with
  the sounds around the voice taken out.
- `screen-text/` reads the words in Joel's screenshots, so they're found
  by them and copied out.

Dictation's own programs, `dictation` and `dictation-chord`, are built
from that crate and not here, so a change to these four leaves
dictation's service running.
