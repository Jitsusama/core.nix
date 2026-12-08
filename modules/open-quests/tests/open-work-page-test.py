"""Run open-work-page over a record as another machine sends it, for checks.nix.

Each case lays a record in a folder, runs the program as its timer does, and reads the page.

usage: open-work-page-test.py OPEN-WORK-PAGE
"""

from __future__ import annotations

import os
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
# A time past the last year a clock tells.
NO_TIME = 10**12
ENDS = "End of the record.\n"
RECORD = f"OPEN WORK WITH NO LIVE OWNER: 49 items in 19 quests\n\n  1. What you type in\n{ENDS}"
NOT_WHOLE = "it does not end as a whole record does"
UNWRITTEN = "open-work-page: the page can't be written: "
SINCE = "no record has come since "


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

    def came(self, words: str | bytes, at: int = CAME) -> None:
        """Lay a record as it comes, at the time the cases know unless another is given."""
        holds = words.encode() if isinstance(words, str) else words
        self.record.write_bytes(holds)
        os.utime(self.record, (at, at))
        self.page.parent.mkdir(exist_ok=True)

    def run(self) -> subprocess.CompletedProcess[str]:
        """Run a pass, as the timer does, in a place whose clock is the cases' own."""
        asked = [self.program, "lay", "--from", str(self.record), "--into", str(self.page.parent)]
        return subprocess.run(
            asked,
            capture_output=True,
            text=True,
            check=False,
            timeout=LONGEST,
            env={**os.environ, "TZ": "UTC"},
        )

    def turned_away(self, why: str) -> None:
        """Run a pass that lays nothing, says why, and leaves the first record's page."""
        ran = self.run()
        told = f"open-work-page: no page is laid: {self.record} can't be read: {why}\n"
        assert (ran.returncode, ran.stdout, ran.stderr) == (1, "", told)
        assert f"<pre>\n{RECORD}</pre>" in self.page.read_text()


def a_record_is_laid_as_a_page_that_says_when_it_came(sent: Sent) -> None:
    sent.came(RECORD)
    ran = sent.run()
    page = sent.page.read_text()
    told = f"The record below is kept on another machine, and came to this one {said(CAME)}."
    assert (ran.returncode, ran.stdout) == (0, "4 lines laid as a page\n")
    assert f"<body>\n<p>{told}</p>\n<pre>\n{RECORD}</pre>\n</body>\n</html>\n" in page
    assert page[:16] == "<!doctype html>\n"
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
    assert f"<pre>\na[31mbcdef\tg\n{ENDS}</pre>" in sent.page.read_text()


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
    assert (again.returncode, again.stdout) == (0, "the page stands: 4 lines\n")
    assert (sent.page.stat().st_ino, sent.page.stat().st_mtime) == (first.st_ino, CAME)
    # A record that came again with the same words is another record: the page says when.
    os.utime(sent.record, (CAME + 300, CAME + 300))
    assert sent.run().stdout == "4 lines laid as a page\n"
    assert f"came to this one {said(CAME + 300)}.</p>" in sent.page.read_text()
    assert sorted(path.name for path in sent.page.parent.iterdir()) == ["index.html"]


def a_record_that_stopped_coming_is_said_to_have(sent: Sent) -> None:
    last = CAME - STOPPED
    sent.came(RECORD, at=last)
    ran = sent.run()
    since = " None has come since, so what it says may no longer be so."
    assert f"came to this one {said(last)}.{since}</p>" in sent.page.read_text()
    assert (ran.returncode, ran.stdout.splitlines()[0]) == (0, "4 lines laid as a page")
    assert ran.stdout.splitlines()[1][: len(SINCE)] == SINCE
    # One twenty minutes short of two hours old is still coming.
    sent.came(RECORD, at=last + 1800)
    assert sent.run().stdout == "4 lines laid as a page\n"
    assert sent.page.read_text().count("None has come since") == 0


def a_record_caught_half_written_or_empty_is_turned_away(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    for half in (RECORD[:60], "", RECORD.rstrip("\n"), RECORD + "more\n"):
        sent.came(half)
        sent.turned_away(NOT_WHOLE)


def a_record_that_is_a_link_is_not_followed(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    private = sent.root / "private"
    private.write_text(f"kept here\n{ENDS}")
    sent.record.unlink()
    sent.record.symlink_to(private)
    ran = sent.run()
    assert (ran.returncode, "open-work-page: no page is laid:" in ran.stderr) == (1, True)
    assert sent.page.read_text().count("kept here") == 0
    assert f"<pre>\n{RECORD}</pre>" in sent.page.read_text()


def a_record_that_is_no_plain_file_is_not_waited_on(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.record.unlink()
    os.mkfifo(sent.record)
    sent.turned_away("it is no plain file")
    sent.record.unlink()
    sent.record.mkdir()
    sent.turned_away("it is no plain file")


def a_record_too_large_leaves_the_last_page_standing(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    most = "x" * (MOST_READ - len(ENDS))
    sent.came(f"x{most}{ENDS}")
    sent.turned_away("it is larger than a record of open work is")
    sent.came(f"{most}{ENDS}")
    assert sent.run().returncode == 0
    assert sent.page.read_text().count(most) == 1


def a_record_whose_time_no_clock_tells_is_turned_away(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.came(RECORD, at=NO_TIME)
    if sent.record.stat().st_mtime != NO_TIME:
        # This folder's disk keeps no time so far off, so no record here can come at one.
        print("    (this disk keeps no such time)")
        return
    sent.turned_away("no clock tells the time it came")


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
    assert (sent.run().stdout, sent.page.is_symlink()) == ("4 lines laid as a page\n", False)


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


def no_record_and_no_folder_are_each_a_failure_that_says_why(sent: Sent) -> None:
    sent.page.parent.mkdir()
    none = sent.run()
    told = f"open-work-page: no page is laid: {sent.record} can't be read: "
    assert (none.returncode, none.stderr) == (1, f"{told}No such file or directory\n")
    assert list(sent.page.parent.iterdir()) == []
    sent.came(RECORD)
    sent.page.parent.rmdir()
    gone = sent.run()
    assert (gone.returncode, gone.stderr[: len(UNWRITTEN)]) == (1, UNWRITTEN)
    assert gone.stderr.count(f"({sent.page.parent} is not there)") == 1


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
        a_record_that_is_a_link_is_not_followed,
        a_record_that_is_no_plain_file_is_not_waited_on,
        a_record_too_large_leaves_the_last_page_standing,
        a_record_whose_time_no_clock_tells_is_turned_away,
        a_link_laid_where_the_page_goes_is_replaced,
        what_a_stopped_pass_left_is_cleared_and_never_written_through,
        a_page_that_cant_be_written_leaves_nothing_beside_it,
        no_record_and_no_folder_are_each_a_failure_that_says_why,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Sent(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
