"""Run trial over a trial's folder against stand-in models, for checks.nix.

Each case lays a folder with `trial new`, points its models at a server of this file's that
speaks the three makers' APIs, and runs the command as a session would. The stand-in answers
by what it is asked: a piece names the model that wrote it, a panel's reader called cedar or
aspen ranks alder's piece first wherever it stands, and the one called dogwood ranks first
whatever it is shown first, so its verdicts flip with the order. Every call reports the same
tokens, so what a record cost can be worked out by hand.

usage: trial-test.py TRIAL
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

USAGE = 64
BAD_INPUT = 65
NOT_FOUND = 66
# The columns a level's help has to fit.
SCREEN = 80
# What every stand-in call says it used: fresh input, output, cache read and cache write.
FRESH, OUTPUT, READ, WRITTEN = 1000, 100, 5000, 200

MODELS = """
[models.{name}]
maker = "{maker}"
api = "{api}"
url = "http://127.0.0.1:{port}{path}"
id = "{name}-1"
note = "{note}"
[models.{name}.usd_per_million]
input = 3.0
output = 15.0
cache_read = 0.3
cache_write = 3.75
"""
SHAPES = {
    "anthropic-messages": "/v1/messages",
    "openai-responses": "/v1/responses",
    "google-generate": "/v1/models/{id}:streamGenerateContent?alt=sse",
}
MADE_BY = (
    ("alder", "first-maker", "anthropic-messages"),
    ("aspen", "first-maker", "anthropic-messages"),
    ("birch", "second-maker", "openai-responses"),
    ("cedar", "third-maker", "openai-responses"),
    ("dogwood", "fourth-maker", "google-generate"),
)


def panel_said(model: str, held: str) -> str:
    """Mark and rank the pieces a panel shows, as the stand-in reader of this name would."""
    shown = re.findall(r"===== PIECE ([A-Z]) =====\n(.*?)(?=\n\n===== PIECE|\Z)", held, re.DOTALL)
    best = [letter for letter, text in shown if "alder-1" in text and "edited" not in text]
    rest = [letter for letter, _ in shown if letter not in best]
    rank = [letter for letter, _ in shown] if model.startswith("dogwood") else [*best, *rest]
    marks: dict[str, object] = {
        letter: {
            "flow": 8 if letter in best else 5,
            "easy": 7,
            "overall": 8 if letter in best else 5,
            "answers_first": letter in best,
            "lost_at": None if letter in best else "The second sentence.",
            "unexplained": [] if letter in best else ["the job"],
            "reread": 0,
        }
        for letter, _ in shown
    }
    return json.dumps({**marks, "rank": rank, "why": "It reads as speech."})


def said_by(model: str, held: str) -> str:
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
        "candidate pieces under letters": panel_said(model, held),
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
        threading.Thread(target=self.serve_forever, daemon=True).start()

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
            held = "\n\n".join([*system, body["messages"][0]["content"]])
        models.asked.append((model, held, body))
        if model in models.broken:
            self.send_error(500, "the stand-in is broken")
            return
        text = said_by(model, held)
        if self.path.endswith("/messages"):
            used = {
                "input_tokens": FRESH,
                "cache_read_input_tokens": READ,
                "cache_creation_input_tokens": WRITTEN,
            }
            events: list[object] = [
                {"type": "message_start", "message": {"usage": used}},
                {"type": "content_block_delta", "delta": {"type": "text_delta", "text": text}},
                {"type": "message_delta", "usage": {"output_tokens": OUTPUT}},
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
                {"type": "response.completed", "response": {"usage": usage}},
            ]
        else:
            counted = {
                "promptTokenCount": FRESH + READ,
                "cachedContentTokenCount": READ,
                "candidatesTokenCount": OUTPUT,
            }
            events = [
                {"candidates": [{"content": {"parts": [{"text": text}]}}], "usageMetadata": counted}
            ]
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.end_headers()
        for event in events:
            self.wfile.write(f"data: {json.dumps(event)}\n\n".encode())


def trial(program: str, *asked: str) -> subprocess.CompletedProcess[str]:
    """Run the command: as built by its own first line, or the file alone by this Python."""
    built = os.access(program, os.X_OK)
    return subprocess.run(
        [*([] if built else [sys.executable]), program, *asked],
        capture_output=True,
        text=True,
        check=False,
        env={**os.environ, "TRIAL_RETRY_SECONDS": "0"},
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
            )
            for name, maker, api in MADE_BY
        )
    )
    second = folder / "items" / "second"
    second.mkdir()
    for name in ("item.toml", "context.txt"):
        (second / name).write_text((folder / "items" / "first" / name).read_text())
    return folder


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
    for word in ("new", "check", "run", "status", "report"):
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
    stray = trial(program, "report", str(here), "--measure", "x")
    assert stray.returncode == USAGE, stray
    assert "trial report takes no --measure" in stray.stderr, stray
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
        (folder / "records" / "pieces" / "second" / "birch-high" / "1.json").unlink()
        mended = trial(program, "run", str(folder), "--item", "second")
        assert mended.stderr.splitlines()[-1].startswith("1 made"), mended
        assert len(models.asked) == calls + 1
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
        assert len(first.stderr.splitlines()) == 4 + 4 + 2, "a line for each, and the closing one"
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
        made = [status[stage]["made"] for stage in ("calls set aside", "pieces", "readings")]
        assert made == [4, 4, 12], status


def dollars_come_from_tokens_with_the_cache_counted_apart(program: str, here: Path) -> None:
    with Models() as models:
        folder = laid(program, here, models)
        assert trial(program, "run", str(folder)).returncode == 0
    call = (FRESH * 3.0 + OUTPUT * 15.0 + READ * 0.3 + WRITTEN * 3.75) / 1e6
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
    # Google's API names no cache write, so a call by it is priced without one.
    panel = folder / "records" / "readings" / "read-cold" / "first" / "all.1.dogwood.1.json"
    assert json.loads(panel.read_text())["usd"] == round(call - WRITTEN * 3.75 / 1e6, 5)
    status = rows(answered(program, "status", str(folder)), "stage")
    assert round(float(str(status["pieces"]["usd"])), 5) == round(4 * call, 5), status
    # A quiz's reading is two calls, its answers and their grading.
    assert round(float(str(status["keys"]["usd"])), 5) == round(6 * call, 5), status
    readings = 4 * 2 * call + 4 * call + 4 * (call - WRITTEN * 3.75 / 1e6)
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
        assert len(checked) == len(panels), len(checked)
        assert all(context in held for held in checked), "truth's reader holds the context"
        assert not any(
            "cache_control" in json.dumps(body) for _, held, body in models.asked if "PIECE" in held
        ), "a panel's call was marked for the cache"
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
    assert "under 12 items" in str(pair["thin"]), pair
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
    assert (alder["right"], alder["not_said"], alder["right_interval"]) == (0.5, 0.5, [0.5, 0.5]), (
        alder
    )
    marks = table(report, "read-cold", "marks")
    assert marks["rests_on"] == "8 readings of 2 items", marks
    assert rows(marks, "arm")["alder-high"]["overall_interval"] == [8.0, 8.0], marks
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
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as here:
            case(sys.argv[1], Path(here))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
