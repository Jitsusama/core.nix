"""Run open-work-page over a record as another machine sends it, for checks.nix.

Each case lays a record in a folder, runs the program as its timer does, and reads the page,
the record the program keeps for a pass that is sent none, and the count it writes for the
launcher's row.

usage: open-work-page-test.py OPEN-WORK-PAGE
"""

from __future__ import annotations

import html
import json
import os
import socket
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass
from pathlib import Path

# The seconds a pass may take here; the timer gives it a minute.
LONGEST = 30
# The largest record that is laid, as the program has it.
MOST_READ = 1024 * 1024
# When the record of the cases came: ten minutes ago, on the minute.
CAME = (int(time.time()) - 600) // 60 * 60
# The seconds past which a record has stopped coming, as the program has it.
STOPPED = 2 * 60 * 60
# The seconds a record may be dated ahead of this machine's clock, as the program has it.
AHEAD = 10 * 60
# The last second of 2019, before any record came.
TOO_EARLY = 1_577_836_799
ENDS = "End of the record.\n"
COUNTED = "OPEN WORK WITH NO LIVE OWNER: 49 items in 19 hyphae"
RECORD = f"{COUNTED}\n\n  1. What you type in\n{ENDS}"
NOT_WHOLE = "it does not end as a whole record does"
UNWRITTEN = "open-work-page: the page can't be written: "
PART = "APICAL OR VEGETATIVE AMONG THEM: "
# The same line as a writer from before the hypha tool's words wrote it.
PART_BEFORE = "DRIVING OR ACTIVE AMONG THEM: "
NO_PART = "the record's second line counts no part of its first, so none is said\n"
LAID = "4 lines laid as a page\n"
STANDS = "the page stands: 4 lines\n"
KEPT_LAID = "4 lines of the last record kept laid as a page\n"
KEPT_STANDS = "the page stands: 4 lines of the last record kept\n"
KEPT_UNREAD = "the last one kept can't be read"
A_LINK = "it is a link, and a record is read through none"
NO_PLAIN_FILE = "it is no plain file"
AHEAD_OF_CLOCK = "it is dated ahead of this machine's clock"
ENDS_UNREAD = "this ends when a whole record is kept in its place or it is removed"
ENDS_NO_FILE = "this ends when it is removed"
ENDS_AHEAD = (
    "this ends when the clock comes within 10 minutes of its date or a whole record"
    " is kept in its place; removing it ends this too, and loses the last record"
)
NO_RECORD_LAID = "a page that shows no record is laid\n"
SINCE = " No whole record has come since, so what it says may no longer be so."
NONE_CAME = "<body>\n<p>No record of open work has come to this machine.</p>\n</body>\n"


def said(came: int) -> str:
    """Give a time as the page says one."""
    return time.strftime("%a %-d %b %Y %H:%M UTC", time.gmtime(came))


@dataclass(frozen=True)
class Sent:
    """A record another machine sent, the folder its page goes in, and the program."""

    program: str
    root: Path

    @property
    def record(self) -> Path:
        """Give the file the record comes as."""
        return self.root / "open-work.txt"

    @property
    def page(self) -> Path:
        """Give the page a pass lays."""
        return self.root / "site" / "index.html"

    @property
    def kept(self) -> Path:
        """Give the file a pass keeps the last whole record in."""
        return self.root / "kept" / "open-work.txt"

    @property
    def count(self) -> Path:
        """Give the file a pass writes the record's count in."""
        return self.root / "count.json"

    def told(self) -> tuple[int | None, int | None, bool]:
        """Give a pass's count, its driving or active, and whether it stopped, dated by now."""
        told = json.loads(self.count.read_text())
        assert sorted(told) == ["active", "heartbeat", "items", "stopped"]
        assert 0 <= time.time() - told["heartbeat"] < LONGEST, "the count isn't dated at its pass"
        return told["items"], told["active"], told["stopped"]

    def counted(self) -> tuple[int | None, bool]:
        """Give the count a pass wrote and whether it said the record stopped."""
        items, _, stopped = self.told()
        return items, stopped

    def part(self) -> tuple[int | None, int | None]:
        """Give the count a pass wrote, and how many of it are driving or active."""
        items, active, _ = self.told()
        return items, active

    def came(self, words: str | bytes, at: int = CAME) -> None:
        """Lay a record as it comes, at the time the cases know unless another is given."""
        holds = words.encode() if isinstance(words, str) else words
        self.record.write_bytes(holds)
        os.utime(self.record, (at, at))
        self.page.parent.mkdir(exist_ok=True)
        self.kept.parent.mkdir(exist_ok=True)

    def run(self) -> subprocess.CompletedProcess[str]:
        """Run a pass, as the timer does, in a place whose clock is the cases' own."""
        folders = ["--from", str(self.record), "--into", str(self.page.parent)]
        return subprocess.run(
            [self.program, "lay", *folders, "--kept", str(self.kept), "--count", str(self.count)],
            capture_output=True,
            text=True,
            check=False,
            timeout=LONGEST,
            env={**os.environ, "TZ": "UTC"},
        )

    def turned_away(self, why: str, came: int = CAME) -> None:
        """Run a pass that fails saying why, and lays the record kept at came with why beside it."""
        ran = self.run()
        told = f"open-work-page: {self.record} can't be read: {why}\n"
        assert (ran.returncode, ran.stderr) == (1, told)
        assert ran.stdout in (KEPT_LAID, KEPT_STANDS), (
            "the pass doesn't say the kept record is laid"
        )
        page = self.page.read_text()
        when = f"The record below came {said(came)}."
        unshown = html.escape(f"One sent since can't be shown: {why}.")
        assert f"<p>{when} {unshown}</p>\n<pre>\n{RECORD}</pre>" in page
        assert (self.kept.read_text(), self.kept.stat().st_mtime) == (RECORD, came)


def a_record_is_laid_as_a_page_that_says_when_it_came(sent: Sent) -> None:
    sent.came(RECORD)
    ran = sent.run()
    page = sent.page.read_text()
    told = f"The record below came {said(CAME)}."
    assert (ran.returncode, ran.stdout, ran.stderr) == (0, LAID, "")
    assert f"<body>\n<p>{told}</p>\n<pre>\n{RECORD}</pre>\n</body>\n</html>\n" in page
    assert page[:16] == "<!doctype html>\n"
    # A record of its last line alone is whole.
    sent.came(ENDS)
    assert sent.run().stdout == "1 lines laid as a page\n"
    # A record that opens with an empty line shows it, which a page would else leave out.
    sent.came(f"\n{RECORD}")
    assert sent.run().returncode == 0
    assert f"<pre>\n\n{RECORD}</pre>" in sent.page.read_text()


def what_a_record_holds_is_shown_and_never_run(sent: Sent) -> None:
    sent.came(f"1 < 2 & \"so\" <script>alert('x')</script>\n</pre><img src=x onerror=y>\n{ENDS}")
    assert sent.run().returncode == 0
    page = sent.page.read_text()
    assert page[page.index("<pre>") :] == (
        "<pre>\n1 &lt; 2 &amp; &quot;so&quot; &lt;script&gt;alert(&#x27;x&#x27;)&lt;/script&gt;\n"
        f"&lt;/pre&gt;&lt;img src=x onerror=y&gt;\n{ENDS}</pre>\n</body>\n</html>\n"
    )
    # Nothing in the page runs or is fetched: it holds no element past its own few, and
    # says so to the browser.
    assert (page.count("<script"), page.count("<img"), page.count("</pre>")) == (0, 0, 1)
    assert "content=\"default-src 'none'; style-src 'unsafe-inline'\"" in page


def control_and_format_characters_are_left_out(sent: Sent) -> None:
    # An escape that steers a terminal, a mark that turns a line about, one of no width, the
    # two separators a page breaks a line at, and a line's end as another system writes it;
    # a tab and a line's end stay.
    sent.came(f"a\x1b[31mb\u202ec\u200bd\u2028e\u2029f\tg\r\n{ENDS}")
    assert sent.run().returncode == 0
    # Read as bytes, since reading as text turns a line's end of any system into this one's.
    assert f"<pre>\na[31mbcdef\tg\n{ENDS}</pre>".encode() in sent.page.read_bytes()


def a_record_that_is_no_text_is_still_laid(sent: Sent) -> None:
    sent.came(b"open \xff work\n" + ENDS.encode())
    assert sent.run().returncode == 0
    assert f"<pre>\nopen \ufffd work\n{ENDS}</pre>" in sent.page.read_text()


def a_page_nobody_changed_is_not_written_again(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    first = sent.page.stat()
    os.utime(sent.page, (CAME, CAME))
    again = sent.run()
    assert (again.returncode, again.stdout) == (0, STANDS)
    assert (sent.page.stat().st_ino, sent.page.stat().st_mtime) == (first.st_ino, CAME)
    # A record that came again with the same words is another record: the page says when.
    os.utime(sent.record, (CAME + 300, CAME + 300))
    assert sent.run().stdout == LAID
    assert f"record below came {said(CAME + 300)}.</p>" in sent.page.read_text()
    assert sent.kept.stat().st_mtime == CAME + 300
    assert sorted(path.name for path in sent.page.parent.iterdir()) == ["index.html"]


def a_record_that_stopped_coming_is_said_to_have(sent: Sent) -> None:
    # A minute past two hours old, and a minute short of it.
    last = int(time.time()) - STOPPED - 60
    sent.came(RECORD, at=last)
    ran = sent.run()
    assert f"record below came {said(last)}.{SINCE}</p>" in sent.page.read_text()
    said_so = f"no whole record has come since {said(last)}, which the page says\n"
    assert (ran.returncode, ran.stdout) == (0, f"{LAID}{said_so}")
    sent.came(RECORD, at=int(time.time()) - STOPPED + 60)
    assert sent.run().stdout == LAID
    assert sent.page.read_text().count("has come since") == 0


def a_record_caught_half_written_or_empty_is_turned_away(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    for half in (RECORD[:60], "", RECORD.rstrip("\n"), f"{RECORD}more\n"):
        sent.came(half)
        sent.turned_away(NOT_WHOLE)
    # The last line is a line of its own, and not the same words at the end of a longer one.
    sent.came(f"open work. {ENDS}")
    sent.turned_away(NOT_WHOLE)


def a_record_turned_away_shows_the_last_whole_one_and_how_old_it_is(sent: Sent) -> None:
    last = int(time.time()) - STOPPED - 60
    sent.came(RECORD, at=last)
    assert sent.run().returncode == 0
    sent.came(RECORD[:60])
    ran = sent.run()
    told = f"below came {said(last)}.{SINCE} One sent since can&#x27;t be shown: {NOT_WHOLE}."
    assert (ran.returncode, ran.stdout.splitlines()[0]) == (1, KEPT_LAID.rstrip("\n"))
    assert f"{told}</p>\n<pre>\n{RECORD}</pre>" in sent.page.read_text()
    # The same refusal again writes no page: the one laid stands as it was.
    first = sent.page.stat()
    os.utime(sent.page, (CAME, CAME))
    again = sent.run()
    assert (again.returncode, again.stdout.splitlines()[0]) == (1, KEPT_STANDS.rstrip("\n"))
    assert (sent.page.stat().st_ino, sent.page.stat().st_mtime) == (first.st_ino, CAME)
    # The next whole record is shown, and kept in its place.
    sent.came(f"newer\n{ENDS}")
    assert (sent.run().returncode, sent.kept.read_text()) == (0, f"newer\n{ENDS}")
    assert f"{said(CAME)}.</p>\n<pre>\nnewer\n{ENDS}</pre>" in sent.page.read_text()


def a_record_turned_away_with_none_kept_lays_a_page_that_says_why(sent: Sent) -> None:
    sent.came(RECORD[:60])
    ran = sent.run()
    told = f"open-work-page: {sent.record} can't be read: {NOT_WHOLE}\n"
    assert (ran.returncode, ran.stdout) == (1, NO_RECORD_LAID)
    assert ran.stderr == told
    why = f"The record of open work sent to this machine can&#x27;t be shown: {NOT_WHOLE}."
    assert f"<body>\n<p>{why}</p>\n</body>\n" in sent.page.read_text()
    assert (sent.kept.exists(), sent.run().stdout) == (False, "the page stands: no record\n")


def a_kept_record_that_cant_be_read_is_said_beside_the_records_own_fault(sent: Sent) -> None:
    # What is kept is read as a record is: one that is a link, or no whole record, is not
    # shown, and is said beside the record's own fault with where it is and what ends it.
    sent.came(RECORD[:60])
    private = sent.root / "private"
    private.write_text(f"kept here\n{ENDS}")
    sent.kept.symlink_to(private)
    both = sent.run()
    unread = f"{NOT_WHOLE}, and {KEPT_UNREAD}: {A_LINK}"
    where = f"open-work-page: the last one kept is {sent.kept}: {ENDS_UNREAD}\n"
    assert (both.returncode, both.stdout) == (1, NO_RECORD_LAID)
    assert both.stderr == f"open-work-page: {sent.record} can't be read: {unread}\n{where}"
    shown = html.escape(f"The record of open work sent to this machine can't be shown: {unread}.")
    assert f"<body>\n<p>{shown}</p>\n</body>\n" in sent.page.read_text()
    assert sent.page.read_text().count("kept here") == 0
    # A whole record takes the link's place, and is written through none.
    sent.came(RECORD)
    assert (sent.run().returncode, sent.kept.is_symlink()) == (0, False)
    assert (sent.kept.read_text(), private.read_text()) == (RECORD, f"kept here\n{ENDS}")
    # With the record gone too the pass still fails, where one that never came would pass.
    sent.record.unlink()
    sent.kept.write_text(RECORD[:60])
    gone = sent.run()
    unread = f"it is not there, and {KEPT_UNREAD}: {NOT_WHOLE}"
    assert (gone.returncode, gone.stdout) == (1, NO_RECORD_LAID)
    assert gone.stderr == f"open-work-page: {sent.record} can't be read: {unread}\n{where}"
    shown = html.escape(f"The record of open work sent to this machine can't be shown: {unread}.")
    assert f"<body>\n<p>{shown}</p>\n</body>\n" in sent.page.read_text()
    # Removing what is kept ends it: the pass says none has come, as one that never came.
    sent.kept.unlink()
    none = sent.run()
    assert (none.returncode, none.stderr) == (0, "")
    assert NONE_CAME in sent.page.read_text()
    # A whole record kept in its place ends it too: it is shown, and the fault is over.
    sent.kept.write_text(RECORD[:60])
    sent.came(RECORD)
    assert (sent.run().returncode, sent.kept.read_text()) == (0, RECORD)
    assert f"{said(CAME)}.</p>\n<pre>\n{RECORD}</pre>" in sent.page.read_text()


def what_ends_a_kept_records_fault_is_said_by_what_is_kept(sent: Sent) -> None:
    # A folder where the record is kept gives way to no record, so its removal alone is
    # named: a whole record is laid and fails to be kept, which is then the fault said, and
    # the folder stands.
    sent.came(RECORD[:60])
    sent.kept.mkdir()
    where = f"open-work-page: the last one kept is {sent.kept}: "
    unread = f"{NOT_WHOLE}, and {KEPT_UNREAD}: {NO_PLAIN_FILE}"
    folder = sent.run()
    told = f"open-work-page: {sent.record} can't be read: {unread}\n{where}{ENDS_NO_FILE}\n"
    assert (folder.returncode, folder.stderr) == (1, told)
    sent.came(RECORD)
    unkept = sent.run()
    cant = f"open-work-page: the record can't be kept at {sent.kept}: "
    assert (unkept.returncode, unkept.stdout, sent.kept.is_dir()) == (1, LAID, True)
    assert (unkept.stderr[: len(cant)], unkept.stderr.count("\n")) == (cant, 1)
    assert f"<pre>\n{RECORD}</pre>" in sent.page.read_text()
    # Removed under a record that is turned away, it leaves the record's own fault alone.
    sent.came(RECORD[:60])
    sent.kept.rmdir()
    alone = sent.run()
    told = f"open-work-page: {sent.record} can't be read: {NOT_WHOLE}\n"
    assert (alone.returncode, alone.stderr) == (1, told)
    # A clock set back leaves a whole record kept that is dated ahead of it, which no hand
    # made. Once the clock is within ten minutes of its date the kept record is read and
    # laid again.
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.record.unlink()
    ahead = int(time.time()) + AHEAD + 60
    os.utime(sent.kept, (ahead, ahead))
    back = sent.run()
    unread = f"it is not there, and {KEPT_UNREAD}: {AHEAD_OF_CLOCK}"
    told = f"open-work-page: {sent.record} can't be read: {unread}\n{where}{ENDS_AHEAD}\n"
    assert (back.returncode, back.stdout, back.stderr) == (1, NO_RECORD_LAID, told)
    reached = int(time.time()) + AHEAD - 60
    os.utime(sent.kept, (reached, reached))
    right = sent.run()
    assert (right.returncode, right.stderr) == (0, "")
    assert right.stdout == f"{KEPT_LAID}no record is at {sent.record}\n"
    assert f"<pre>\n{RECORD}</pre>" in sent.page.read_text()
    # A whole record kept in its place ends it too, with the time it came.
    os.utime(sent.kept, (ahead, ahead))
    sent.came(RECORD)
    assert (sent.run().returncode, sent.kept.stat().st_mtime) == (0, CAME)
    # Removing it ends it as well, and loses the last record: the page says none has come.
    # It is dated ahead afresh, since the passes above may have used up the first margin.
    sent.record.unlink()
    ahead = int(time.time()) + AHEAD + 60
    os.utime(sent.kept, (ahead, ahead))
    assert sent.run().stderr == told
    sent.kept.unlink()
    lost = sent.run()
    assert (lost.returncode, lost.stderr) == (0, "")
    assert NONE_CAME in sent.page.read_text()


def a_record_that_is_gone_has_stopped_coming(sent: Sent) -> None:
    sent.page.parent.mkdir()
    sent.kept.parent.mkdir()
    none = sent.run()
    gone = f"no record is at {sent.record}\n"
    assert (none.returncode, none.stderr) == (0, "")
    assert none.stdout == f"a page that shows no record is laid\n{gone}"
    assert NONE_CAME in sent.page.read_text()
    # One that came and is gone is shown as it came, with no word of one sent since.
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.record.unlink()
    after = sent.run()
    assert (after.returncode, after.stdout) == (0, f"{KEPT_STANDS}{gone}")
    last = int(time.time()) - STOPPED - 60
    os.utime(sent.kept, (last, last))
    assert sent.run().returncode == 0
    assert f"below came {said(last)}.{SINCE}</p>\n<pre>\n{RECORD}" in sent.page.read_text()


def a_record_the_page_shows_with_no_word_against_it_is_counted(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    assert sent.counted() == (49, False)
    # Each pass dates it, where the page stands too, so what reads it knows passes still run.
    sent.count.write_text(json.dumps({"heartbeat": 1, "items": 49, "stopped": False}))
    assert sent.run().stdout == STANDS
    assert sent.counted() == (49, False)
    # None and one are counts as any other is, and a record written before 17 December 2026
    # counts quests where one written since counts hyphae.
    lines = (("0 items in 0 hyphae", 0), ("1 item in 1 hypha", 1), ("7 items in 2 quests", 7))
    for line, items in lines:
        sent.came(f"OPEN WORK WITH NO LIVE OWNER: {line}\n{ENDS}")
        assert sent.run().returncode == 0
        assert sent.counted() == (items, False)
    # One that is gone is shown as it came, with no word against it, so that pass counts the
    # one kept, whatever the file said before it.
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.record.unlink()
    sent.count.write_text(json.dumps({"heartbeat": 1, "items": 7, "stopped": True}))
    assert sent.run().returncode == 0
    assert sent.counted() == (49, False)


def a_record_that_stopped_or_was_turned_away_is_not_counted(sent: Sent) -> None:
    # None came, so there is nothing to count and nothing that stopped.
    sent.page.parent.mkdir()
    sent.kept.parent.mkdir()
    assert sent.run().returncode == 0
    assert sent.counted() == (None, False)
    # One a minute past two hours old is said to have stopped, and its figure is not.
    sent.came(RECORD, at=int(time.time()) - STOPPED - 60)
    assert sent.run().returncode == 0
    assert sent.counted() == (None, True)
    # A kept one shown beside a fault of the one sent since is not counted either.
    sent.came(RECORD)
    assert sent.run().returncode == 0
    assert sent.counted() == (49, False)
    sent.came(RECORD.removesuffix("\n"))
    assert sent.run().returncode == 1
    assert sent.counted() == (None, False)


def a_first_line_that_is_no_count_of_open_work_gives_none(sent: Sent) -> None:
    lines = (
        "OPEN WORK: 49 items in 19 hyphae",
        "OPEN WORK WITH NO LIVE OWNER: 49 items",
        "OPEN WORK WITH NO LIVE OWNER: 4 9 items in 19 hyphae",
        "OPEN WORK WITH NO LIVE OWNER: -49 items in 19 hyphae",
        "OPEN WORK WITH NO LIVE OWNER: 49.5 items in 19 hyphae",
        "OPEN WORK WITH NO LIVE OWNER: \u0664\u0669 items in 19 hyphae",
        "OPEN WORK WITH NO LIVE OWNER: 1234567890 items in 19 hyphae",
        "OPEN WORK WITH NO LIVE OWNER: 49 items in 19 hyphae, about",
        " OPEN WORK WITH NO LIVE OWNER: 49 items in 19 hyphae",
        "",
    )
    for line in lines:
        sent.came(f"{line}\nOPEN WORK WITH NO LIVE OWNER: 49 items in 19 hyphae\n{ENDS}")
        assert sent.run().returncode == 0
        assert sent.counted() == (None, False), f"{line!r} was counted"


def a_count_that_cant_be_written_fails_the_pass(sent: Sent) -> None:
    sent.came(RECORD)
    sent.count.mkdir()
    ran = sent.run()
    told = f"open-work-page: the count can't be written at {sent.count}: "
    assert (ran.returncode, ran.stdout, ran.stderr[: len(told)]) == (1, LAID, told)
    assert f"<pre>\n{RECORD}</pre>" in sent.page.read_text()
    assert sorted(path.name for path in sent.root.iterdir()) == [
        "count.json",
        "kept",
        "open-work.txt",
        "site",
    ]
    # The record is kept all the same.
    assert sent.kept.read_text() == RECORD
    # One turned away since is said beside the count's fault, and one gone is still no fault.
    sent.came(RECORD[:60])
    ran = sent.run()
    first, second = ran.stderr.splitlines()
    unread = f"open-work-page: {sent.record} can't be read: {NOT_WHOLE}"
    assert (ran.returncode, first[: len(told)], second) == (1, told, unread)
    sent.record.unlink()
    ran = sent.run()
    (only,) = ran.stderr.splitlines()
    assert (ran.returncode, only[: len(told)]) == (1, told)
    assert ran.stdout.splitlines()[-1] == f"no record is at {sent.record}"


def a_record_turned_away_with_none_kept_is_said_beside_a_count_unwritten(sent: Sent) -> None:
    sent.came(RECORD[:60])
    sent.count.mkdir()
    ran = sent.run()
    told = f"open-work-page: the count can't be written at {sent.count}: "
    first, second = ran.stderr.splitlines()
    unread = f"open-work-page: {sent.record} can't be read: {NOT_WHOLE}"
    assert (ran.returncode, first[: len(told)], second) == (1, told, unread)


def a_record_that_cant_be_kept_is_laid_and_fails_the_pass(sent: Sent) -> None:
    sent.came(RECORD)
    sent.kept.mkdir()
    ran = sent.run()
    told = f"open-work-page: the record can't be kept at {sent.kept}: "
    assert (ran.returncode, ran.stdout, ran.stderr[: len(told)]) == (1, LAID, told)
    assert f"<pre>\n{RECORD}</pre>" in sent.page.read_text()
    assert sorted(path.name for path in sent.kept.parent.iterdir()) == ["open-work.txt"]
    # The page shows it with no word against it, so it is counted all the same.
    assert sent.counted() == (49, False)


def a_record_unkept_and_a_count_unwritten_are_both_said(sent: Sent) -> None:
    sent.came(RECORD)
    sent.kept.mkdir()
    sent.count.mkdir()
    ran = sent.run()
    unkept = f"open-work-page: the record can't be kept at {sent.kept}: "
    untold = f"open-work-page: the count can't be written at {sent.count}: "
    first, second = ran.stderr.splitlines()
    assert (ran.returncode, ran.stdout) == (1, LAID)
    assert (first[: len(unkept)], second[: len(untold)]) == (unkept, untold)
    assert f"<pre>\n{RECORD}</pre>" in sent.page.read_text()


def a_record_that_is_a_link_is_not_followed(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    private = sent.root / "private"
    private.write_text(f"kept here\n{ENDS}")
    sent.record.unlink()
    sent.record.symlink_to(private)
    sent.turned_away(A_LINK)
    assert sent.page.read_text().count("kept here") == 0


def a_record_that_is_no_plain_file_is_not_waited_on(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.record.unlink()
    os.mkfifo(sent.record)
    sent.turned_away(NO_PLAIN_FILE)
    sent.record.unlink()
    sent.record.mkdir()
    sent.turned_away(NO_PLAIN_FILE)
    # What can't be opened at all is turned away in the kernel's words for it.
    sent.record.rmdir()
    with socket.socket(socket.AF_UNIX) as held:
        held.bind(str(sent.record))
        sent.turned_away("No such device or address")


def a_record_too_large_is_turned_away(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    most = "x" * (MOST_READ - len(ENDS) - 1)
    sent.came(f"x{most}\n{ENDS}")
    sent.turned_away("it is larger than a record of open work is")
    sent.came(f"{most}\n{ENDS}")
    assert sent.run().returncode == 0
    assert sent.page.read_text().count(most) == 1
    # Kept as it came, byte for byte, so what is no text is no larger kept than sent.
    sent.came(b"\xff" * len(most) + f"\n{ENDS}".encode())
    assert (sent.run().returncode, sent.kept.stat().st_size) == (0, MOST_READ)


def a_record_dated_before_any_came_or_ahead_of_the_clock_is_turned_away(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.came(RECORD, at=TOO_EARLY)
    sent.turned_away("it is dated before any record came")
    # A minute past what a clock may be off by, and a minute short of it.
    ahead = int(time.time()) + AHEAD
    sent.came(RECORD, at=ahead + 60)
    sent.turned_away("it is dated ahead of this machine's clock")
    sent.came(RECORD, at=ahead - 60)
    assert (sent.run().returncode, sent.kept.stat().st_mtime) == (0, ahead - 60)
    sent.came(RECORD, at=TOO_EARLY + 1)
    assert sent.run().returncode == 0
    assert f"below came {said(TOO_EARLY + 1)}.{SINCE}</p>" in sent.page.read_text()


def a_link_laid_where_the_page_goes_is_replaced(sent: Sent) -> None:
    sent.came(RECORD)
    private = sent.root / "private"
    private.write_text("kept here\n")
    sent.page.symlink_to(private)
    assert sent.run().returncode == 0
    assert (sent.page.is_symlink(), private.read_text()) == (False, "kept here\n")
    assert f"<pre>\n{RECORD}</pre>" in sent.page.read_text()
    # A link to the very page it would write is a link still, and is replaced too.
    sent.page.rename(private)
    sent.page.symlink_to(private)
    assert (sent.run().stdout, sent.page.is_symlink()) == (LAID, False)


def what_a_stopped_pass_left_is_cleared_and_never_written_through(sent: Sent) -> None:
    sent.came(RECORD)
    private = sent.root / "private"
    private.write_text("kept here\n")
    (sent.page.parent / ".index.html.new").symlink_to(private)
    assert sent.run().returncode == 0
    assert private.read_text() == "kept here\n"
    assert sorted(path.name for path in sent.page.parent.iterdir()) == ["index.html"]


def a_page_that_cant_be_written_leaves_nothing_beside_it(sent: Sent) -> None:
    sent.came(RECORD)
    sent.page.mkdir()
    ran = sent.run()
    assert (ran.returncode, ran.stderr[: len(UNWRITTEN)]) == (1, UNWRITTEN)
    assert sorted(path.name for path in sent.page.parent.iterdir()) == ["index.html"]


def no_folder_for_the_page_is_a_failure_that_says_so(sent: Sent) -> None:
    sent.came(RECORD)
    sent.page.parent.rmdir()
    gone = sent.run()
    assert (gone.returncode, gone.stderr[: len(UNWRITTEN)]) == (1, UNWRITTEN)
    made = "the account's tmpfiles rules make it, at a login or by systemd-tmpfiles --user --create"
    assert gone.stderr.count(f"({sent.page.parent} is not there: {made})") == 1


def a_second_line_that_counts_the_driving_or_active_among_them_is_said(sent: Sent) -> None:
    # A record that writes no such line is counted as it was, and says none of them.
    sent.came(RECORD)
    assert sent.run().returncode == 0
    assert sent.part() == (49, None)
    # None, one, some and all of them are each a count. The wholes are ones a part read as
    # words, or a whole of none read as no whole, would be weighed against wrongly.
    for whole, among, active in (
        ("49 items in 19 hyphae", "0 items in 0 hyphae", 0),
        ("49 items in 19 hyphae", "1 item in 1 hypha", 1),
        ("49 items in 19 hyphae", "19 items in 3 hyphae", 19),
        ("49 items in 19 hyphae", "49 items in 19 hyphae", 49),
        ("100 items in 30 hyphae", "99 items in 9 hyphae", 99),
        ("10 items in 10 hyphae", "9 items in 9 hyphae", 9),
        ("0 items in 0 hyphae", "0 items in 0 hyphae", 0),
    ):
        opens = f"OPEN WORK WITH NO LIVE OWNER: {whole}\n{PART}{among}\n"
        sent.came(f"{opens}\n{ENDS}")
        ran = sent.run()
        assert (ran.returncode, ran.stdout) == (0, LAID), f"{among!r} of {whole!r} was refused"
        assert sent.part() == (int(whole.split()[0]), active), f"{among!r} was not said"
        assert opens in sent.page.read_text()
    # A record an older writer left on a machine still says its part.
    older = "OPEN WORK WITH NO LIVE OWNER: 49 items in 19 quests"
    sent.came(f"{older}\n{PART_BEFORE}19 items in 3 quests\n\n{ENDS}")
    assert sent.run().returncode == 0
    assert sent.part() == (49, 19), "an older writer's second line was not said"


def a_second_line_that_is_no_part_of_the_first_gives_none_and_is_said(sent: Sent) -> None:
    lines = (
        "APICAL OR VEGETATIVE: 19 items in 3 hyphae",
        f"{PART}19 items",
        f"{PART}1 9 items in 3 hyphae",
        f"{PART}-19 items in 3 hyphae",
        f"{PART}19.5 items in 3 hyphae",
        f"{PART}\u0661\u0669 items in 3 hyphae",
        f"{PART}19 items in 3 hyphae, about",
        f" {PART}19 items in 3 hyphae",
        # A part past its whole, in items or in quests, is no part of it.
        f"{PART}50 items in 19 hyphae",
        f"{PART}19 items in 20 hyphae",
        # Nor is one that no count of quests could be: more of them than items, or items in none.
        f"{PART}3 items in 4 hyphae",
        f"{PART}19 items in 0 hyphae",
        f"{PART}0 items in 3 hyphae",
    )
    for line in lines:
        sent.came(f"{COUNTED}\n{line}\n{PART}19 items in 3 hyphae\n{ENDS}")
        ran = sent.run()
        assert (ran.returncode, ran.stdout) == (0, f"{LAID}{NO_PART}"), f"{line!r} went unsaid"
        assert sent.part() == (49, None), f"{line!r} was said"
    # A whole of none has no part but none.
    sent.came(f"OPEN WORK WITH NO LIVE OWNER: 0 items in 0 hyphae\n{PART}1 item in 1 hypha\n{ENDS}")
    assert sent.run().stdout == f"3 lines laid as a page\n{NO_PART}"
    assert sent.part() == (0, None)
    # It is said each pass it stands, where the page isn't written again.
    assert sent.run().stdout == f"the page stands: 3 lines\n{NO_PART}"


def no_part_is_said_of_a_record_that_gives_no_count(sent: Sent) -> None:
    among = f"{PART}19 items in 3 hyphae"
    # None came, so there is no count and no part of one.
    sent.page.parent.mkdir()
    sent.kept.parent.mkdir()
    assert sent.run().returncode == 0
    assert sent.part() == (None, None)
    # A first line that is no count leaves the second unread, whatever it says, and unsaid.
    sent.came(f"OPEN WORK: 49 items in 19 hyphae\n{among}\n{ENDS}")
    ran = sent.run()
    assert (ran.returncode, ran.stdout) == (0, "3 lines laid as a page\n")
    assert sent.part() == (None, None)
    # A record that ends at its first line says that line's count and no part of it, and
    # nothing is said of a second line it never wrote.
    sent.came(f"{COUNTED}\n{ENDS}")
    ran = sent.run()
    assert (ran.returncode, ran.stdout) == (0, "2 lines laid as a page\n")
    assert sent.part() == (49, None)
    # One turned away says neither, though the one kept and shown beside it counts both.
    sent.came(f"{COUNTED}\n{among}\n{ENDS}")
    assert sent.run().returncode == 0
    assert sent.part() == (49, 19)
    sent.came(f"{COUNTED}\n{among}\n")
    assert sent.run().returncode == 1
    assert sent.part() == (None, None)
    # One that stopped coming says neither figure.
    sent.came(f"{COUNTED}\n{among}\n{ENDS}", at=int(time.time()) - STOPPED - 60)
    assert sent.run().returncode == 0
    assert (sent.part(), sent.counted()) == ((None, None), (None, True))
    # One whole and in time says both again.
    sent.came(f"{COUNTED}\n{among}\n{ENDS}")
    assert sent.run().returncode == 0
    assert sent.part() == (49, 19)


def a_record_shown_with_no_word_against_it_says_its_part_as_its_count(sent: Sent) -> None:
    whole = f"{COUNTED}\n{PART}19 items in 3 hyphae\n{ENDS}"
    # One that is gone is shown as it came, so that pass says the part of the one kept.
    sent.came(whole)
    assert sent.run().returncode == 0
    sent.record.unlink()
    sent.count.write_text(json.dumps({"heartbeat": 1, "items": 7, "active": 7, "stopped": True}))
    assert sent.run().returncode == 0
    assert sent.part() == (49, 19)
    # One that can't be kept is laid and fails the pass, and says both all the same.
    sent.kept.unlink()
    sent.kept.mkdir()
    sent.came(whole)
    assert sent.run().returncode == 1
    assert sent.part() == (49, 19)


def main() -> None:
    """Run every case against the program named, each over a folder of its own."""
    cases = [
        a_record_is_laid_as_a_page_that_says_when_it_came,
        what_a_record_holds_is_shown_and_never_run,
        control_and_format_characters_are_left_out,
        a_record_that_is_no_text_is_still_laid,
        a_page_nobody_changed_is_not_written_again,
        a_record_that_stopped_coming_is_said_to_have,
        a_record_caught_half_written_or_empty_is_turned_away,
        a_record_turned_away_shows_the_last_whole_one_and_how_old_it_is,
        a_record_turned_away_with_none_kept_lays_a_page_that_says_why,
        a_kept_record_that_cant_be_read_is_said_beside_the_records_own_fault,
        what_ends_a_kept_records_fault_is_said_by_what_is_kept,
        a_record_that_is_gone_has_stopped_coming,
        a_record_the_page_shows_with_no_word_against_it_is_counted,
        a_record_that_stopped_or_was_turned_away_is_not_counted,
        a_first_line_that_is_no_count_of_open_work_gives_none,
        a_second_line_that_counts_the_driving_or_active_among_them_is_said,
        a_second_line_that_is_no_part_of_the_first_gives_none_and_is_said,
        no_part_is_said_of_a_record_that_gives_no_count,
        a_record_shown_with_no_word_against_it_says_its_part_as_its_count,
        a_count_that_cant_be_written_fails_the_pass,
        a_record_that_cant_be_kept_is_laid_and_fails_the_pass,
        a_record_unkept_and_a_count_unwritten_are_both_said,
        a_record_turned_away_with_none_kept_is_said_beside_a_count_unwritten,
        a_record_that_is_a_link_is_not_followed,
        a_record_that_is_no_plain_file_is_not_waited_on,
        a_record_too_large_is_turned_away,
        a_record_dated_before_any_came_or_ahead_of_the_clock_is_turned_away,
        a_link_laid_where_the_page_goes_is_replaced,
        what_a_stopped_pass_left_is_cleared_and_never_written_through,
        a_page_that_cant_be_written_leaves_nothing_beside_it,
        no_folder_for_the_page_is_a_failure_that_says_so,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Sent(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
