#!/usr/bin/env python3
"""Lay the speech ladder's folder from what this machine holds of it.

The trial's declaration lies beside this file. What it is run over is private to the machine
that took it and lies outside any repository: each session's text, the written standard the
arms called guided are sent, the candidate standing texts, and every record made. This links
them in where the folder names them and writes one item for each session on each rung, so
that `trial check` reads the folder as it stands. A machine that holds none of it is told
what is missing and where it is looked for, and nothing is laid.

    lay_speech.py                 lay the folder from the machine's own material
    lay_speech.py --take LOG ...  render a session's log as the text an item holds

Where the material lies: `$TRIAL_KEPT_DATA/speech`, else `$XDG_DATA_HOME/trial/kept/speech`,
else `~/.local/share/trial/kept/speech`.
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import sys
import tomllib
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
NOT_FOUND = 66
USAGE = 64
# The machine's own file beside its sessions: which it holds, and its standard's hash.
HELD = "sessions.toml"
# A session shorter than this gives a model too little to speak from; one longer no longer
# fits the smallest window among the arms' models.
LEAST, MOST = 120_000, 900_000


def data() -> Path:
    """Give where this machine keeps the trial's private material."""
    held = os.environ.get("TRIAL_KEPT_DATA")
    home = os.environ.get("XDG_DATA_HOME") or str(Path.home() / ".local" / "share")
    return (Path(held) if held else Path(home) / "trial" / "kept") / "speech"


def _said(content: object) -> str:
    """Give the words of a message, whose content is a string or blocks of text."""
    if isinstance(content, str):
        return content
    if not isinstance(content, list):
        return ""
    return "\n".join(str(block.get("text", "")) for block in content if block.get("type") == "text")


def _spoken(message: dict[str, Any]) -> str:
    """Give an assistant's turn: its words, and each tool it called with what it sent."""
    parts = []
    for block in message.get("content") or []:
        if block.get("type") == "text" and block["text"].strip():
            parts.append(block["text"])
        elif block.get("type") == "toolCall":
            sent = json.dumps(block.get("arguments"), ensure_ascii=False)
            parts.append(f"[tool call: {block.get('name')} {sent}]")
    return "\n".join(parts)


def render(log: Path) -> str:
    """Give a session as text, up to its first compaction: who said what, and each tool call."""
    out = []
    with log.open() as lines:
        for line in lines:
            row = json.loads(line)
            if row["type"] == "compaction":
                break
            if row["type"] == "custom_message" and _said(row.get("content")).strip():
                out.append(f"### HARNESS ({row.get('customType')})\n{_said(row.get('content'))}")
            if row["type"] != "message":
                continue
            message = row["message"]
            if message["role"] == "user":
                out.append(f"### USER\n{_said(message['content'])}")
            elif message["role"] == "assistant" and _spoken(message):
                out.append("### ASSISTANT\n" + _spoken(message))
            elif message["role"] == "toolResult":
                tool = message.get("toolName")
                out.append(f"### TOOL RESULT ({tool})\n{_said(message['content'])}")
    return "\n\n".join(out)


def take(logs: list[str]) -> int:
    """Render each session's log into the machine's material, and say what to name it by."""
    into = data() / "sessions"
    into.mkdir(parents=True, exist_ok=True)
    into.parent.chmod(0o700)
    for name in logs:
        log = Path(name)
        # A log is named by its time and its id; the id's first two groups name the session.
        key = "-".join(log.stem.rsplit("_", 1)[-1].split("-")[:2])
        text = render(log)
        fits = LEAST <= len(text.encode()) <= MOST
        if fits:
            (into / f"{key}.txt").write_text(text)
        print(
            f'"{key}" = "its subject"   # {len(text.encode())} bytes, '
            + ("kept" if fits else f"not kept: outside {LEAST} to {MOST}")
        )
    print(f"\nName each kept session under [sessions] in {into.parent / HELD}, beside")
    print("`standard_sha256`, the sha256 of this machine's standard.txt; then run lay_speech.py.")
    return 0


def _missing(plan: dict[str, Any], held: Path) -> list[str]:
    """Give each thing the folder names that this machine doesn't hold."""
    missing = []
    if not plan.get("sessions"):
        missing.append(f"which sessions it holds and its standard's hash, as {HELD}")
    missing += [
        f"the session {key}, as sessions/{key}.txt"
        for key in plan.get("sessions", {})
        if not (held / "sessions" / f"{key}.txt").is_file()
    ]
    standard = held / "standard.txt"
    if not standard.is_file():
        missing.append("the written standard for replies, as standard.txt")
    elif hashlib.sha256(standard.read_bytes()).hexdigest() != plan.get("standard_sha256"):
        missing.append(
            f"the written standard as {HELD} names it by hash: standard.txt is another text, "
            "so pieces made under it would not be the arms the records hold"
        )
    for arm in sorted((HERE / "arms").glob("*.toml")):
        sent = tomllib.loads(arm.read_text()).get("ask_add", [])
        missing += [
            f"the standing text {arm.stem} is sent, as {said.removeprefix('texts/')}"
            for said in sent
            if said.startswith("texts/guards/")
            and not (held / said.removeprefix("texts/")).is_file()
        ]
    return missing


def _link(at: Path, to: Path) -> None:
    """Point a name in the folder at what the machine holds, anew if it pointed elsewhere."""
    if at.is_symlink():
        at.unlink()
    at.symlink_to(to)


def lay() -> int:
    """Link the machine's material in and write the items, or say what is missing."""
    held = data()
    plan = tomllib.loads((HERE / "lay.toml").read_text())
    if (held / HELD).is_file():
        plan |= tomllib.loads((held / HELD).read_text())
    missing = _missing(plan, held)
    if missing:
        print(f"\u2715 This machine doesn't hold what the speech ladder is run over, in {held}:")
        for line in missing:
            print(f"    {line}")
        print(
            "  Nothing was laid. Copy that folder from the machine that holds it, or take\n"
            "  sessions of this machine's own with `lay_speech.py --take LOG ...` and write\n"
            f"  its own standard.txt, naming both in {HELD}. README.md says what each file is.",
        )
        return NOT_FOUND
    # Sessions and replies about them: closed to other accounts, however the folder came.
    held.chmod(0o700)
    (held / "records").mkdir(exist_ok=True)
    _link(HERE / "records", held / "records")
    _link(HERE / "texts" / "standard.txt", held / "standard.txt")
    _link(HERE / "texts" / "guards", held / "guards")
    for key, subject in plan["sessions"].items():
        for rung, said in plan["rungs"].items():
            item = HERE / "items" / f"{key}-{rung}"
            item.mkdir(parents=True, exist_ok=True)
            _link(item / "context.txt", held / "sessions" / f"{key}.txt")
            source = f"A real session of this machine ({subject}), up to its first compaction."
            lines = [
                f"from = {json.dumps(source)}",
                'scenario = "session"',
                f'rung = "{rung}"',
                'context = "context.txt"',
            ]
            if "cut_from" in said:
                whole = plan["rungs"][said["cut_from"]]
                lines += [
                    f"ask = {json.dumps(whole['ask'], ensure_ascii=False)}",
                    f'cut_from = "{key}-{said["cut_from"]}"',
                    f'cut = "{said["cut"]}"',
                ]
            else:
                lines.append(f"ask = {json.dumps(said['ask'], ensure_ascii=False)}")
            (item / "item.toml").write_text("\n".join(lines) + "\n")
    named = {f"{key}-{rung}" for key in plan["sessions"] for rung in plan["rungs"]}
    # An item of a session the machine no longer names would be made and read as any other.
    every = (HERE / "items").iterdir()
    left = [item for item in every if item.is_dir() and item.name not in named]
    for item in left:
        shutil.rmtree(item)
    print(f"Laid {len(named)} items of {len(plan['sessions'])} sessions; records lie in {held}.")
    if left:
        print(f"Removed {len(left)} items of sessions {HELD} no longer names.")
    return 0


def main() -> int:
    """Lay the folder, or take the sessions named."""
    words = sys.argv[1:]
    if words[:1] == ["--take"] and len(words) > 1:
        return take(words[1:])
    if words:
        print(__doc__)
        return 0 if words[0] in {"-h", "--help"} else USAGE
    return lay()


if __name__ == "__main__":
    sys.exit(main())
