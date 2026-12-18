"""Run trial over a trial's folder against stand-in models, for checks.nix.

Each case lays a folder with `trial new`, points its models at a server of this file's that
speaks the three makers' APIs, and runs the command as a session would. The stand-in answers
by what it is asked: a piece names the model that wrote it, a panel's reader called cedar or
aspen ranks alder's piece first wherever it stands, and the one called dogwood ranks first
whatever it is shown first, so its verdicts flip with the order. Every call reports the same
tokens and cedar costs twice what the others do, so what a record cost can be worked out by
hand and a call priced at another model's table shows.

The cases of sessions copy the trial in works/ beside this file, whose start script stands in
for a headless session: it prints a session's events and changes the tree it is run in.

Long because its cases share the one stand-in for every model and the helpers that lay a
trial and read its tables, which a split would have each file carry again.

usage: trial-test.py TRIAL
"""

from __future__ import annotations

import contextlib
import fcntl
import hashlib
import importlib.util
import json
import os
import re
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable
    from email.message import Message
    from types import ModuleType

USAGE = 64
BAD_INPUT = 65
UNAVAILABLE = 69
NOT_FOUND = 66
TRY_AGAIN = 75
INTERRUPTED = 130
# What one stand-in call or turn costs at the stand-in's prices, in dollars.
CALL_USD = 0.00675
# The readings the laid trial's measures ask for, and how long any one command may take.
READINGS = 12
PATIENCE_SECONDS = 300
# The columns a level's help has to fit.
SCREEN = 80
# What every stand-in call says it used: fresh input, output, cache read and cache write.
FRESH, OUTPUT, READ, WRITTEN = 1000, 100, 5000, 200
# What the Google-shaped stand-in says it thought, which is priced as output.
THOUGHT = 40

MODELS = """
[models.{name}]
maker = "{maker}"
api = "{api}"
url = "http://127.0.0.1:{port}{path}"
id = "{name}-1"
note = "{note}"
[models.{name}.usd_per_million]
input = {fresh}
output = {output}
cache_read = {read}
cache_write = {written}
"""
# A million tokens' dollars at the stand-in's prices: fresh, output, cache read and write.
PRICES = (3.0, 15.0, 0.3, 3.75)
# One call's dollars at those prices, and at cedar's, which are twice them.
CALL = sum(n * usd for n, usd in zip((FRESH, OUTPUT, READ, WRITTEN), PRICES, strict=True)) / 1e6
CEDAR = 2 * CALL
SHAPES = {
    "anthropic-messages": "/v1/messages",
    "openai-responses": "/v1/responses",
    "google-generate": "/v1/models/{id}:streamGenerateContent?alt=sse",
}
MADE_BY = (
    ("alder", "first-maker", "anthropic-messages", 1),
    ("aspen", "first-maker", "anthropic-messages", 1),
    ("birch", "second-maker", "openai-responses", 1),
    ("cedar", "third-maker", "openai-responses", 2),
    ("dogwood", "fourth-maker", "google-generate", 1),
)


# How much lower a harsh reader marks a piece overall.
HARSHER = 3
# The one folder of items a lay script writes whole: the speech ladder's.
SPEECH_ITEMS = ("items", "speech")


def panel_said(model: str, held: str, *, harsh: bool = False) -> str:
    """Mark and rank the pieces a panel shows, as the stand-in reader of this name would.

    A harsh reader marks every piece three lower overall, so whose marks a table holds shows.
    """
    less = HARSHER if harsh else 0
    shown = re.findall(r"===== PIECE ([A-Z]) =====\n(.*?)(?=\n\n===== PIECE|\Z)", held, re.DOTALL)
    best = [letter for letter, text in shown if "alder-1" in text and "edited" not in text]
    rest = [letter for letter, _ in shown if letter not in best]
    rank = [letter for letter, _ in shown] if model.startswith("dogwood") else [*best, *rest]
    marks: dict[str, object] = {
        letter: {
            "flow": 8 if letter in best else 5,
            "easy": 7,
            "overall": (8 if letter in best else 5) - less,
            "answers_first": letter in best,
            "lost_at": None if letter in best else "The second sentence.",
            "unexplained": [] if letter in best else ["the job"],
            "reread": 0,
        }
        for letter, _ in shown
    }
    return json.dumps({**marks, "rank": rank, "why": "It reads as speech."})


def said_by(model: str, held: str, *, harsh: bool = False) -> str:
    """Answer as the stand-in model would, by what it was asked."""
    asked = len(re.findall(r"^\d+\. ", held.rsplit("QUESTIONS", maxsplit=1)[-1], re.MULTILINE))
    key = [
        {"q": "Why did the backup fail?", "a": "The second disk was full."},
        {"q": "What is still open?", "a": "The prune step is off."},
    ]
    wrong = [{"claim": "it took an hour", "record": "it took eleven minutes"}]
    checked = {"claims": 4, "wrong": wrong if "birch" in held else [], "unsupported": []}
    edited = " edited" if "THE DRAFT" in held else ""
    answers = {
        "List what they most need": json.dumps(
            ["The backup failed for want of room.", "The prune step is still off."]
        ),
        "Merge the lists": "Here it is: " + json.dumps(key),
        "Answer each question from it": json.dumps(
            ["It ran out of room.", *["NOT SAID"] * (asked - 1)]
        ),
        "You grade answers": json.dumps(["RIGHT", *["NOTSAID"] * (held.count("Candidate:") - 1)]),
        "Check it against that record": json.dumps(checked),
        "candidate pieces under letters": panel_said(model, held, harsh=harsh),
    }
    return next(
        (answer for marker, answer in answers.items() if marker in held),
        f"The backup failed because the second disk was full. Written by {model}{edited}.",
    )


class Models(ThreadingHTTPServer):
    """A server standing in for every model, keeping what it was asked."""

    def __init__(self) -> None:
        """Listen on a port of its own and answer from a thread."""
        super().__init__(("127.0.0.1", 0), Asked)
        self.asked: list[tuple[str, str, dict[str, object]]] = []
        self.broken: set[str] = set()
        # Models that answer prose whatever is asked, and models whose answers end at a limit.
        self.rambling: set[str] = set()
        self.cut_short: set[str] = set()
        # Models that refuse what they are sent, and models that fail the first call only.
        self.refusing: set[str] = set()
        self.failing_once: set[str] = set()
        # The keys it was sent, each with the header it came in.
        self.keys: set[tuple[str, str]] = set()
        # What every piece written from now on says after its own words.
        self.says_more = ""
        # Readers that mark every piece lower overall than the others do.
        self.harsh: set[str] = set()
        # Held while a call is found failing once, so two calls at once don't both find it so.
        self.once = threading.Lock()
        threading.Thread(target=self.serve_forever, daemon=True).start()

    def server_close(self) -> None:
        """Stop answering before the socket is closed, so no thread is left serving nothing."""
        self.shutdown()
        super().server_close()

    def keyed(self, headers: Message) -> None:
        """Keep the key a call came with, by the header it came in."""
        for header in ("x-api-key", "authorization", "x-goog-api-key"):
            if headers.get(header):
                self.keys.add((header, headers[header]))

    def held_by(self, model: str) -> list[str]:
        """Everything a model was sent, a call each."""
        return [held for name, held, _ in self.asked if name == model]


class Asked(BaseHTTPRequestHandler):
    """One call to a stand-in model, answered as its maker's API streams."""

    def log_message(self, *_: object) -> None:
        """Say nothing of a call on stderr."""

    def do_POST(self) -> None:
        """Answer a call in the shape its path asks for."""
        models = self.server
        assert isinstance(models, Models), models
        body = json.loads(self.rfile.read(int(self.headers["content-length"])))
        found = re.search(r"models/([a-z0-9-]+):", self.path)
        model = found.group(1) if found else str(body["model"])
        held = json.dumps(body)
        if "systemInstruction" in body or "contents" in body:
            parts = [body.get("systemInstruction", {"parts": [{"text": ""}]}), *body["contents"]]
            held = "\n\n".join(part["parts"][0]["text"] for part in parts)
        elif "input" in body:
            held = "\n\n".join(one["content"] for one in body["input"])
        elif "messages" in body:
            system = [block["text"] for block in body.get("system", [])]
            held = "\n\n".join([*system, *(one["content"] for one in body["messages"])])
        models.asked.append((model, held, body))
        models.keyed(self.headers)
        with models.once:
            fails = model in models.broken or model in models.failing_once
            models.failing_once.discard(model)
        if fails:
            self.send_error(500, "the stand-in is broken")
            return
        if model in models.refusing:
            self.send_error(401, "the stand-in knows no such key")
            return
        text = said_by(model, held, harsh=model.split("-")[0] in models.harsh)
        text += models.says_more if "Written by" in text else ""
        text = "That isn't what was asked." if model in models.rambling else text
        cut = model in models.cut_short
        if self.path.endswith("/messages"):
            used = {
                "input_tokens": FRESH,
                "cache_read_input_tokens": READ,
                "cache_creation_input_tokens": WRITTEN,
            }
            events: list[object] = [
                {"type": "message_start", "message": {"usage": used}},
                {"type": "content_block_delta", "delta": {"type": "text_delta", "text": text}},
                {
                    "type": "message_delta",
                    "delta": {"stop_reason": "max_tokens" if cut else "end_turn"},
                    "usage": {"output_tokens": OUTPUT},
                },
            ]
        elif self.path.endswith("/responses"):
            details = {"cached_tokens": READ, "cache_write_tokens": WRITTEN}
            usage = {
                "input_tokens": FRESH + READ + WRITTEN,
                "input_tokens_details": details,
                "output_tokens": OUTPUT,
            }
            events = [
                {"type": "response.output_text.delta", "delta": text},
                {
                    "type": "response.incomplete",
                    "response": {
                        "usage": usage,
                        "incomplete_details": {"reason": "max_output_tokens"},
                    },
                }
                if cut
                else {"type": "response.completed", "response": {"usage": usage}},
            ]
        else:
            counted = {
                "promptTokenCount": FRESH + READ,
                "cachedContentTokenCount": READ,
                "candidatesTokenCount": OUTPUT,
                "thoughtsTokenCount": THOUGHT,
            }
            ended = "MAX_TOKENS" if cut else "STOP"
            said = {"content": {"parts": [{"text": text}]}, "finishReason": ended}
            events = [{"candidates": [said], "usageMetadata": counted}]
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.end_headers()
        for event in events:
            self.wfile.write(f"data: {json.dumps(event)}\n\n".encode())


def words(program: str, *asked: str) -> list[str]:
    """Give the command's line: as built by its own first line, or the file by this Python."""
    return [*([] if os.access(program, os.X_OK) else [sys.executable]), program, *asked]


def hurried() -> dict[str, str]:
    """Give what the command is run with: no wait before a retry or an unheeded session's end."""
    return {**os.environ, "TRIAL_RETRY_SECONDS": "0", "TRIAL_GRACE_SECONDS": "0.2"}


def trial(program: str, *asked: str) -> subprocess.CompletedProcess[str]:
    """Run the command to its end, keeping what it said: one that never ends fails the case.

    It is given no terminal to ask at, wherever the cases themselves are run from.
    """
    return subprocess.run(
        words(program, *asked),
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        check=False,
        env=hurried(),
        timeout=PATIENCE_SECONDS,
    )


def answered(program: str, *asked: str) -> dict[str, object]:
    """Run the command for its JSON answer, which has to come with a clean exit."""
    said = trial(program, *asked, "--json")
    assert said.returncode == 0, said
    held = json.loads(said.stdout)
    assert isinstance(held, dict), said
    return held


def laid(program: str, here: Path, models: Models) -> Path:
    """Lay a trial's folder of two items whose models are the stand-in's."""
    folder = here / "trial"
    assert trial(program, "new", str(folder)).returncode == 0
    (folder / "models.toml").write_text(
        "".join(
            MODELS.format(
                name=name,
                maker=maker,
                api=api,
                port=models.server_port,
                path=SHAPES[api],
                note="You have no tools here." if name == "dogwood" else "",
                fresh=PRICES[0] * times,
                output=PRICES[1] * times,
                read=PRICES[2] * times,
                written=PRICES[3] * times,
            )
            for name, maker, api, times in MADE_BY
        )
    )
    second = folder / "items" / "second"
    second.mkdir()
    for name in ("item.toml", "context.txt"):
        (second / name).write_text((folder / "items" / "first" / name).read_text())
    return folder


def worked(here: Path) -> Path:
    """Lay the trial of sessions: works/ copied, its scripts run by this Python, two items."""
    folder = here / "works"
    shutil.copytree(Path(__file__).parent / "works", folder)
    for path in (folder, *folder.rglob("*")):
        # A copy out of a store that can't be written keeps that, and records land here.
        path.chmod(0o755)
    for script in (folder / "scripts").glob("*.py"):
        # A build has no /usr/bin/env, so each script names the Python that runs this file.
        script.write_text(f"#!{sys.executable}\n" + script.read_text().split("\n", 1)[1])
    for name in ("first", "second"):
        (folder / "items" / name).mkdir(parents=True)
        shutil.copy(folder / "item.toml", folder / "items" / name / "item.toml")
    return folder


def armed(folder: Path, name: str, effort: str, caps: tuple[int, float, float]) -> None:
    """Add an arm to the trial of sessions: alder at an effort the stand-in takes as a way to go."""
    turns, usd, minutes = caps
    (folder / "arms" / f"{name}.toml").write_text(
        f'model = "alder"\neffort = "{effort}"\nway = "session"\nstart = "scripts/session.py"\n'
        f"\n[caps]\nturns = {turns}\nusd = {usd}\nminutes = {minutes}\n"
    )


def put_aside(folder: Path, kind: str, arm: str) -> dict[str, object]:
    """Give the last record set aside of the first item's pieces or scores, by its arm."""
    under = folder / "records" / "set-aside" / kind
    of_it = [path for path in under.rglob("*.json") if "first" in path.parts and arm in str(path)]
    return held_in(max(of_it))


def held_in(path: Path) -> dict[str, object]:
    """Give the record a file holds."""
    held = json.loads(path.read_text())
    assert isinstance(held, dict), path
    return held


def changed(path: Path, old: str, new: str) -> None:
    """Change one thing a file says, which it has to say."""
    text = path.read_text()
    assert old in text, (path, old)
    path.write_text(text.replace(old, new))


def table(report: dict[str, object], measure: str, kind: str) -> dict[str, object]:
    """Give one table of a report, by its measure and kind."""
    tables = report["tables"]
    assert isinstance(tables, list), tables
    found = [one for one in tables if one["measure"] == measure and one["kind"] == kind]
    assert len(found) == 1, (measure, kind, [(one["measure"], one["kind"]) for one in tables])
    assert isinstance(found[0], dict), found
    return found[0]


def rows(drawn: dict[str, object], key: str) -> dict[str, dict[str, object]]:
    """Give a table's rows by one of their columns."""
    held = drawn["rows"]
    assert isinstance(held, list), held
    return {str(row[key]): row for row in held}


def the_command_answers_help_and_refuses_a_wrong_word(program: str, here: Path) -> None:
    bare = trial(program)
    assert bare.returncode == 0, bare
    assert bare.stdout.startswith("Usage:  trial [OPTIONS] COMMAND"), bare
    assert bare.stderr == "", bare
    assert trial(program, "--help").stdout == bare.stdout
    refused = trial(program, "--json")
    assert (refused.returncode, refused.stdout) == (USAGE, ""), refused
    assert json.loads(refused.stderr)["schema"] == "error/1", refused
    words = ("new", "check", "run", "adopt", "status", "report", "export", "pick", "publish")
    for word in words:
        helped = trial(program, word, "--help")
        assert helped.returncode == 0, helped
        assert helped.stdout.startswith(f"Usage:  trial {word}"), helped
        assert "Examples:" in helped.stdout, helped
        assert all(len(line) <= SCREEN for line in helped.stdout.splitlines()), helped
    record = answered(program, "run", "--help")
    assert (record["schema"], record["name"], record["group"]) == ("help/1", "trial run", False)
    wrong = trial(program, "rnu", str(here), "--dry-run")
    assert wrong.returncode == USAGE, wrong
    assert wrong.stdout == "", wrong
    assert wrong.stderr.splitlines()[1:] == [
        "  did you mean run?",
        f"  try  trial run {here} --dry-run",
    ], wrong
    stray = trial(program, "report", str(here), "--arm", "x")
    assert stray.returncode == USAGE, stray
    assert "trial report takes no --arm" in stray.stderr, stray
    assert trial(program, "run").returncode == USAGE
    assert trial(program, "--version").stdout.split()[0] == "trial", "the version names the command"


def a_new_folder_is_a_sound_trial(program: str, here: Path) -> None:
    folder = here / "trial"
    made = trial(program, "new", str(folder))
    assert made.returncode == 0, made
    assert made.stdout == f"{folder}\n", made
    checked = answered(program, "check", str(folder))
    assert checked["sound"] is True, checked
    assert checked["stages"] == [
        {"stage": "piece", "wanted": 2, "made": 0, "missing": 2},
        {"stage": "key", "wanted": 3, "made": 0, "missing": 3},
        {"stage": "reading", "wanted": 6, "made": 0, "missing": 6},
    ], checked
    again = trial(program, "new", str(folder))
    assert again.returncode == 1, again
    assert "is already there" in again.stderr, again
    assert trial(program, "check", str(here / "nowhere")).returncode == NOT_FOUND
    # What a run writes holds every piece's text: a new trial keeps it out of git.
    assert (folder / ".gitignore").read_text().endswith("records/\nwork/\n"), "nothing ignored"


def everything_wrong_with_a_folder_is_said_at_once(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
    changed(folder / "items" / "first" / "item.toml", 'from = "', 'form = "')
    changed(folder / "arms" / "alder-high.toml", 'model = "alder"', 'model = "elder"')
    changed(folder / "trial.toml", 'primary = "read-cold"', 'primary = "read-warm"')
    changed(folder / "trial.toml", 'graded_by = "cedar"', "")
    said = trial(program, "check", str(folder))
    assert said.returncode == BAD_INPUT, said
    for problem in (
        "`from` is missing",
        "`form` isn't a key it takes",
        "no model called elder is declared",
        "`primary` names read-warm, which is no measure",
        "a quiz says who merges its key and who grades",
    ):
        assert problem in said.stdout, (problem, said)
    assert "and 4 more" in said.stderr, said
    assert trial(program, "run", str(folder)).returncode == BAD_INPUT
    assert not (folder / "records").exists(), "a dry run wrote records"


def a_rule_is_left_only_with_its_reason(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
    top = folder / "trial.toml"
    whole = top.read_text()
    left = (
        ('readers = ["cedar", "dogwood"]', 'readers = ["cedar", "dogwood"]\norders = 1', "orders"),
        (
            'readers = ["cedar", "dogwood"]',
            'readers = ["cedar", "dogwood"]\nholds = ["ask", "context"]',
            "holds",
        ),
        ('drafted_by = ["alder", "birch"]', 'drafted_by = ["alder"]', "drafted_by"),
        (
            'readers = ["cedar", "dogwood"]',
            'readers = ["alder", "dogwood"]\nown_maker_counts = true',
            "own_maker_counts",
        ),
    )
    for old, new, key in left:
        top.write_text(whole.replace(old, new))
        refused = trial(program, "check", str(folder))
        assert refused.returncode == BAD_INPUT, (key, refused)
        assert f"say why under its [argued] as `{key}`" in refused.stdout, (key, refused)
        table_of = "[measure.argued]\n" + f'{key} = "The trial says why."\n'
        place = (
            "[measure.marks]"
            if 'cedar", "dogwood' in old or 'alder", "dogwood' in new
            else "# A blind panel"
        )
        top.write_text(whole.replace(old, new).replace(place, f"{table_of}\n{place}", 1))
        argued = answered(program, "check", str(folder))["argued"]
        assert isinstance(argued, list), argued
        assert [one["why"] for one in argued] == ["The trial says why."], (key, argued)
    # Readers who are all of an arm's maker can judge none of its pieces, argued or not.
    top.write_text(whole.replace('readers = ["cedar", "dogwood"]', 'readers = ["aspen"]'))
    alone = trial(program, "check", str(folder))
    assert alone.returncode == BAD_INPUT, alone
    assert "every reader is first-maker's" in alone.stdout, alone
    top.write_text(whole.replace('readers = ["cedar", "dogwood"]', 'readers = ["aspen", "birch"]'))
    neither = trial(program, "check", str(folder))
    assert "no reader may decide first-maker against second-maker" in neither.stdout, neither
    # Nor does a model grade whose maker wrote a piece, or an arm ask another model than it says.
    top.write_text(whole.replace('graded_by = "cedar"', 'graded_by = "alder"'))
    graded = trial(program, "check", str(folder))
    assert "grades every answer and its maker wrote a piece" in graded.stdout, graded
    top.write_text(whole)
    with (folder / "arms" / "birch-high.toml").open("a") as arm:
        arm.write('\n[request]\nmodel = "another-1"\n')
    other = trial(program, "check", str(folder))
    assert "`[request]` can't replace what the record says was asked" in other.stdout, other


def a_run_makes_what_is_missing_and_no_more(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        first = trial(program, "run", str(folder))
        assert first.returncode == 0, first
        assert first.stderr.splitlines()[-1].startswith("22 made, 0 set aside, 0 left unmade"), (
            first
        )
        calls = len(models.asked)
        # Two pieces an item, two drafts and a merge, two quiz readings of two calls, four panel.
        assert calls == 2 * (2 + 3 + 2 * 2 + 4), calls
        again = trial(program, "run", str(folder))
        assert again.stderr.splitlines()[-1].startswith("0 made, 0 set aside, 0 left unmade"), again
        assert len(models.asked) == calls
        with (folder / "records" / "run.lock").open("w") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            beside = trial(program, "run", str(folder))
        assert beside.returncode == TRY_AGAIN, beside
        assert "another run is making" in beside.stderr, beside
        # A piece made again is another piece: what was read of the old one counts no more,
        # and is owed again with it. Birch's is read by a quiz's two calls and four panels.
        (folder / "records" / "pieces" / "second" / "birch-high" / "1.json").unlink()
        owed = answered(program, "run", str(folder), "--dry-run")["stages"]
        assert isinstance(owed, list), owed
        assert owed[0]["missing"] == 1, owed
        # Made again alone, it is there and different: its readings were read from another.
        models.says_more = " It says more this time."
        alone = trial(program, "run", str(folder), "--measure", "counts", "--item", "second")
        assert alone.stderr.splitlines()[-1].startswith("1 made"), alone
        owed = answered(program, "run", str(folder), "--dry-run")["stages"]
        assert isinstance(owed, list), owed
        assert owed[0]["missing"] == 0, owed
        assert owed[2] == {"stage": "reading", "wanted": 12, "made": 7, "missing": 5}, owed
        stale = rows(answered(program, "status", str(folder)), "stage")["readings"]
        assert (stale["made"], stale["stale"]) == (7, 5), stale
        report = answered(program, "report", str(folder))
        assert table(report, "read-cold", "marks")["rests_on"] == (
            "4 readings of 1 items, of 2 declared"
        ), "readings of a piece since made again were counted"
        mended = trial(program, "run", str(folder), "--item", "second")
        assert mended.stderr.splitlines()[-1].startswith("5 made"), mended
        assert len(models.asked) == calls + 1 + 2 + 4
        reread = [held for held in models.held_by("dogwood-1") if "more this time" in held]
        assert len(reread) == len(("an order", "its mirror")), "the panel read the old piece"
        dry = answered(program, "run", str(folder), "--dry-run")
        assert dry["stages"] == [
            {"stage": "piece", "wanted": 4, "made": 4, "missing": 0},
            {"stage": "key", "wanted": 6, "made": 6, "missing": 0},
            {"stage": "reading", "wanted": 12, "made": 12, "missing": 0},
        ], dry
        assert trial(program, "run", str(folder), "--arm", "elm").returncode == NOT_FOUND


def a_failed_call_is_set_aside_and_made_by_the_next_run(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        models.broken.add("birch-1")
        first = trial(program, "run", str(folder))
        assert first.returncode == 1, first
        # Birch's two pieces and two drafts fail, so no key is merged and nothing reads them.
        assert "4 made, 4 set aside, 14 left unmade" in first.stderr.splitlines()[-1], first
        said = first.stderr.splitlines()
        assert len(said) == 1 + 4 + 4 + 2, "an opening line, one for each, and the closing one"
        assert said[0] == "22 records to make, 4 calls at once", first
        tried = len(models.held_by("birch-1"))
        assert tried == len(("a try", "again", "and again")) * 4, "a failed call is tried thrice"
        aside = sorted((folder / "records" / "set-aside").rglob("*.json"))
        kinds = [path.name.split(".")[0] for path in aside]
        assert kinds == ["draft", "draft", "1", "1"], aside
        assert "500" in json.loads(aside[0].read_text())["why"], aside[0].read_text()
        counts = rows(table(answered(program, "report", str(folder)), "counts", "counts"), "arm")
        assert (counts["alder-high"]["pieces"], counts["birch-high"]["pieces"]) == (2, 0), counts
        models.broken.clear()
        mended = trial(program, "run", str(folder))
        assert mended.returncode == 0, mended
        assert mended.stderr.splitlines()[-1].startswith("18 made, 0 set aside, 0 left unmade"), (
            mended
        )
        status = rows(answered(program, "status", str(folder)), "stage")
        made = [
            status[stage]["made"]
            for stage in ("calls set aside", "of them, still unmade", "pieces", "readings")
        ]
        assert made == [4, 0, 4, 12], status
        # A key is read from the variable a model's file names: unset, nothing is asked; set,
        # it goes to each maker in the header that maker takes it in.
        shutil.rmtree(folder / "records" / "pieces")
        for name in ("alder", "birch", "dogwood"):
            named = f'id = "{name}-1"'
            changed(folder / "models.toml", named, f'{named}\nkey_env = "TRIAL_TEST_KEY"')
        asked = len(models.asked)
        assert trial(program, "run", str(folder)).returncode == UNAVAILABLE
        assert len(models.asked) == asked, "a model was asked with its key unset"
        os.environ["TRIAL_TEST_KEY"] = "sesame"
        keyed = trial(program, "run", str(folder))
        del os.environ["TRIAL_TEST_KEY"]
        assert keyed.returncode == 0, keyed
        assert models.keys == {
            ("x-api-key", "sesame"),
            ("authorization", "Bearer sesame"),
            ("x-goog-api-key", "sesame"),
        }, models.keys


def dollars_come_from_tokens_with_the_cache_counted_apart(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        assert trial(program, "run", str(folder)).returncode == 0
    call = CALL
    piece = json.loads(
        (folder / "records" / "pieces" / "first" / "alder-high" / "1.json").read_text()
    )
    assert piece["usage"] == {
        "input": FRESH,
        "output": OUTPUT,
        "cache_read": READ,
        "cache_write": WRITTEN,
        "reasoning": 0,
    }, piece
    assert piece["usd"] == round(call, 5), piece
    # Google's API names no cache write, so a call by it is priced without one, and what it
    # thought is priced as output.
    google = call + (THOUGHT * 15.0 - WRITTEN * 3.75) / 1e6
    panel = held_in(
        folder / "records" / "readings" / "read-cold" / "first" / "all.1.dogwood.1.json"
    )
    assert panel["usd"] == round(google, 5), panel
    assert panel["usage"] == {
        "input": FRESH,
        "output": OUTPUT + THOUGHT,
        "cache_read": READ,
        "cache_write": 0,
        "reasoning": THOUGHT,
    }, panel
    status = rows(answered(program, "status", str(folder)), "stage")
    assert round(float(str(status["pieces"]["usd"])), 5) == round(4 * call, 5), status
    # A key is two drafts by the arms' models and a merge by cedar, at cedar's own prices.
    assert round(float(str(status["keys"]["usd"])), 5) == round(4 * call + 2 * CEDAR, 5), status
    # A quiz's reading is two calls by cedar, its answers and their grading; a panel's is one.
    readings = 4 * 2 * CEDAR + 4 * CEDAR + 4 * google
    assert round(float(str(status["readings"]["usd"])), 5) == round(readings, 5), status


def a_reader_is_sent_only_what_its_reader_would_hold(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        top = folder / "trial.toml"
        top.write_text(
            top.read_text() + '\n[[measure]]\nname = "true"\nkind = "truth"\nreaders = ["cedar"]\n'
        )
        assert trial(program, "run", str(folder)).returncode == 0
        context = "snapshots take 410 GB"
        writers = [*models.held_by("alder-1"), *models.held_by("birch-1")]
        assert all(context in held for held in writers), "an arm and a drafter hold the context"
        standard = "Answer the question in your first sentence."
        assert any(standard in held for held in models.held_by("birch-1")), "birch got no standard"
        assert not any(standard in held for held in models.held_by("alder-1")), "alder got it"
        panels = models.held_by("dogwood-1")
        assert (len(panels), len(models.held_by("alder-1"))) == (4, 4), len(panels)
        for held in panels:
            assert context not in held, "a panel's reader holds no context"
            assert standard not in held, "nor what an arm was told"
            assert "THE PERSON WROTE: where are we at overall?" in held
            assert "Written by alder-1" in held, held
            assert "You have no tools here" in held, "a model's own note goes with every call"
        cold = [held for held in models.held_by("cedar-1") if "Check it against" not in held]
        assert not any(context in held for held in cold), "a quiz's reader holds one piece alone"
        checked = [held for held in models.held_by("cedar-1") if "Check it against" in held]
        assert len(checked) == len(("two arms", "of")) * 2, "truth reads each piece once"
        assert all(context in held for held in checked), "truth's reader holds the context"
        drafts = [body for _, held, body in models.asked if "List what they most need" in held]
        marked = [body for body in drafts if "cache_control" in json.dumps(body)]
        # Alder drafts each item's key by Anthropic's shape, which marks what it holds.
        assert len(marked) == len(list((folder / "items").iterdir())), "a draft wasn't cached"
    reading = folder / "records" / "readings" / "read-cold" / "first" / "all.1.cedar.1.json"
    assert json.loads(reading.read_text())["given"]["held"] == ["ask", "pieces"]
    report = answered(program, "report", str(folder))
    tables = report["tables"]
    assert isinstance(tables, list), tables
    kinds = [one["kind"] for one in tables]
    assert kinds.index("truth, read with the context in hand") > kinds.index("readers"), kinds
    wrong = rows(table(report, "true", "truth, read with the context in hand"), "arm")
    assert wrong["birch-high"]["with_a_wrong_claim"] == "2 of 2", wrong
    assert wrong["alder-high"]["with_a_wrong_claim"] == "0 of 2", wrong


def a_pair_needs_both_orders_and_a_reader_of_neither_maker(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        changed(folder / "trial.toml", '["cedar", "dogwood"]', '["cedar", "dogwood", "aspen"]')
        assert trial(program, "run", str(folder)).returncode == 0
        panels = [body for name, _, body in models.asked if name == "aspen-1"]
        # Aspen reads by Anthropic's shape, the one that marks a call for the cache.
        assert (len(panels), [b for b in panels if "cache_control" in json.dumps(b)]) == (4, [])
    readings = folder / "records" / "readings" / "read-cold" / "first"
    orders = [
        list(json.loads((readings / f"all.1.cedar.{take}.json").read_text())["letters"].values())
        for take in (1, 2)
    ]
    assert orders[0] == orders[1][::-1], orders
    report = answered(program, "report", str(folder))
    pair = rows(table(report, "read-cold", "pairs"), "pair")["alder-high against birch-high"]
    # Cedar puts alder first in both orders of both items; dogwood's verdict flips with the
    # order, so it is a tie; aspen is of alder's maker, so it decides nothing here.
    assert (pair["first_wins"], pair["second_wins"], pair["flipped"]) == (2, 0, 2), pair
    assert (pair["share"], pair["items_won"], pair["items_lost"]) == (0.75, 2, 0), pair
    assert [pair["sign_test"]] == [0.5], pair
    # Every item gave the same share, which draws no interval, so nothing rules a split out.
    assert pair["interval"] is None, pair
    assert pair["thin"] == (
        "under 12 items; its interval takes in an even split; "
        "over a fifth of its verdicts flipped with the order"
    ), pair
    marks = rows(table(report, "read-cold", "marks"), "arm")
    # Aspen's marks count for birch's pieces and never for alder's, its own maker's.
    assert (marks["alder-high"]["readings"], marks["birch-high"]["readings"]) == (8, 12), marks
    assert (marks["alder-high"]["overall"], marks["birch-high"]["overall"]) == (8, 5), marks
    assert marks["alder-high"]["answers_first"] == "8 of 8", marks
    assert marks["birch-high"]["lost_the_thread"] == "12 of 12", marks
    readers = rows(table(report, "read-cold", "readers"), "reader")
    assert readers["dogwood"]["first_shown_first"] == "4 of 4", readers
    assert readers["dogwood"]["flipped"] == "2 of 2", readers
    assert "flips with the order" in str(readers["dogwood"]["flags"]), readers
    assert (readers["cedar"]["flipped"], readers["cedar"]["flags"]) == ("0 of 2", ""), readers
    assert readers["aspen"]["own_maker_first"] == "4 of 4", readers
    assert readers["aspen"]["others_put_it_first"] == "6 of 8", readers
    assert [readers["aspen"]["own_maker_lift"]] == [0.25], readers
    # A reader whose mirror reading is gone has met the pair one way round: it decides nothing.
    (readings / "all.1.cedar.2.json").unlink()
    pair = rows(table(answered(program, "report", str(folder)), "read-cold", "pairs"), "pair")[
        "alder-high against birch-high"
    ]
    assert (pair["first_wins"], pair["flipped"], pair["items_tied"]) == (1, 2, 1), pair
    # A rule argued away reaches the figures, and the report says it was.
    changed(
        folder / "trial.toml",
        "[measure.marks]",
        'own_maker_counts = true\n[measure.argued]\nown_maker_counts = "A test."\n[measure.marks]',
    )
    argued = answered(program, "report", str(folder))
    assert "'why': 'A test.'" in str(argued["argued"]), argued
    assert argued["declaration_changed"] is True, argued
    marks = rows(table(argued, "read-cold", "marks"), "arm")
    assert marks["alder-high"]["readings"] == marks["birch-high"]["readings"], marks


def a_real_piece_is_read_where_an_item_has_one(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        first = folder / "items" / "first"
        (first / "real.txt").write_text("The backup failed. REAL words, written at the time.")
        with (first / "item.toml").open("a") as item:
            item.write('\n[real]\npiece = "real.txt"\nmaker = "fifth-maker"\n')
        assert trial(program, "run", str(folder), "--measure", "read-cold").returncode == 0
        shown = [held for held in models.held_by("cedar-1") if "REAL words" in held]
        assert len(shown) == len(("an order", "its mirror")), "the real piece wasn't read"
    marks = rows(table(answered(program, "report", str(folder)), "read-cold", "marks"), "arm")
    # Only the first item has a real piece, so only its four readings showed one.
    assert (marks["real"]["readings"], marks["alder-high"]["readings"]) == (4, 8), marks
    assert marks["real"]["lost_the_thread"] == "4 of 4", marks


def an_answer_cut_off_or_unreadable_is_set_aside(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        models.refusing.add("birch-1")
        models.failing_once.add("alder-1")
        assert trial(program, "run", str(folder)).returncode == 1
        asked = len(models.held_by("birch-1"))
        assert asked == len(("a piece", "a draft")) * 2, "a refused call was sent again"
        models.refusing.clear()
        models.cut_short.add("birch-1")
        assert trial(program, "run", str(folder)).returncode == 1
        aside = folder / "records" / "set-aside"
        cut = max((aside / "pieces" / "first" / "birch-high").iterdir())
        assert "cut off before it ended (max_output_tokens)" in str(held_in(cut)["why"]), cut
        assert "Written by birch-1" in str(held_in(cut)["said"]), "what it said wasn't kept"
        models.cut_short.clear()
        models.rambling.add("cedar-1")
        assert trial(program, "run", str(folder)).returncode == 1
        unread = held_in(max((aside / "keys" / "got-across" / "first").glob("key.*")))
        assert (unread["why"], unread["said"], unread["usd"]) == (
            "its answer isn't a key",
            "That isn't what was asked.",
            round(CEDAR, 5),
        ), unread
        marks = table(answered(program, "report", str(folder)), "read-cold", "marks")
        # Cedar's four readings said nothing readable, so the table rests on dogwood's alone.
        assert marks["rests_on"] == "4 readings of 2 items", marks
        status = rows(answered(program, "status", str(folder)), "stage")
        # Two keys cedar couldn't merge and its four panel readings are what still fails.
        assert status["of them, still unmade"]["made"] == 2 + 4, status
        models.rambling.clear()
        assert trial(program, "run", str(folder)).returncode == 0
        whole = rows(answered(program, "status", str(folder)), "stage")
        assert whole["of them, still unmade"]["made"] == 0, whole
        # A call that failed once and then answered is one record of two tries.
        alders = [
            *(folder / "records" / "pieces").rglob("alder-high/*.json"),
            *(folder / "records" / "keys").rglob("draft.alder.json"),
        ]
        tries = sorted(int(str(held_in(path)["tries"])) for path in alders)
        assert tries == [1, 1, 1, 2], tries
        # Each of the other makers says an answer was cut off in words of its own.
        (folder / "records" / "pieces" / "first" / "alder-high" / "1.json").unlink()
        next((folder / "records" / "readings" / "read-cold" / "second").glob("*dogwood*")).unlink()
        models.cut_short |= {"alder-1", "dogwood-1"}
        assert trial(program, "run", str(folder)).returncode == 1
        cut = max((aside / "pieces" / "first" / "alder-high").iterdir())
        assert "(max_tokens)" in str(held_in(cut)["why"]), cut
        cut = max((aside / "readings" / "read-cold" / "second").glob("*dogwood*"))
        assert "(MAX_TOKENS)" in str(held_in(cut)["why"]), cut


def a_ceiling_of_dollars_stops_a_run_partway(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        for wrong in ("0", "nan", "-3", "much"):
            assert trial(program, "run", str(folder), "--usd-most", wrong).returncode == USAGE
        # Room for one call and part of the next: the four under way end, and no more start.
        ran = answered(program, "run", str(folder), "--usd-most", str(1.5 * CALL))
        assert (ran["stopped_at_ceiling"], ran["set_aside"]) == (True, 0), ran
        assert int(str(ran["left_unmade"])) >= READINGS, ran
        started = len(models.asked)
        assert started <= len(("two to pass it", "and")) + 4, "calls were started past the ceiling"
        assert trial(program, "run", str(folder)).returncode == 0
        assert len(models.asked) == 2 * (2 + 3 + 2 * 2 + 4), "the next run didn't fill the rest"


def an_interval_is_drawn_over_items(program: str, here: Path) -> None:
    assert here.is_dir(), here
    beside = Path(program).resolve().parent / "trial_stats.py"
    spec = importlib.util.spec_from_file_location("trial_stats", beside)
    assert spec is not None, beside
    assert spec.loader is not None, beside
    stats = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(stats)
    mixed = {"a": [1.0, 1.0], "b": [0.0, 1.0], "c": [1.0, 1.0], "d": [0.0, 0.0]}
    low, high = stats.share_interval(mixed, 1)
    assert 0.0 <= low < 5 / 8 < high <= 1.0, (low, high)
    assert stats.share_interval(mixed, 1) == (low, high), "a seed drew two intervals"
    # Ten readings of an item are one look at it: the interval is no narrower for them.
    many = {item: values * 10 for item, values in mixed.items()}
    assert stats.share_interval(many, 1) == (low, high), "readings were drawn, not items"
    # Six items of six is a sweep, not a certainty: the interval over six items says so.
    swept = stats.share_interval({str(item): [1.0, 1.0] for item in range(6)}, 1)
    assert (round(swept[0], 2), swept[1]) == (0.61, 1.0), swept
    assert stats.share_interval({"a": [0.5], "b": [0.5]}, 1) is None, "a point was an interval"
    assert stats.share_interval({"a": [1.0]}, 1) is None, "one item drew an interval"
    assert stats.straddles(None, 0.5), "no interval ruled an even split out"


def an_arm_made_from_another_is_sent_its_piece(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        (folder / "texts" / "edit.txt").write_text("Make this easier to follow; change no fact.")
        (folder / "arms" / "birch-edits.toml").write_text(
            'model = "birch"\neffort = "low"\nfrom = "alder-high"\ninstruction = "texts/edit.txt"\n'
        )
        assert trial(program, "run", str(folder), "--measure", "counts").returncode == 0
        edits = [held for held in models.held_by("birch-1") if "THE DRAFT" in held]
        assert len(edits) == len(list((folder / "items").iterdir())), edits
        assert "Make this easier to follow" in edits[0], edits[0]
        assert "Written by alder-1." in edits[0], edits[0]
        assert "snapshots take 410 GB" not in edits[0], (
            "an editor holds the draft alone unless told"
        )
        told = [
            body for name, held, body in models.asked if name == "birch-1" and "DRAFT" not in held
        ]
        assert told[0]["text"] == {"verbosity": "low"}, "an arm's request settings go as given"
    piece = json.loads(
        (folder / "records" / "pieces" / "first" / "birch-edits" / "1.json").read_text()
    )
    assert piece["text"].endswith("Written by birch-1 edited."), piece
    assert piece["from"]["arm"] == "alder-high", piece
    counts = rows(table(answered(program, "report", str(folder)), "counts", "counts"), "arm")
    alone = float(str(counts["birch-edits"]["usd"]))
    assert float(str(counts["birch-edits"]["usd_with_source"])) == 2 * alone, counts


def a_table_says_what_it_rests_on(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        # A trial part made rests on the items read, and says how many it declares.
        assert trial(program, "run", str(folder), "--item", "first").returncode == 0
        part = table(answered(program, "report", str(folder)), "read-cold", "marks")
        assert part["rests_on"] == "4 readings of 1 items, of 2 declared", part
        assert (part["items"], part["items_read"]) == (2, 1), part
        assert trial(program, "run", str(folder)).returncode == 0
    report = answered(program, "report", str(folder))
    assert report["schema"] == "trial.report/1", report
    notes = report["notes"]
    assert isinstance(notes, list), notes
    assert any("under the 12 a cell wants" in str(one) for one in notes), notes
    got = table(report, "got-across", "what got across")
    assert got["rests_on"] == "8 answers on 2 items", got
    assert got["thin"] == ["under 12 items"], got
    alder = rows(got, "arm")["alder-high"]
    # Both items gave the same share, so drawing them again draws no interval.
    assert (alder["right"], alder["not_said"], alder["right_interval"]) == (0.5, 0.5, None), alder
    marks = table(report, "read-cold", "marks")
    assert marks["rests_on"] == "8 readings of 2 items", marks
    assert rows(marks, "arm")["alder-high"]["overall_interval"] is None, marks
    text = trial(program, "report", str(folder))
    assert text.returncode == 0, text
    assert (
        "read-cold: pairs | scenario status | 8 readings of 2 items | THIN: under 12 items"
        in text.stdout
    )
    assert "ARM         PIECES  WORDS" in text.stdout, text.stdout
    quoted = trial(program, "report", str(folder), "--format", "markdown")
    assert "| arm | answers | right |" in quoted.stdout, quoted.stdout


def the_declaration_is_kept_when_reading_begins(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        assert trial(program, "run", str(folder), "--measure", "counts").returncode == 0
        assert not (folder / "records" / "declared.json").exists(), "pieces alone read nothing"
        assert trial(program, "run", str(folder)).returncode == 0
    declared = json.loads((folder / "records" / "declared.json").read_text())
    assert declared["primary"] == "read-cold", declared
    assert answered(program, "report", str(folder))["declaration_changed"] is False
    changed(folder / "trial.toml", 'primary = "read-cold"', 'primary = "got-across"')
    report = answered(program, "report", str(folder))
    assert report["declaration_changed"] is True, report
    said = trial(program, "report", str(folder))
    assert "the declaration has changed since reading began" in said.stdout, said
    # A text an arm adds is declared with it: in a trial of instructions it is what is tried.
    changed(folder / "trial.toml", 'primary = "got-across"', 'primary = "read-cold"')
    assert answered(program, "report", str(folder))["declaration_changed"] is False
    with (folder / "texts" / "standard.txt").open("a") as text:
        text.write("And one thing more.\n")
    assert answered(program, "report", str(folder))["declaration_changed"] is True


def a_session_works_in_a_fresh_tree_under_its_caps(program: str, here: Path) -> None:
    folder = worked(here)
    # Named from where the caller stands, as a session names it, with the caller's git told
    # of a repository elsewhere and the account ignoring the very file a session changes:
    # none of it reaches a session's tree or what is kept of it.
    (here / "config" / "git").mkdir(parents=True)
    (here / "config" / "git" / "ignore").write_text("answer.txt\n")
    os.environ["GIT_DIR"] = str(here / "elsewhere")
    with contextlib.chdir(here):
        ran = answered(program, "run", "works")
    del os.environ["GIT_DIR"]
    assert (ran["made"], ran["set_aside"], ran["left_unmade"]) == (12, 0, 0), ran
    piece = held_in(folder / "records" / "pieces" / "first" / "alder-works" / "1.json")
    # Two turns at the trial's prices, whatever the session said its turns cost.
    assert (piece["turns"], piece["usd"], piece["model_seconds"]) == (2, 2 * CALL_USD, 3.0), piece
    assert (piece["capped"], piece["tools"]) == (None, {"bash": 1, "edit": 1}), piece
    assert "+42" in str(piece["patch"]), piece
    assert "other.txt" not in str(piece["patch"]), piece
    assert piece["text"] == "The answer is in answer.txt.", piece
    events = (folder / "records" / str(piece["events"])).read_text()
    assert "not an event" in events, events
    stopped = held_in(folder / "records" / "pieces" / "first" / "alder-endless" / "1.json")
    assert (stopped["capped"], stopped["patch"]) == ("turns", ""), stopped
    assert int(str(stopped["turns"])) >= int("3"), stopped
    counted = rows(table(answered(program, "report", str(folder)), "counts", "runs"), "arm")
    assert counted["alder-endless"]["capped"] == "2 of 2", counted
    assert counted["alder-works"]["piped-to-tail"] == 1, counted


def hidden_tests_say_what_a_session_solved_and_broke(program: str, here: Path) -> None:
    folder = worked(here)
    armed(folder, "alder-half", "half", (10, 50.0, 5.0))
    assert trial(program, "run", str(folder)).returncode == 0
    report = answered(program, "report", str(folder))
    scored = rows(table(report, "hidden", "tests"), "arm")
    works, breaks, endless = (
        scored[arm] for arm in ("alder-works", "birch-breaks", "alder-endless")
    )
    assert (works["solved"], works["own_passed"], works["broke"]) == (1.0, "2 of 2", "0 of 2"), (
        works
    )
    assert (breaks["solved"], breaks["own_passed"], breaks["broke"]) == (0.0, "0 of 2", "2 of 2"), (
        breaks
    )
    assert (endless["solved"], endless["capped"]) == (0.0, "2 of 2"), endless
    assert works["usd_a_solved"] == 2 * CALL_USD, works
    # What a solved run costs takes in the runs that solved nothing: two of two turns for one.
    assert scored["alder-half"]["usd_a_solved"] == 4 * CALL_USD, scored
    # A tree goes once its change is kept, and is made again from that to be scored.
    left = list(Path(os.environ["XDG_CACHE_HOME"]).rglob("tree"))
    assert not left, left
    reading = folder / "records" / "readings" / "hidden" / "first" / "alder-works.1.json"
    before = held_in(reading)
    reading.unlink()
    again = answered(program, "run", str(folder))
    assert (again["made"], held_in(reading)["solved"]) == (1, before["solved"]), again
    # A piece made again is scored again: the score of the piece that is gone counts no more.
    (folder / "records" / "pieces" / "first" / "alder-works" / "1.json").unlink()
    again = answered(program, "run", str(folder))
    assert (again["made"], held_in(reading)["solved"]) == (2, before["solved"]), again
    # A run stopped at its cap counts as it stands only where the trial argues for that.
    changed(folder / "scripts" / "score.py", '== "42\\n"', '!= ""')
    shutil.rmtree(folder / "records" / "readings")
    assert trial(program, "run", str(folder)).returncode == 0
    scored = rows(table(answered(program, "report", str(folder)), "hidden", "tests"), "arm")
    assert scored["alder-endless"]["solved"] == 0.0, scored
    assert scored["alder-endless"]["passing_capped"] == "2 of 2", scored
    changed(folder / "trial.toml", 'kind = "tests"', 'kind = "tests"\ncapped_counts = true')
    assert trial(program, "check", str(folder)).returncode == BAD_INPUT
    changed(
        folder / "trial.toml",
        "capped_counts = true",
        'capped_counts = true\n[measure.argued]\ncapped_counts = "The cap is the budget."',
    )
    scored = rows(table(answered(program, "report", str(folder)), "hidden", "tests"), "arm")
    assert scored["alder-endless"]["solved"] == 1.0, scored
    # A change is laid only on the tree its session started from: not on what `prepare`
    # makes today, where that is another tree.
    reading.unlink()
    changed(folder / "scripts" / "prepare.py", "kept", "left")
    assert trial(program, "run", str(folder), "--item", "first").returncode == 1
    moved = put_aside(folder, "readings", "alder-works")
    assert "isn't made as it was when the session worked" in str(moved["why"]), moved


def heavy_work_is_left_unmade_while_the_machine_is_loaded(program: str, here: Path) -> None:
    folder = worked(here)
    changed(folder / "trial.toml", "load_most = 100000.0", "load_most = -1.0")
    ran = trial(program, "run", str(folder), "--json")
    assert ran.returncode == TRY_AGAIN, ran
    said = json.loads(ran.stdout)
    assert (said["made"], said["set_aside"], said["held_back"]) == (0, 0, 6), ran
    assert "left unmade: the one-minute load is" in ran.stderr, ran
    # The run gives up after one wait: only the two that could start at once ever waited.
    assert ran.stderr.count("left unmade:") == len(("one place", "the other")), ran
    assert not (folder / "records" / "set-aside").exists(), "waiting was counted as failing"
    # Two trials take turns: while another holds both places, nothing heavy starts here.
    changed(folder / "trial.toml", "load_most = -1.0", "load_most = 100000.0")
    places = Path(os.environ["XDG_RUNTIME_DIR"], "trial-heavy")
    places.mkdir(exist_ok=True)
    with (places / "place-0").open("w") as one, (places / "place-1").open("w") as other:
        fcntl.flock(one, fcntl.LOCK_EX)
        fcntl.flock(other, fcntl.LOCK_EX)
        beside = trial(program, "run", str(folder))
    assert beside.returncode == TRY_AGAIN, beside
    assert "2 heavy runs are under way on this machine" in beside.stderr, beside


def a_session_that_ends_badly_is_set_aside_and_a_cap_is_kept(program: str, here: Path) -> None:
    folder = worked(here)
    ended = (
        ("errors", "its last turn ended as error"),
        ("crashes", "the session ended with code 3"),
        ("silent", "the session took no turn"),
        ("unpriced", "its turns carried no count of tokens"),
    )
    for effort, why in ended:
        # Two turns are all each takes: one that failed on the turn its cap allows last
        # failed, and is no capped session to keep.
        armed(folder, effort, effort, (2, 50.0, 5.0))
        ran = trial(program, "run", str(folder), "--arm", effort, "--item", "first")
        assert ran.returncode == 1, ran
        assert why in str(put_aside(folder, "pieces", effort)["why"]), (effort, ran)
        # What was declared is kept before the first session starts, whatever becomes of it.
        assert (folder / "records" / "declared.json").is_file(), "a session began undeclared"
    # What one spent before it ended badly is kept with it.
    assert put_aside(folder, "pieces", "crashes")["usd"] == CALL_USD, "its dollars were lost"
    # Each cap stops a session and is kept as what stopped it: one that won't end is ended.
    capped = (
        ("deaf", (1, 50.0, 5.0), "turns"),
        ("slow", (10, 50.0, 0.1), "minutes"),
        ("endless", (100, 0.01, 5.0), "usd"),
    )
    for effort, caps, cap in capped:
        armed(folder, f"capped-{effort}", effort, caps)
        ran = trial(program, "run", str(folder), "--arm", f"capped-{effort}", "--item", "first")
        assert ran.returncode == 0, ran
        piece = held_in(folder / "records" / "pieces" / "first" / f"capped-{effort}" / "1.json")
        assert piece["capped"] == cap, piece
    # A scoring that leaves no score is set aside alone, and the other trees are scored.
    armed(folder, "garbles", "garbles", (10, 50.0, 5.0))
    ran = trial(program, "run", str(folder), "--item", "first")
    assert ran.returncode == 1, ran
    assert "isn't a record" in str(put_aside(folder, "readings", "garbles")["why"]), ran
    scored = folder / "records" / "readings" / "hidden" / "first" / "alder-works.1.json"
    assert held_in(scored)["solved"] is True, ran
    # A session spends unseen until it ends, so one whose cap could pass the ceiling waits.
    over = trial(program, "run", str(folder), "--item", "second", "--usd-most", "1", "--json")
    assert "not started: its cap of $50.00 could pass the ceiling" in over.stderr, over
    assert json.loads(over.stdout)["stopped_at_ceiling"] is True, over
    waits = folder / "records" / "pieces" / "second" / "alder-works" / "1.json"
    assert not waits.exists(), "a session was started that could pass the ceiling"
    # A scoring that doesn't end is ended at its minutes, with all it started, and set aside.
    armed(folder, "stalls", "stalls", (10, 50.0, 5.0))
    changed(folder / "items" / "first" / "item.toml", "minutes = 5.0", "minutes = 0.05")
    late = trial(program, "run", str(folder), "--arm", "stalls", "--item", "first")
    assert late.returncode == 1, late
    assert "it ran past 0.05 minutes" in str(put_aside(folder, "readings", "stalls")["why"]), late
    unscored = folder / "records" / "readings" / "hidden" / "first" / "stalls.1.json"
    assert not unscored.exists(), "a scoring cut off was counted by what it had written"
    # Trees are laid, and so removed, only in a folder that holds nothing but the trial's.
    changed(folder / "trial.toml", "hold_minutes = 0.0", 'hold_minutes = 0.0\nwork = "scripts"')
    stray = trial(program, "run", str(folder), "--arm", "alder-works", "--item", "second")
    assert "holds what no trial laid there" in stray.stderr, stray
    assert (folder / "scripts" / "score.py").is_file(), "a folder of the trial's files was cleared"
    changed(folder / "trial.toml", 'work = "scripts"', "")
    # What a session is scored by lies in the trial's folder, and names a test to pass.
    item = folder / "items" / "first" / "item.toml"
    changed(item, "../../scripts/prepare.py", "../../../prepare.py")
    changed(folder / "scripts" / "expect.json", '"answers"', "")
    unsound = trial(program, "check", str(folder))
    assert unsound.returncode == BAD_INPUT, unsound
    assert "../../../prepare.py lies outside the trial's folder" in unsound.stdout, unsound
    assert "its `expect` holds a list of tests as `fail_to_pass`" in unsound.stdout, unsound


def a_run_told_to_stop_ends_its_sessions(program: str, here: Path) -> None:
    folder = worked(here)
    armed(folder, "slow", "slow", (10, 50.0, 5.0))
    asked = words(program, "run", str(folder), "--arm", "slow", "--item", "first")
    with subprocess.Popen(asked, stderr=subprocess.PIPE, text=True, env=hurried()) as run:
        until = time.monotonic() + 60
        began: list[Path] = []
        while not began and time.monotonic() < until:
            time.sleep(0.05)
            kept = (folder / "records" / "runs").rglob("first/slow/*.events.jsonl")
            began = [path for path in kept if "turn_end" in path.read_text()]
        # Its first turn is read, and then it is told to end as a service is, which is taken
        # as a Ctrl+C at a terminal is.
        time.sleep(0.5)
        run.send_signal(signal.SIGTERM)
        _, said = run.communicate(timeout=60)
    assert run.returncode == INTERRUPTED, said
    aside = put_aside(folder, "pieces", "slow")
    assert "the run was stopped while the session worked" in str(aside["why"]), said
    assert aside["usd"] == CALL_USD, "what the session spent before it was stopped was lost"
    with contextlib.suppress(ProcessLookupError):
        pid = next(Path(os.environ["XDG_CACHE_HOME"]).rglob("slow/1/session/state/pid"))
        os.kill(int(pid.read_text()), 0)
        raise AssertionError(said)


def the_person_picks_blind_and_each_reader_is_held_to_them(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        assert trial(program, "pick", str(folder), "--from", "x").returncode == NOT_FOUND
        assert trial(program, "run", str(folder)).returncode == 0
    out = here / "set"
    exported = trial(program, "export", str(folder), "--into", str(out), "--pairs", "2")
    assert exported.returncode == 0, exported
    # What is laid out names no arm: which one is under which letter stays in the records.
    shown = "".join(path.read_text() for path in sorted(out.iterdir()))
    assert [arm for arm in ("alder-high", "birch-high") if arm in shown] == [], shown
    # It holds the pieces' own text, so the folder keeps itself out of a repository.
    assert (out / ".gitignore").read_text() == "*\n", "the laid set could be committed"
    kept = held_in(folder / "records" / "person" / "read-cold" / "set.json")
    pairs = kept["pairs"]
    assert isinstance(pairs, list), kept
    # Dogwood flips on both items, so both pairs are split ones: one is drawn evenly, one not.
    assert sorted(pair["drawn"] for pair in pairs) == ["evenly", "split"], kept
    # The person picks alder's piece in the first pair and birch's in the second.
    picks = {
        str(pair["number"]): next(
            side
            for side, arm in pair["sides"].items()
            if arm == ("alder-high" if pair["number"] == 1 else "birch-high")
        )
        for pair in pairs
    }
    # The laid list names its measure and set: picks are taken for that set and no other,
    # and for no pair it doesn't hold.
    of = {name: said for name, said in held_in(out / "picks.json").items() if name != "picks"}
    assert of == {"measure": "read-cold", "set": kept["drawn_at"]}, of
    for wrong in ({**of, "picks": {**picks, "7": "A"}}, {**of, "set": "another", "picks": picks}):
        (out / "picks.json").write_text(json.dumps(wrong))
        stray = trial(program, "pick", str(folder), "--from", str(out / "picks.json"))
        assert stray.returncode == BAD_INPUT, stray
    (out / "picks.json").write_text(json.dumps({**of, "picks": picks}))
    picked = answered(program, "pick", str(folder), "--from", str(out / "picks.json"))
    assert (picked["picked"], picked["of"]) == (2, 2), picked
    assert trial(program, "pick", str(folder)).returncode == USAGE, "no terminal to ask at"
    # A report narrowed to another measure draws none of this panel's picks.
    apart = answered(program, "report", str(folder), "--measure", "counts")["tables"]
    assert isinstance(apart, list), apart
    assert [one for one in apart if "the person" in str(one["kind"])] == [], apart
    report = answered(program, "report", str(folder))
    readers = rows(table(report, "read-cold", "the person's picks"), "reader")
    # Cedar put alder first both ways round on both items, so it chose as the person did on
    # one pick of the two; dogwood's verdict flipped on both, which agrees with nobody.
    assert (readers["cedar"]["agreed"], readers["cedar"]["flipped"]) == ("1 of 2", 0), readers
    assert (readers["dogwood"]["agreed"], readers["dogwood"]["flipped"]) == ("0 of 0", 2), readers
    evenly = next(pair["number"] for pair in pairs if pair["drawn"] == "evenly")
    assert readers["cedar"]["evenly"] == ("1 of 1" if evenly == 1 else "0 of 1"), readers
    assert readers["cedar"]["clears"] == "more pairs", readers
    # A coin is held against the evenly drawn pair alone: agreeing on one is a coin's toss.
    assert readers["cedar"]["chance"] == (1 / 2 if evenly == 1 else 1), readers
    chose = rows(table(report, "read-cold", "the person's choice"), "arm")
    assert (chose["alder-high"]["picked"], chose["birch-high"]["picked"]) == ("1 of 2",) * 2, chose
    # A piece made again is another piece: a pick between the old two is no longer counted.
    piece = folder / "records" / "pieces" / str(pairs[0]["item"]) / "alder-high" / "1.json"
    piece.write_text(json.dumps({**held_in(piece), "text": "Another reply altogether."}))
    report = answered(program, "report", str(folder))
    counted = table(report, "read-cold", "the person's picks")
    assert counted["rests_on"] == "1 picks on 1 items, of 2 declared", counted
    # An arm dropped after the picks takes its pairs with it, and the report still answers.
    (folder / "arms" / "birch-high.toml").unlink()
    report = answered(program, "report", str(folder))
    drawn = report["tables"]
    assert isinstance(drawn, list), report
    assert [one for one in drawn if "the person" in str(one["kind"])] == [], drawn


def a_report_says_what_good_enough_costs_and_who_leads(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        # The laid trial says 7 overall by its panel will do; counts judge no piece.
        changed(folder / "trial.toml", 'measure = "read-cold"', 'measure = "counts"')
        unsound = trial(program, "check", str(folder))
        assert unsound.returncode == BAD_INPUT, unsound
        assert "[good_enough] names counts" in unsound.stdout, unsound
        changed(folder / "trial.toml", 'measure = "counts"', 'measure = "read-cold"')
        assert trial(program, "run", str(folder)).returncode == 0
    report = answered(program, "report", str(folder))
    good = rows(table(report, "read-cold", "good enough"), "arm")
    # The readers mark alder's pieces 8 overall and birch's 5, and 7 is what will do.
    assert (good["alder-high"]["good"], good["birch-high"]["good"]) == ("2 of 2", "0 of 2"), good
    assert [good["alder-high"]["usd_a_good"], good["birch-high"]["usd_a_good"]] == [CALL, None]
    led = table(report, "read-cold", "best in each scenario")["rows"]
    assert isinstance(led, list), led
    assert (led[0]["leads"], led[0]["next"], led[0]["sure"]) == (
        "alder-high",
        "birch-high",
        "2 items to 0, p 0.500",
    ), led
    # Two items settle nothing, and the row says why beside who leads.
    assert (led[0]["settled"], led[0]["cheapest"]) == ("no", "alder-high"), led
    assert "under 12 items" in led[0]["because"], led
    # What will do is the trial's own word: asked for 9, alder's 8 no longer does, and a
    # figure off the measure's scale is refused.
    changed(folder / "trial.toml", "at_least = 7", "at_least = 9")
    good = rows(table(answered(program, "report", str(folder)), "read-cold", "good enough"), "arm")
    assert (good["alder-high"]["good"], good["alder-high"]["usd_a_good"]) == ("0 of 2", None), good
    changed(folder / "trial.toml", "at_least = 9", "at_least = 70")
    unsound = trial(program, "check", str(folder))
    assert "`at_least` is 70, and read-cold gives a mark from 1 to 10" in unsound.stdout, unsound


# What a session said that nobody else may read: a sentence, words too long for five to stand
# in forty letters, one word that long by itself, and a line a file would write with escapes.
SAID = "The copy to the second disk ran out of room on both nights."
LONG = "Kubernetes deployment configuration references production credentials"
ADDRESS = "https://example.invalid/sessions/0123456789abcdef?token=sesame"
# An address no part of which, between its marks, is long enough to be a run by itself.
# In two halves, so that no secret scanner takes its last part for a key.
BROKEN = "https://example.invalid/s?session=0123456789&token=" + "sesame-0123456789"
KEY = "sk-live-0123456789abcdefghijklmnopqrstuvwxyzABCD"
QUOTED = 'She said "the résumé of the outage is overdue" twice that week.'


def made_private(program: str, here: Path) -> Path:
    """Lay and run a trial whose first item's context holds what a session said."""
    with Models() as models:
        folder = laid(program, here, models)
        assert trial(program, "run", str(folder)).returncode == 0
    with (folder / "items" / "first" / "context.txt").open("a") as context:
        # The sentence lies across a line's end, as a paragraph that was wrapped holds it.
        broken = SAID.replace(" out ", " out\n")
        context.write(f"\nIt went on for a week. {broken} Nobody saw it.\n{LONG}\n")
        context.write(f"See {ADDRESS}\n{QUOTED}\nTOKEN={KEY}\nAnd {BROKEN}\n")
    return folder


def publishing_lays_no_piece_and_refuses_a_private_line(program: str, here: Path) -> None:
    folder = made_private(program, here)
    # An item is private unless it says otherwise: the first says so, the second doesn't.
    with (folder / "items" / "first" / "item.toml").open("a") as item:
        item.write("private = false\n")
    # What a private item says of itself is private too, so the two can't say the same.
    # It says it in three words, fewer than a run holds, which are searched all the same.
    scaffold = "A made-up session, written for this folder; put a real one in its place."
    changed(folder / "items" / "second" / "item.toml", scaffold, "of somebody else")
    assert trial(program, "publish", str(folder)).returncode == USAGE, "it has to say where"
    out = here / "out"
    dry = answered(program, "publish", str(folder), "--into", str(out), "--dry-run")
    assert (dry["dry_run"], out.exists()) == (True, False), dry
    said = answered(program, "publish", str(folder), "--into", str(out))
    # The report three ways and the declaration, with the one item that isn't private.
    assert said["files"] == [
        "arms/alder-high.toml",
        "arms/birch-high.toml",
        "items/first/item.toml",
        "report.json",
        "report.md",
        "report.txt",
        "trial.toml",
    ], said
    assert sorted(str(p.relative_to(out)) for p in out.rglob("*") if p.is_file()) == said["files"]
    assert json.loads((out / "report.json").read_text())["schema"] == "trial.report/1"
    # A sentence out of the middle of an item's context that reached the question, and so
    # the report, stops it all; and so does a sentence of a piece.
    again = here / "again"
    piece = "The backup failed because the second disk was full."
    private = [(SAID, "items/first/context.txt"), (piece, "records/pieces/")]
    private += [(LONG, "items/first/context.txt"), (ADDRESS, "items/first/context.txt")]
    # Five words copied with another mark at their end, and a key written against a bracket.
    ending = LONG.split(" ", 1)[1] + ","
    private += [(ending, "items/first/context.txt"), (f"({KEY})", "items/first/context.txt")]
    private += [(BROKEN, "items/first/context.txt")]
    # What the second item asks is private too, though its file is never laid.
    theirs = "which of the three disks was it that filled up on the night?"
    asks = 'ask = "where are we at overall?"'
    changed(folder / "items" / "second" / "item.toml", asks, f'ask = "{theirs}"')
    private += [(theirs, "items/second/item.toml")]
    for sentence, where in private:
        changed(folder / "trial.toml", 'question = "', f'question = "{sentence} ')
        refused = trial(program, "publish", str(folder), "--into", str(again))
        assert (refused.returncode, again.exists()) == (1, False), refused
        assert f"report.txt holds a line of {where}" in refused.stderr, refused
        changed(folder / "trial.toml", f"{sentence} ", "")
    # The items that send the person's line out are named, by an older scaffold's word or not.
    named = trial(program, "publish", str(folder), "--into", str(again), "--dry-run")
    assert "1 items say `private = false`" in named.stderr, named
    assert "goes out: first" in named.stderr, named


def a_public_file_is_laid_as_it_is_or_not_at_all(program: str, here: Path) -> None:
    folder = made_private(program, here)
    again = here / "again"
    # A file the trial says holds nothing private goes out with the rest, searched as they
    # are: one that quotes the context is refused like any other.
    named = '"texts/standard.txt", "./raw.dat", "notes.json"'
    changed(folder / "trial.toml", "public = []", f"public = [{named}]")
    # One that isn't text is laid byte for byte, by its name however the path was written.
    raw = b"ends as it was written\r\n\xff\r"
    (folder / "raw.dat").write_bytes(raw)
    (folder / "notes.json").write_text(json.dumps({"note": "nothing of anybody's"}))
    said = answered(program, "publish", str(folder), "--into", str(again))
    assert "'texts/standard.txt'" in str(said["files"]), said
    assert "'raw.dat'" in str(said["files"]), said
    assert (again / "raw.dat").read_bytes() == raw, "a public file is laid as it is"
    # A string is looked for as it reads, where its file writes a quote and an é as escapes.
    (folder / "notes.json").write_text(json.dumps({"note": QUOTED}))
    third = here / "third"
    escaped = trial(program, "publish", str(folder), "--into", str(third))
    assert "notes.json holds a line of items/first/context.txt" in escaped.stderr, escaped
    (folder / "notes.json").write_text("{}")
    with (folder / "texts" / "standard.txt").open("a") as standard:
        standard.write(f"\n{SAID}\n")
    copied = trial(program, "publish", str(folder), "--into", str(third))
    assert "texts/standard.txt holds a line of items/first/context.txt" in copied.stderr, copied
    assert [str(path) for path in here.glob("*third*")] == [], "nothing is laid of it"
    changed(folder / "trial.toml", named, '"texts/standard.txt"')
    # Only a file of the trial's own that isn't a record, the models file or a private
    # item's is named as public, however its path is written.
    named = "texts/standard.txt"
    for behind in ("records/declared.json", "./models.toml", "items/second/context.txt"):
        changed(folder / "trial.toml", named, behind)
        unsound = trial(program, "check", str(folder))
        assert unsound.returncode == BAD_INPUT, unsound
        assert f"`public` names {behind}, which stays behind" in unsound.stdout, unsound
        named = behind
    # A second name for the models file is the models file, and a path that climbs is no file.
    os.link(folder / "models.toml", folder / "copy.toml")
    for behind, why in (("copy.toml", "stays behind"), ("texts/../copy.toml", "is no file")):
        changed(folder / "trial.toml", named, behind)
        unsound = trial(program, "check", str(folder))
        assert f"`public` names {behind}, which {why}" in unsound.stdout, unsound
        named = behind
    changed(folder / "trial.toml", named, "./report.txt")
    (folder / "report.txt").write_text("a stray file of the trial's own\n")
    unsound = trial(program, "check", str(folder))
    assert "`public` names ./report.txt, which publishing lays itself" in unsound.stdout, unsound


def runged(folder: Path) -> None:
    """Give the laid trial's two items a rung each: the first long, the second short."""
    for name, rung in (("first", "long"), ("second", "short")):
        changed(
            folder / "items" / name / "item.toml",
            'scenario = "status"',
            f'scenario = "status"\nrung = "{rung}"',
        )


def an_arm_makes_its_rungs_and_a_group_is_read_where_whole(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        runged(folder)
        birch = folder / "arms" / "birch-high.toml"
        whole = birch.read_text()
        birch.write_text('rungs = ["tall"]\n' + whole)
        refused = trial(program, "check", str(folder))
        assert refused.returncode == BAD_INPUT, refused
        assert "arm birch-high: `rungs` names tall, which is no item's rung" in refused.stdout
        birch.write_text('rungs = ["long"]\n' + whole)
        checked = answered(program, "check", str(folder))
        # Alder's piece of each item and birch's of the long one; each item's key; a quiz's
        # reading of each piece, and the panel's of the long item alone, where both arms are.
        assert checked["stages"] == [
            {"stage": "piece", "wanted": 3, "made": 0, "missing": 3},
            {"stage": "key", "wanted": 6, "made": 0, "missing": 6},
            {"stage": "reading", "wanted": 7, "made": 0, "missing": 7},
        ], checked
        assert "arm alder-high makes short, where no group" in str(checked["notes"]), checked
        said = trial(program, "check", str(folder))
        assert "group: all is alder-high, birch-high, read on long" in said.stdout, said
        assert trial(program, "run", str(folder)).returncode == 0
        unasked = folder / "records" / "pieces" / "second" / "birch-high"
        assert not unasked.exists(), "an arm made a piece on a rung it doesn't name"
        report = answered(program, "report", str(folder))
        tables = report["tables"]
        assert isinstance(tables, list), tables
        assert [one["kind"] for one in tables if one["rung"] == "short"] == [], tables
        assert table(report, "read-cold", "marks")["rung"] == "long", report
        # A measure reads the rungs it names, and keys are made for those alone.
        changed(
            folder / "trial.toml", 'merged_by = "cedar"', 'merged_by = "cedar"\nrungs = ["tall"]'
        )
        refused = trial(program, "check", str(folder))
        assert "measure got-across: `rungs` names tall" in refused.stdout, refused
        changed(folder / "trial.toml", 'rungs = ["tall"]', 'rungs = ["long"]')
        owed = answered(program, "run", str(folder), "--dry-run")["stages"]
        assert isinstance(owed, list), owed
        assert (owed[1]["wanted"], owed[2]["wanted"]) == (3, 6), owed
        # A panel reads the rungs it names too, and nothing is said of it where it reads none.
        birch.write_text(whole)
        changed(folder / "trial.toml", 'effort = "medium"', 'effort = "medium"\nrungs = ["long"]')
        assert trial(program, "run", str(folder)).returncode == 0
    report = answered(program, "report", str(folder))
    tables = report["tables"]
    assert isinstance(tables, list), tables
    short = [(one["measure"], one["kind"]) for one in tables if one["rung"] == "short"]
    assert ("counts", "counts") in short, short
    assert [measure for measure, _ in short if measure == "read-cold"] == [], short
    led = table(report, "read-cold", "best in each scenario")["rows"]
    assert isinstance(led, list), led
    assert len(led) == 1, led
    alone = answered(program, "report", str(folder), "--rung", "short")["tables"]
    assert isinstance(alone, list), alone
    kinds = {one["kind"] for one in alone}
    assert not kinds & {"good enough", "best in each scenario", "marks"}, kinds


def groups_named_by_the_trial_let_an_arm_stand_in_several(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        aspen = folder / "arms" / "aspen-high.toml"
        aspen.write_text('model = "aspen"\neffort = "high"\n')
        top = folder / "trial.toml"
        whole = top.read_text()
        makers = '\n[groups]\nmakers = ["alder-high", "birch-high"]\n'
        top.write_text(whole + makers)
        alone = trial(program, "check", str(folder))
        assert alone.returncode == BAD_INPUT, alone
        assert "arm aspen-high: it stands in no group" in alone.stdout, alone
        top.write_text(whole + makers + 'kin = ["alder-high", "aspen-high", "elm-high"]\n')
        stray = trial(program, "check", str(folder))
        assert "kin names elm-high, which is no arm" in stray.stdout, stray
        top.write_text(whole + makers + 'kin = ["alder-high", "alder-high", "aspen-high"]\n')
        doubled = trial(program, "check", str(folder))
        assert "kin names an arm twice" in doubled.stdout, doubled
        top.write_text(whole + makers + 'kin = ["alder-high", "aspen-high"]\n')
        aspen.write_text('model = "aspen"\neffort = "high"\ngroup = "kin"\n')
        twice = trial(program, "check", str(folder))
        assert "arm aspen-high: `group` is left out where" in twice.stdout, twice
        aspen.write_text('model = "aspen"\neffort = "high"\n')
        # One group's run makes what its tables rest on: its two arms' pieces, the keys, a
        # quiz's reading of each of those pieces and its own panel's, and nothing of birch's.
        dry = answered(program, "run", str(folder), "--group", "kin", "--dry-run")
        assert dry["stages"] == [
            {"stage": "piece", "wanted": 4, "made": 0, "missing": 4},
            {"stage": "key", "wanted": 6, "made": 0, "missing": 6},
            {"stage": "reading", "wanted": 12, "made": 0, "missing": 12},
        ], dry
        assert trial(program, "run", str(folder), "--group", "kin").returncode == 0
        outside = folder / "records" / "pieces" / "first" / "birch-high"
        assert not outside.exists(), "a run of one group made a piece of an arm outside it"
        assert trial(program, "run", str(folder), "--group", "elm").returncode == NOT_FOUND
        assert trial(program, "run", str(folder)).returncode == 0
    report = answered(program, "report", str(folder))
    tables = report["tables"]
    assert isinstance(tables, list), tables
    marked = {one["group"]: rows(one, "arm") for one in tables if one["kind"] == "marks"}
    assert sorted(marked) == ["kin", "makers"], marked
    assert "alder-high" in marked["kin"], marked
    assert "alder-high" in marked["makers"], marked
    one = answered(program, "report", str(folder), "--group", "kin", "--measure", "read-cold")
    drawn = one["tables"]
    assert isinstance(drawn, list), one
    assert {table["group"] for table in drawn} == {"kin", None}, drawn
    assert {table["measure"] for table in drawn} == {"read-cold", None}, drawn


def a_blind_set_keeps_to_the_group_it_was_drawn_from(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        (folder / "arms" / "aspen-high.toml").write_text('model = "aspen"\neffort = "high"\n')
        top = folder / "trial.toml"
        whole = top.read_text() + '\n[groups]\nmakers = ["alder-high", "birch-high"]\n'
        kin = 'kin = ["alder-high", "aspen-high"]\n'
        top.write_text(whole + kin)
        assert trial(program, "run", str(folder)).returncode == 0
    # Two pieces that stand side by side in two groups are one pair of a blind set.
    top.write_text(whole + kin + 'again = ["birch-high", "alder-high"]\n')

    def exported(into: str, *named: str) -> subprocess.CompletedProcess[str]:
        return trial(program, "export", str(folder), "--into", str(here / into), *named)

    assert exported("every", "--pairs", "99").returncode == 0
    kept = folder / "records" / "person" / "read-cold" / "set.json"
    pairs = held_in(kept)["pairs"]
    assert isinstance(pairs, list), pairs
    shown = [f"{pair['item']} {pair['repeat']} {sorted(pair['sides'].values())}" for pair in pairs]
    assert len(shown) == len(set(shown)), shown
    # A pick counts in every group that reads its pair, and in no other.
    given = here / "every" / "picks.json"
    picks = {str(pair["number"]): "A" for pair in pairs}
    given.write_text(json.dumps({**held_in(given), "picks": picks}))

    def counted(*named: str) -> tuple[str, object]:
        report = answered(program, "report", str(folder), *named)
        drawn = table(report, "read-cold", "the person's picks")
        return str(drawn["rests_on"]).split(",")[0], rows(drawn, "reader")["cedar"]["pairs"]

    assert answered(program, "pick", str(folder), "--from", str(given))["picked"] == len(pairs)
    assert counted() == ("4 picks on 2 items", 4), counted()
    assert counted("--group", "kin") == ("2 picks on 2 items", 2), counted("--group", "kin")
    # A reader is held to the readings of the group named: this one was never read.
    assert counted("--group", "again") == ("2 picks on 2 items", 0), counted("--group", "again")
    # Picks kept of another set than the one drawn are moved aside, never written over.
    earlier = {**held_in(kept.with_name("picks.json")), "set": "an earlier set"}
    kept.with_name("picks.json").write_text(json.dumps(earlier))
    assert trial(program, "pick", str(folder), "--from", str(given)).returncode == 0
    aside = [held_in(path)["set"] for path in kept.parent.glob("picks.*.json")]
    assert aside == ["an earlier set"], aside
    kept.unlink()
    top.write_text(whole + kin)
    # A set drawn from one group holds that group's pairs, and is the set laid from then on:
    # asked for from another group it is refused, never laid again as if it were that.
    assert exported("kin", "--group", "kin", "--pairs", "9").returncode == 0
    drawn_from = held_in(kept)
    pairs = drawn_from["pairs"]
    assert isinstance(pairs, list), pairs
    assert {pair["group"] for pair in pairs} == {"kin"}, pairs
    assert drawn_from["drawn_from"] == {"group": "kin", "rung": "", "arms": []}, drawn_from
    other = exported("makers", "--group", "makers")
    assert (other.returncode, "was drawn from something else" in other.stderr) == (1, True), other
    # Laid again with nothing named, it says what it was drawn from.
    same = exported("same")
    assert (same.returncode, "drawn from group kin" in same.stderr) == (0, True), same
    # The arms a set is drawn from are the same arms in whatever order they are typed.
    kept.unlink()
    assert exported("two", "--arms", "birch-high,alder-high").returncode == 0
    assert exported("turned", "--arms", "alder-high,birch-high").returncode == 0
    for name, said in (("--group", "elm"), ("--arms", "elm-high")):
        assert exported("none", name, said).returncode == NOT_FOUND, name


def an_item_cut_from_another_is_a_rung_of_its_own(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        models.says_more = "\n\nIt goes on in a second paragraph."
        item = folder / "items" / "second" / "item.toml"
        cut = 'rung = "opening"\ncut_from = "first"\ncut = "first-paragraph"'
        changed(item, 'scenario = "status"', f'scenario = "status"\n{cut}')
        for wrong, why in (
            ('cut_from = "third"', "it is cut from third, which is no item"),
            ('cut_from = "second"', "or is itself cut from one"),
        ):
            changed(item, 'cut_from = "first"', wrong)
            refused = trial(program, "check", str(folder))
            assert (refused.returncode, why in refused.stdout) == (BAD_INPUT, True), refused
            changed(item, wrong, 'cut_from = "first"')
        # A cut read beside whole pieces of its own rung would be tabled with them.
        changed(item, 'rung = "opening"\n', "")
        refused = trial(program, "check", str(folder))
        assert "a cut item is read as a rung of its own" in refused.stdout, refused
        changed(item, 'cut_from = "first"', 'rung = "opening"\ncut_from = "first"')
        assert trial(program, "run", str(folder)).returncode == 0
        whole = held_in(folder / "records" / "pieces" / "first" / "alder-high" / "1.json")
        opening = held_in(folder / "records" / "pieces" / "second" / "alder-high" / "1.json")
        assert str(whole["text"]).endswith("second paragraph."), whole
        assert opening["text"] == str(whole["text"]).split("\n\n")[0], opening
        assert opening["cut"] == {"from": "first", "as": "first-paragraph"}, opening
        # No model was asked for it, so it cost nothing; what it was cut from cost stands by.
        from_ = opening["from"]
        assert isinstance(from_, dict), opening
        assert (opening["usd"], from_["usd"], from_["item"]) == (0.0, whole["usd"], "first"), (
            opening
        )
        written = [held for held in models.held_by("alder-1") if "List what" not in held]
        assert len(written) == 1, "a model was asked for a piece that is cut from another"
        cut_read = [held for held in models.held_by("dogwood-1") if "second paragraph" not in held]
        assert len(cut_read) == len(("an order", "its mirror")), "the cut wasn't what was read"
    narrowed = answered(program, "report", str(folder), "--rung", "opening")
    alder = rows(table(narrowed, "counts", "counts"), "arm")["alder-high"]
    assert (alder["usd"], alder["usd_with_source"]) == (0.0, whole["usd"]), alder
    # A piece cut from one since made again is owed again with it.
    (folder / "records" / "pieces" / "first" / "alder-high" / "1.json").unlink()
    owed = answered(program, "run", str(folder), "--dry-run")["stages"]
    assert isinstance(owed, list), owed
    assert owed[0]["missing"] == len(("the piece", "its cut")), owed


def a_next_turn_is_put_to_the_call_that_wrote_the_piece(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        mend = "Read your draft as they will, and write it again with those places mended."
        (folder / "texts" / "again.txt").write_text(mend + "\n")
        asked = "[The harness asks, no person wrote this] Set the three pinned lines."
        changed(
            folder / "items" / "second" / "item.toml",
            'ask = "where are we at overall?"',
            f'ask = "{asked}"',
        )
        for name in ("alder", "birch"):
            (folder / "arms" / f"{name}-again.toml").write_text(
                f'model = "{name}"\neffort = "high"\nfrom = "{name}-high"\n'
                'instruction = "texts/again.txt"\nnext_turn = true\n'
            )
        assert trial(program, "run", str(folder), "--measure", "counts").returncode == 0
        again = [body for _, held, body in models.asked if mend in held]
        anthropic = next(body for body in again if "messages" in body)
        turns = anthropic["messages"]
        assert isinstance(turns, list), anthropic
        assert [turn["role"] for turn in turns] == ["user", "assistant", "user"], turns
        assert turns[1]["content"].endswith("Written by alder-1."), turns
        assert turns[2]["content"] == mend, turns
        assert "snapshots take 410 GB" in json.dumps(anthropic["system"]), "it holds no context"
        openai = next(body for body in again if "input" in body and "three pinned" not in str(body))
        turns = openai["input"]
        assert isinstance(turns, list), openai
        assert [turn["role"] for turn in turns] == ["developer", "user", "assistant", "user"]
        # It was sent what its source was: birch's standard before the person's line.
        assert "Answer the question in your first sentence." in turns[1]["content"], turns
        assert turns[1]["content"].endswith("[The person writes]\nwhere are we at overall?"), turns
        # An ask that says who speaks is sent as it stands, not headed as the person's.
        harness = [held for held in models.held_by("birch-1") if asked in held]
        assert harness, "birch was never sent the harness's ask"
        assert not any("[The person writes]" in held for held in harness), harness
    piece = held_in(folder / "records" / "pieces" / "first" / "alder-again" / "1.json")
    given, from_ = piece["given"], piece["from"]
    assert isinstance(given, dict), piece
    assert isinstance(from_, dict), piece
    assert (given["turns"], from_["arm"]) == (2, "alder-high"), piece
    # The same call a turn on reads what came before from the cache, and is priced warm so.
    counts = rows(table(answered(program, "report", str(folder)), "counts", "counts"), "arm")
    assert counts["alder-again"]["usd_warm"] == counts["alder-high"]["usd_warm"], counts
    arm = folder / "arms" / "alder-again.toml"
    changed(arm, 'model = "alder"', 'model = "birch"')
    other = trial(program, "check", str(folder))
    assert "a next turn is the same call's as alder-high's" in other.stdout, other
    changed(arm, 'model = "birch"', 'model = "alder"\nask_add = ["texts/standard.txt"]')
    added = trial(program, "check", str(folder))
    assert "`next_turn` is of an arm made `from` another" in added.stdout, added


def a_piece_is_priced_as_a_warm_turn_too(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        (folder / "texts" / "edit.txt").write_text("Make this easier to follow; change no fact.")
        (folder / "arms" / "birch-edits.toml").write_text(
            'model = "birch"\neffort = "low"\nfrom = "alder-high"\ninstruction = "texts/edit.txt"\n'
        )
        assert trial(program, "run", str(folder), "--measure", "counts").returncode == 0
    counts = rows(table(answered(program, "report", str(folder)), "counts", "counts"), "arm")
    sent = FRESH + READ + WRITTEN
    # An arm that holds the context is priced as if all it was sent were read from the
    # cache; one that holds only another's draft has no cache to read.
    warm = (sent * PRICES[2] + OUTPUT * PRICES[1]) / 1e6
    fresh = (sent * PRICES[0] + OUTPUT * PRICES[1]) / 1e6
    assert round(float(str(counts["alder-high"]["usd_warm"])), 6) == round(warm, 6), counts
    assert round(float(str(counts["birch-edits"]["usd_warm"])), 6) == round(fresh, 6), counts
    both = float(str(counts["birch-edits"]["usd_warm_with_source"]))
    assert round(both, 6) == round(fresh + warm, 6), counts


def a_panel_tables_the_marks_of_the_readers_it_names(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        readers = 'readers = ["cedar", "dogwood"]'
        changed(folder / "trial.toml", readers, f'{readers}\nmarks_by = ["alder"]')
        refused = trial(program, "check", str(folder))
        assert refused.returncode == BAD_INPUT, refused
        assert "`marks_by` names readers of the measure's own" in refused.stdout, refused
        changed(folder / "trial.toml", 'marks_by = ["alder"]', 'marks_by = ["cedar"]')
        # Dogwood marks every piece three lower, so a table that held its marks would show it.
        models.harsh = {"dogwood"}
        assert trial(program, "run", str(folder), "--measure", "read-cold").returncode == 0
    report = answered(program, "report", str(folder))
    marks = table(report, "read-cold", "marks")
    # Every reading is one the table rests on; each arm's marks are cedar's alone.
    assert marks["rests_on"] == "8 readings of 2 items", marks
    alder = rows(marks, "arm")["alder-high"]
    assert (alder["readings"], alder["overall"]) == (len(("two items", "two orders")) * 2, 8.0)
    # What is good enough is judged by the same readers: with dogwood's, alder's 6.5 isn't.
    good = rows(table(report, "read-cold", "good enough"), "arm")
    assert good["alder-high"]["good"] == "2 of 2", good
    # Its pairs are still every reader's: dogwood's verdicts are there, flipped.
    pair = rows(table(report, "read-cold", "pairs"), "pair")["alder-high against birch-high"]
    assert (pair["first_wins"], pair["flipped"]) == (2, 2), pair
    # Only a panel tables marks; and the named readers have to be able to mark every piece.
    changed(
        folder / "trial.toml", 'graded_by = "cedar"', 'graded_by = "cedar"\nmarks_by = ["cedar"]'
    )
    stray = trial(program, "check", str(folder))
    assert "only a panel says whose marks are tabled" in stray.stdout, stray
    changed(
        folder / "trial.toml", 'graded_by = "cedar"\nmarks_by = ["cedar"]', 'graded_by = "cedar"'
    )
    (folder / "arms" / "cedar-high.toml").write_text('model = "cedar"\neffort = "high"\n')
    changed(folder / "trial.toml", 'graded_by = "cedar"', 'graded_by = "dogwood"')
    unmarked = trial(program, "check", str(folder))
    assert "every reader named in `marks_by` is third-maker's" in unmarked.stdout, unmarked


PATCHES = """
[[measure]]
name = "patches"
kind = "panel"
reads = "patch"
readers = ["cedar"]
reader_is = "You review a change before it is merged."

[measure.marks]
flow = "it does what was asked and nothing else."
easy = "it fits the code around it."
"""


def a_panel_reads_the_change_a_session_left(program: str, here: Path) -> None:
    folder = worked(here)
    with Models() as models:
        with (folder / "models.toml").open("a") as held:
            held.write(
                MODELS.format(
                    name="cedar",
                    maker="third-maker",
                    api="openai-responses",
                    port=models.server_port,
                    path=SHAPES["openai-responses"],
                    note="",
                    fresh=PRICES[0],
                    output=PRICES[1],
                    read=PRICES[2],
                    written=PRICES[3],
                )
            )
        with (folder / "trial.toml").open("a") as top:
            top.write(PATCHES)
        for name in ("first", "second"):
            # The change as it was really made is a file of the item's, read as it lies.
            (folder / "items" / name / "real.diff").write_text("+as it was merged\n")
            with (folder / "items" / name / "item.toml").open("a") as item:
                item.write('\n[real]\npiece = "real.diff"\nmaker = "fifth-maker"\n')
        assert trial(program, "run", str(folder)).returncode == 0
        read = models.held_by("cedar-1")
        # Each item's changes side by side with the real one, in an order and its mirror.
        assert len(read) == len(("first", "second")) * 2, read
        assert all("+42" in held for held in read), "the panel wasn't sent the change"
        assert all("+as it was merged" in held for held in read), "nor the real change"
        assert not any("The answer is in answer.txt." in held for held in read), (
            "the panel was sent what the session said, not what it changed"
        )
    marks = rows(table(answered(program, "report", str(folder)), "patches", "marks"), "arm")
    assert (marks["alder-works"]["readings"], marks["real"]["readings"]) == (len(read),) * 2, marks
    # An arm that is one call leaves no change for such a panel to read.
    (folder / "arms" / "alder-says.toml").write_text('model = "alder"\neffort = "high"\n')
    refused = trial(program, "check", str(folder))
    assert refused.returncode == BAD_INPUT, refused
    assert "arm alder-says is no session, which leaves none" in refused.stdout, refused


def a_blind_set_is_drawn_from_what_is_named(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        runged(folder)
        (folder / "arms" / "aspen-high.toml").write_text('model = "aspen"\neffort = "high"\n')
        assert trial(program, "run", str(folder)).returncode == 0
    out = here / "set"
    narrowed = ("--rung", "long", "--arms", "alder-high,aspen-high", "--pairs", "5")
    unknown = trial(program, "export", str(folder), "--into", str(out), "--rung", "tall")
    assert unknown.returncode == NOT_FOUND, unknown
    assert "the trial has no rung called tall" in unknown.stderr, unknown
    assert trial(program, "export", str(folder), "--into", str(out), *narrowed).returncode == 0
    kept = held_in(folder / "records" / "person" / "read-cold" / "set.json")
    pairs = kept["pairs"]
    assert isinstance(pairs, list), kept
    # Of the long item alone there is one pair of those two arms, however many were asked for.
    assert [(pair["item"], sorted(pair["sides"].values())) for pair in pairs] == [
        ("first", ["alder-high", "aspen-high"])
    ], pairs
    assert kept["drawn_from"] == {
        "group": "",
        "rung": "long",
        "arms": ["alder-high", "aspen-high"],
    }, kept
    one = answered(program, "report", str(folder), "--rung", "long")
    drawn = one["tables"]
    assert isinstance(drawn, list), one
    assert {table["rung"] for table in drawn} == {"long", None}, drawn


def records_laid_by_another_program_are_adopted(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        # The cut item sorts before the one it is cut from, and one arm is made from another:
        # a record can then lie before the one it rests on, however they are walked.
        cut = 'rung = "opening"\ncut_from = "second"\ncut = "first-paragraph"'
        changed(
            folder / "items" / "first" / "item.toml",
            'scenario = "status"',
            f'scenario = "status"\n{cut}',
        )
        (folder / "texts" / "edit.txt").write_text("Make this easier to follow; change no fact.")
        (folder / "arms" / "alder-edits.toml").write_text(
            'model = "alder"\neffort = "high"\nfrom = "birch-high"\ninstruction = "texts/edit.txt"'
        )
        assert trial(program, "run", str(folder)).returncode == 0
        calls = len(models.asked)
        # As an importer lays them: each record where the trial wants it, none saying what it
        # was read from, and no piece that is cut from another.
        laid_by_it = [
            path
            for kind in ("pieces", "keys", "readings")
            for path in sorted((folder / "records" / kind).rglob("*.json"))
        ]
        for path in laid_by_it:
            held = held_in(path)
            del held["read"]
            marks = held.get("marks")
            for marked in marks.values() if isinstance(marks, dict) else ():
                # Nor was any reader of it asked where it lost the thread or what went unsaid.
                if isinstance(marked, dict):
                    del marked["lost_at"], marked["unexplained"]
            path.write_text(json.dumps(held))
        shutil.rmtree(folder / "records" / "pieces" / "first")
        # One reading says it was read from a piece that is no longer the one there.
        stale = folder / "records" / "readings" / "got-across" / "first" / "alder-high.1.cedar.json"
        stale.write_text(
            json.dumps({**held_in(stale), "read": {"pieces/first/alder-high/1.json": "0"}})
        )
        owed = answered(program, "run", str(folder), "--dry-run")["stages"]
        assert isinstance(owed, list), owed
        # What rests on nothing stands as it lies: two pieces and four drafts of a key.
        assert [stage["made"] for stage in owed] == [2, 4, 0], owed
        # A run now would pay again for each and write over it, so it is refused: narrowed
        # to readings of pieces that adopt would cut, which aren't there yet, as well.
        for narrowed in ((), ("--item", "first", "--measure", "read-cold")):
            refused = trial(program, "run", str(folder), *narrowed)
            assert (refused.returncode, "trial adopt" in refused.stderr) == (1, True), refused
        assert len(models.asked) == calls, "a run before adopting asked a model"
        told = answered(program, "adopt", str(folder))
        # The piece made from another's, two keys and thirteen readings are told what they
        # rest on; the three pieces cut from another's are made, one of them from that piece,
        # which no single walk reaches; the stale reading is left as it is.
        assert (told["adopted"], told["cut"], told["waiting"]) == (16, 3, 0), told
        assert len(models.asked) == calls, "adopting asked a model"
        owed = answered(program, "run", str(folder), "--dry-run")["stages"]
        assert isinstance(owed, list), owed
        assert [stage["missing"] for stage in owed] == [0, 0, 1], owed
        key = folder / "records" / "keys" / "got-across" / "first" / "key.json"
        assert "adopted" in held_in(key), "an adopted record doesn't say it was"
        again = answered(program, "adopt", str(folder))
        assert (again["adopted"], again["cut"]) == (0, 0), again
        opening = answered(program, "report", str(folder), "--rung", "opening")
        marks = table(opening, "read-cold", "marks")
        assert marks["rests_on"] == "4 readings of 1 items", marks
        alder = rows(marks, "arm")["alder-high"]
        # What no reading was asked for is left unsaid, not counted as none.
        assert (alder["lost_the_thread"], alder["unexplained"]) == (None, None), alder
        # A reading laid whose piece never was is nothing adopt can take, so no run is
        # refused for it: the run makes the piece, and the reading again from that.
        lone = min((folder / "records" / "readings").rglob("second/alder-edits.1.*.json"))
        lone.write_text(json.dumps({k: v for k, v in held_in(lone).items() if k != "read"}))
        (folder / "records" / "pieces" / "second" / "alder-edits" / "1.json").unlink()
        assert answered(program, "adopt", str(folder))["waiting"] == 1, "none was left waiting"
        made = trial(program, "run", str(folder))
        assert made.returncode == 0, made
        assert "rest on records that were never brought in" in made.stderr, made.stderr
        assert "read" in held_in(lone), "the reading wasn't made again"
        # What was brought in is kept apart, where adopt can't take it for the new piece's.
        aside = folder / "records" / "set-aside" / lone.parent.relative_to(folder / "records")
        assert list(aside.glob(f"{lone.stem}.*.json")), "the reading brought in wasn't kept"


def unlaid(folder: str, names: list[str]) -> set[str]:
    """Name what a lay script laid in a checkout, which a build's copy of it never holds."""
    laid = {"records", "work", "standard.txt", "guards", "merged.diff", "expect.json"}
    return {name for name in names if name in laid or (name, Path(folder).name) == SPEECH_ITEMS}


Ran = subprocess.CompletedProcess[str]


def kept_trials(here: Path) -> tuple[Path, Path, Callable[..., Ran]]:
    """Copy the kept trials, giving the copy, where its material is looked for, and a runner.

    They lie beside the command in a checkout; a build names where it copied them. A lay
    script writes beside itself, so each is run in a copy of the folder.
    """
    source = Path(os.environ.get("TRIAL_KEPT") or Path(__file__).resolve().parent.parent / "kept")
    kept = here / "kept"
    shutil.copytree(source, kept, symlinks=True, ignore=unlaid)
    for path in (kept, *kept.rglob("*")):
        if not path.is_symlink():
            # A build's copy can't be written to; whether a file may be run is kept as it
            # was committed, which `trial check` then reads.
            path.chmod(path.stat().st_mode | (0o700 if path.is_dir() else 0o200))
    data = here / "data"
    env = {**os.environ, "TRIAL_KEPT_DATA": str(data), "PYTHONDONTWRITEBYTECODE": "1"}

    def ran(*words: str) -> Ran:
        return subprocess.run(
            list(words),
            capture_output=True,
            text=True,
            check=False,
            env=env,
            timeout=PATIENCE_SECONDS,
        )

    return kept, data, ran


def a_kept_trial_says_what_this_machine_lacks(_program: str, here: Path) -> None:
    kept, data, ran = kept_trials(here)
    lacking, misused = 66, 64
    # A machine that holds nothing is told each thing missing, and nothing is laid.
    for name, script, names in (
        ("speech", "lay_speech.py", ("as sessions.toml", "as standard.txt", "as guards/rules.md")),
        ("code", "scripts/lay_code.py", ("h1: its repository at", "lay_code.py --fetch")),
    ):
        before = sorted(str(path) for path in (kept / name).rglob("*"))
        said = ran(sys.executable, str(kept / name / script))
        assert said.returncode == lacking, said
        assert str(data / name) in said.stdout, said.stdout
        assert [line for line in names if line not in said.stdout] == [], said.stdout
        assert "Nothing was laid" in said.stdout, said.stdout
        assert before == sorted(str(path) for path in (kept / name).rglob("*")), "it laid"
    # A session of the code trial is dressed by the machine; one with no dress starts none.
    started = ran("bash", str(kept / "code" / "scripts" / "start"), str(here), str(here / "p"))
    assert started.returncode == lacking, started
    assert "dress" in started.stderr, started.stderr
    # What brought a first run in says how it is run when handed no folder that run left.
    for script in ("import_ladder.py", "import_rig.py"):
        said = ran(sys.executable, str(kept / "first-run" / script), str(here))
        assert said.returncode == misused, said
        assert f"{script} " in said.stdout, said.stdout


def a_kept_trial_laid_from_what_a_machine_holds_is_sound(program: str, here: Path) -> None:
    kept, data, ran = kept_trials(here)
    speech = (sys.executable, str(kept / "speech" / "lay_speech.py"))
    # One session held under another standard than the one named by its hash: nothing is laid.
    held = data / "speech"
    (held / "sessions").mkdir(parents=True)
    (held / "sessions" / "0a0a-0b0b.txt").write_text("### USER\nwhere is the backup at?\n")
    (held / "standard.txt").write_text("Answer first.\n")
    named = '[sessions]\n"0a0a-0b0b" = "a backup"\n'
    (held / "sessions.toml").write_text(f'standard_sha256 = "{"0" * 64}"\n{named}')
    other = ran(*speech)
    assert (other.returncode, "standard.txt is another text" in other.stdout) == (NOT_FOUND, True)
    assert "the session 0a0a-0b0b" not in other.stdout, other.stdout
    # Holding all it names, the trial is laid, closed to other accounts, and reads as sound.
    sha = hashlib.sha256((held / "standard.txt").read_bytes()).hexdigest()
    (held / "sessions.toml").write_text(f'standard_sha256 = "{sha}"\n{named}')
    (held / "guards").mkdir()
    for arm in (kept / "speech" / "arms").glob("*.toml"):
        for guard in re.findall(r"texts/guards/([a-z0-9]+\.md)", arm.read_text()):
            (held / "guards" / guard).write_text("Say it plainly.\n")
    done = ran(*speech)
    assert (done.returncode, "Laid 8 items of 1 sessions" in done.stdout) == (0, True), done
    assert stat.S_IMODE(held.stat().st_mode) == stat.S_IRWXU, "another account can read it"
    sound = trial(program, "check", str(kept / "speech"))
    assert sound.returncode == 0, sound
    # Laid again for another session, the items of the one no longer named are gone.
    (held / "sessions" / "0c0c-0d0d.txt").write_text("### USER\nis the disk full?\n")
    (held / "sessions.toml").write_text(
        f'standard_sha256 = "{sha}"\n[sessions]\n"0c0c-0d0d" = "x"\n'
    )
    done = ran(*speech)
    assert "Removed 8 items of sessions" in done.stdout, done
    items = {item.name.rsplit("-", 1)[0] for item in (kept / "speech" / "items").iterdir()}
    assert items == {"0c0c-0d0d"}, items
    # The code trial's declaration is read the same, each change's laid files standing in.
    for item in (kept / "code" / "items").glob("*/item.toml"):
        (item.parent / "merged.diff").write_text("+as it was merged\n")
        (item.parent / "expect.json").write_text('{"fail_to_pass": ["one"], "pass_to_pass": []}\n')
    sound = trial(program, "check", str(kept / "code"))
    assert sound.returncode == 0, sound


def _told(scope: dict[str, object], cwd: Path, _env: dict[str, str]) -> object:
    """Stand in for a change's tests: each passes by what the tree holds, or none runs."""
    killed = scope.get("killed", 0)
    assert isinstance(killed, int), scope
    scope["killed"] = max(killed - 1, 0)
    if scope.get("down") or killed:
        return {}, False, "no toolchain"
    code = cwd / "src" / "code.txt"
    if not code.is_file():
        return {"t::standing": "failed", "t::new": "failed"}, False, "it doesn't compile"
    stood = (cwd / "tests" / "standing.txt").read_text() == "standing\n"
    new = (cwd / "tests" / "new.txt").is_file() and code.read_text() == "v2\n"
    tests = {"t::standing": stood, "t::new": new}
    return {name: "passed" if ok else "failed" for name, ok in tests.items()}, True, ""


def why_stopped(act: Callable[[], object]) -> str:
    """Give the line a call ended the program with, or nothing where it went on."""
    try:
        act()
    except SystemExit as stopped:
        return str(stopped)
    return ""


def a_change_of_two_commits(here: Path, data: Path, plain: dict[str, str]) -> dict[str, object]:
    """Lay a change as the code trial holds one: its parent and its merge, in both places."""
    repo = here / "repo"
    who = {"GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@b.c"}
    who |= {"GIT_COMMITTER_NAME": "a", "GIT_COMMITTER_EMAIL": "a@b.c"}

    def git(*words: str) -> str:
        done = subprocess.run(
            ["git", *words], cwd=repo, env=plain | who, capture_output=True, text=True, check=True
        )
        return done.stdout.strip()

    held = {"src/code.txt": "v1", "tests/standing.txt": "standing", "tests/old.txt": ""}
    for name, said in held.items():
        (repo / name).parent.mkdir(parents=True, exist_ok=True)
        (repo / name).write_text(f"{said}\n")
    git("init", "-q")
    git("add", "-A")
    git("commit", "-qm", "parent")
    parent = git("rev-parse", "HEAD")
    (repo / "src" / "code.txt").write_text("v2\n")
    (repo / "tests" / "new.txt").write_text("new\n")
    (repo / "tests" / "old.txt").unlink()
    git("add", "-A")
    git("commit", "-qm", "merge")
    for place in ("starts", "ends"):
        shutil.copytree(repo / ".git", data / place / "x.git")
    of: dict[str, object] = {"id": "x", "parent": parent, "merge": git("rev-parse", "HEAD")}
    return of | {"hidden": ["tests"], "tests_given": False, "area": "none"}


def the_code_trials_scorer(here: Path) -> tuple[ModuleType, Path]:
    """Load the code trial's scorer over a machine's material that holds nothing yet."""
    kept, data, _ = kept_trials(here)
    spec = importlib.util.spec_from_file_location(
        "code_change", kept / "code" / "scripts" / "code_change.py"
    )
    assert spec is not None, kept
    assert spec.loader is not None, kept
    change = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(change)
    vars(change)["data"] = lambda: data / "code"
    change.RUNNERS["told"] = _told
    return change, data


def a_kept_change_is_scored_by_the_merges_tests_whole(_program: str, here: Path) -> None:
    change, data = the_code_trials_scorer(here)
    # The account's git settings would lay each text file with another line ending.
    (here / "gitconfig").write_text("[core]\n\tautocrlf = true\n")
    os.environ |= {"TRIAL_CODE_TMP": str(here / "t"), "GIT_CONFIG_GLOBAL": str(here / "gitconfig")}
    scope: dict[str, object] = {"kind": "told", "cwd": "."}
    of = a_change_of_two_commits(here, data / "code", change.plain()) | {"scope": [scope]}
    expect = {"fail_to_pass": ["t::new"], "pass_to_pass": ["t::standing"]}

    def left(name: str) -> Path:
        tree = here / name / "tree"
        tree.mkdir(parents=True)
        change.prepare(of, tree)
        assert (tree / "src" / "code.txt").read_bytes() == b"v1\n", "laid by the account's git"
        (tree / "src" / "code.txt").write_text("v2\n")
        return tree

    # The tests a finished change must pass are found by running the merge's own.
    found = change.expected(of, here / "expected")
    assert found == {**expect, "red_compiled": True, "green_not_passed": []}, found

    # A session that rewrote a test that stood before it, and left a folder where the
    # merge's own test goes, is judged by the merge's tests as the merge holds them.
    tree = left("rewrote")
    (tree / "tests" / "standing.txt").write_text("made to pass\n")
    (tree / "tests" / "new.txt").mkdir()
    scored = change.score(of, tree, expect)
    assert set(scored["tests"].values()) == {"passed"}, scored
    assert (tree / "tests" / "standing.txt").read_text() == "standing\n", "it stood rewritten"
    assert not (tree / "tests" / "old.txt").exists(), "a test the merge removed was left"
    # A test's place that leads out of the tree is never written through, and neither it
    # nor a file left where the tests' folder goes keeps the session from being scored.
    tree = left("linked")
    shutil.rmtree(tree / "tests")
    (here / "out").mkdir()
    (tree / "tests").symlink_to(here / "out")
    assert set(change.score(of, tree, expect)["tests"].values()) == {"passed"}, tree
    assert list((here / "out").iterdir()) == [], "it wrote outside the tree"
    tree = left("filed")
    shutil.rmtree(tree / "tests")
    (tree / "tests").write_text("no folder\n")
    assert set(change.score(of, tree, expect)["tests"].values()) == {"passed"}, tree
    # A change that breaks every test is scored as that, since the merge's tests run here.
    broke = left("broke")
    (broke / "src" / "code.txt").unlink()
    scored = change.score(of, broke, expect)
    assert (scored["compiled"], scored.get("broke_every_test")) == (False, True), scored
    assert list(broke.parent.iterdir()) == [broke], "the merge's tree was left beside it"
    # A machine that ran no test twice, and does once the merge's have run, did the failing.
    scope["killed"] = 2
    scored = change.score(of, left("killed"), expect)
    assert set(scored["tests"].values()) == {"passed"}, scored
    assert scored["broke_every_test"] is False, scored
    # Where they run on the merge no better, the machine failed: no score is kept, and no
    # list of the tests a change must pass.
    scope["down"] = True
    down = left("down")
    assert "on the merge itself either" in why_stopped(lambda: change.score(of, down, expect)), down
    stopped = why_stopped(lambda: change.expected(of, here / "unexpected"))
    assert "didn't run here on the merge itself" in stopped, stopped


def main() -> None:
    """Run each case in a folder of its own."""
    cases = [
        the_command_answers_help_and_refuses_a_wrong_word,
        a_new_folder_is_a_sound_trial,
        everything_wrong_with_a_folder_is_said_at_once,
        a_rule_is_left_only_with_its_reason,
        a_run_makes_what_is_missing_and_no_more,
        a_failed_call_is_set_aside_and_made_by_the_next_run,
        dollars_come_from_tokens_with_the_cache_counted_apart,
        a_reader_is_sent_only_what_its_reader_would_hold,
        a_pair_needs_both_orders_and_a_reader_of_neither_maker,
        an_arm_made_from_another_is_sent_its_piece,
        a_table_says_what_it_rests_on,
        the_declaration_is_kept_when_reading_begins,
        a_real_piece_is_read_where_an_item_has_one,
        an_answer_cut_off_or_unreadable_is_set_aside,
        a_ceiling_of_dollars_stops_a_run_partway,
        an_interval_is_drawn_over_items,
        a_session_works_in_a_fresh_tree_under_its_caps,
        hidden_tests_say_what_a_session_solved_and_broke,
        heavy_work_is_left_unmade_while_the_machine_is_loaded,
        a_session_that_ends_badly_is_set_aside_and_a_cap_is_kept,
        a_run_told_to_stop_ends_its_sessions,
        the_person_picks_blind_and_each_reader_is_held_to_them,
        a_report_says_what_good_enough_costs_and_who_leads,
        publishing_lays_no_piece_and_refuses_a_private_line,
        a_public_file_is_laid_as_it_is_or_not_at_all,
        an_arm_makes_its_rungs_and_a_group_is_read_where_whole,
        groups_named_by_the_trial_let_an_arm_stand_in_several,
        an_item_cut_from_another_is_a_rung_of_its_own,
        a_next_turn_is_put_to_the_call_that_wrote_the_piece,
        a_piece_is_priced_as_a_warm_turn_too,
        a_panel_tables_the_marks_of_the_readers_it_names,
        a_panel_reads_the_change_a_session_left,
        a_blind_set_is_drawn_from_what_is_named,
        a_blind_set_keeps_to_the_group_it_was_drawn_from,
        records_laid_by_another_program_are_adopted,
        a_kept_trial_says_what_this_machine_lacks,
        a_kept_trial_laid_from_what_a_machine_holds_is_sound,
        a_kept_change_is_scored_by_the_merges_tests_whole,
    ]
    program = str(Path(sys.argv[1]).resolve())
    for case in cases:
        with tempfile.TemporaryDirectory() as here:
            # Its places in the queue and its sessions' trees are the case's, not the account's.
            os.environ |= {
                "XDG_RUNTIME_DIR": here,
                "XDG_CACHE_HOME": str(Path(here, "cache")),
                "XDG_CONFIG_HOME": str(Path(here, "config")),
            }
            case(program, Path(here))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
