"""Stand in for the summarizer's model, which a VM can't run.

It answers as `call-transcripts ask` does, a JSON prompt a line in and a JSON answer a line
out, until its input ends. It finds no line that says what was decided, picks every line
it's shown, copies each marked line whole as its quote, and keeps every quote. Into the
folder named first it writes its process's id,
and whole at once the cache folder and the room's socket it was told of, notes "started"
in its log each time it starts, and
holds its first answer until something is written to the pipe named gate there, so a test
can start a call while it's summing up. While the folder holds a file named short it ends
as soon as it's noted its start, with the code that file holds, as `call-transcripts ask`
does where it finds too little memory free: 75 having asked for none, 69 its asks spent.
"""

import json
import os
import re
import sys
from pathlib import Path

folder = Path(sys.argv[1])
# Read before the start is noted, so a test that sees this start and then says the next is
# short doesn't end this one.
short = folder / "short"
ends = int(short.read_text()) if short.exists() else None
(folder / "summarizer-pid").write_text(f"{os.getpid()}\n")
for told, name in {"cache": "SUMMARIZER_CACHE", "room": "SUMMARIZER_ROOM"}.items():
    # Moved into place, so a test reading one as the next start writes it reads it whole.
    (folder / f"{told}.new").write_text(os.environ.get(name, ""))
    (folder / f"{told}.new").replace(folder / f"summarizer-{told}")
with (folder / "summarizer-log").open("a") as log:
    log.write("started\n")
if ends is not None:
    sys.exit(ends)
# Opening a pipe to read waits until the test opens it to write.
with (folder / "gate").open() as gate:
    gate.read()


def answer(prompt: str) -> str:
    """Answer as a model asked the summary's questions would."""
    if "is something decided" in prompt:
        return "NONE"
    if prompt.startswith("These are numbered lines"):
        return ", ".join(re.findall(r"^(L\d+) ", prompt, re.MULTILINE))
    if "Copy, word for word" in prompt:
        marked = re.search(r"^>>> L\d+ \[[^\]]*\] [^:]+: (.*)$", prompt, re.MULTILINE)
        return marked[1] if marked else "NONE"
    return "YES"


for line in sys.stdin:
    asked = json.loads(line)
    print(json.dumps({"answer": answer(asked["prompt"])}), flush=True)
