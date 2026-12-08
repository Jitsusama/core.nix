"""Run open-work-page over a record as another machine sends it, for checks.nix.

Each case lays a record in a folder, runs the program as its timer does, and reads the page.

usage: open-work-page-test.py OPEN-WORK-PAGE
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

# The seconds a pass may take here; the timer gives it a minute.
LONGEST = 30
# The largest record that is laid, as the program has it.
MOST_READ = 1024 * 1024
# When the record of the cases came: noon on 8 December 2026, as the page says a time.
CAME = 1796731200
RECORD = "OPEN WORK WITH NO LIVE OWNER: 49 items in 19 quests\n\n  1. What you type in\n"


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

    def came(self, words: str | bytes) -> None:
        """Lay a record as it comes, at the time the cases know."""
        holds = words.encode() if isinstance(words, str) else words
        self.record.write_bytes(holds)
        os.utime(self.record, (CAME, CAME))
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


def a_record_is_laid_as_a_page_that_says_when_it_came(sent: Sent) -> None:
    sent.came(RECORD)
    ran = sent.run()
    page = sent.page.read_text()
    assert (ran.returncode, ran.stdout) == (0, "3 lines laid as a page\n")
    assert f"<pre>{RECORD}</pre>" in page
    assert "came to this one Tue 8 Dec 12:00 UTC.</p>" in page
    assert (page[:16], page[-16:]) == ("<!doctype html>\n", "</body>\n</html>\n")


def what_a_record_holds_is_shown_and_never_run(sent: Sent) -> None:
    sent.came("1 < 2 & \"so\" <script>alert('x')</script>\n</pre><img src=x onerror=y>\n")
    assert sent.run().returncode == 0
    page = sent.page.read_text()
    shown = page[page.index("<pre>") :]
    assert (
        "<pre>1 &lt; 2 &amp; &quot;so&quot; &lt;script&gt;alert(&#x27;x&#x27;)&lt;/script&gt;\n"
        "&lt;/pre&gt;&lt;img src=x onerror=y&gt;\n</pre>\n</body>" in shown
    )
    # Nothing in the page runs or is fetched: it holds no element past its own few, and
    # says so to the browser.
    assert (page.count("<script"), page.count("<img"), page.count("</pre>")) == (0, 0, 1)
    assert "content=\"default-src 'none'; style-src 'unsafe-inline'\"" in page


def what_shows_as_nothing_is_left_out(sent: Sent) -> None:
    # An escape that steers a terminal, a mark that turns a line about, one of no width, and
    # a separator a page breaks a line at; a tab and a line's end stay.
    sent.came("a\x1b[31mb\u202ec\u200bd\u2028e\tf\n")
    assert sent.run().returncode == 0
    assert "<pre>a[31mbcde\tf\n</pre>" in sent.page.read_text()


def a_record_that_is_no_text_is_still_laid(sent: Sent) -> None:
    sent.came(b"open \xff work\n")
    assert sent.run().returncode == 0
    assert "<pre>open \ufffd work\n</pre>" in sent.page.read_text()


def a_page_nobody_changed_is_not_written_again(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    first = sent.page.stat()
    os.utime(sent.page, (CAME, CAME))
    again = sent.run()
    assert (again.returncode, again.stdout) == (0, "the page stands: 3 lines\n")
    assert (sent.page.stat().st_ino, sent.page.stat().st_mtime) == (first.st_ino, CAME)
    # A record that came again with the same words is another record: the page says when.
    os.utime(sent.record, (CAME + 1800, CAME + 1800))
    assert sent.run().stdout == "3 lines laid as a page\n"
    assert "came to this one Tue 8 Dec 12:30 UTC.</p>" in sent.page.read_text()
    assert sorted(path.name for path in sent.page.parent.iterdir()) == ["index.html"]


def a_record_that_is_a_link_is_not_followed(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    private = sent.root / "private"
    private.write_text("kept here\n")
    sent.record.unlink()
    sent.record.symlink_to(private)
    ran = sent.run()
    assert ran.returncode == 1
    assert "open-work-page: no page is laid:" in ran.stderr
    assert "kept here" not in sent.page.read_text()
    assert f"<pre>{RECORD}</pre>" in sent.page.read_text()


def a_record_that_is_no_plain_file_is_not_waited_on(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.record.unlink()
    os.mkfifo(sent.record)
    ran = sent.run()
    assert (ran.returncode, "it is no plain file" in ran.stderr) == (1, True)
    assert f"<pre>{RECORD}</pre>" in sent.page.read_text()


def a_record_too_large_leaves_the_last_page_standing(sent: Sent) -> None:
    sent.came(RECORD)
    assert sent.run().returncode == 0
    sent.came("x" * (MOST_READ + 1))
    ran = sent.run()
    assert (ran.returncode, "it is larger than a record of open work is" in ran.stderr) == (1, True)
    assert f"<pre>{RECORD}</pre>" in sent.page.read_text()
    sent.came("x" * MOST_READ)
    assert sent.run().returncode == 0
    assert "x" * MOST_READ in sent.page.read_text()


def a_link_laid_where_the_page_goes_is_replaced(sent: Sent) -> None:
    sent.came(RECORD)
    private = sent.root / "private"
    private.write_text("kept here\n")
    sent.page.symlink_to(private)
    assert sent.run().returncode == 0
    assert (sent.page.is_symlink(), private.read_text()) == (False, "kept here\n")
    assert f"<pre>{RECORD}</pre>" in sent.page.read_text()


def no_record_and_no_folder_are_each_a_failure_that_says_why(sent: Sent) -> None:
    sent.page.parent.mkdir()
    none = sent.run()
    assert (none.returncode, "can't be read: No such file or directory" in none.stderr) == (
        1,
        True,
    )
    assert list(sent.page.parent.iterdir()) == []
    sent.came(RECORD)
    sent.page.parent.rmdir()
    gone = sent.run()
    assert (gone.returncode, "the page can't be written" in gone.stderr) == (1, True)
    assert f"({sent.page.parent} is not there)" in gone.stderr


def main() -> None:
    """Run every case against the program named, each over a folder of its own."""
    cases = [
        a_record_is_laid_as_a_page_that_says_when_it_came,
        what_a_record_holds_is_shown_and_never_run,
        what_shows_as_nothing_is_left_out,
        a_record_that_is_no_text_is_still_laid,
        a_page_nobody_changed_is_not_written_again,
        a_record_that_is_a_link_is_not_followed,
        a_record_that_is_no_plain_file_is_not_waited_on,
        a_record_too_large_leaves_the_last_page_standing,
        a_link_laid_where_the_page_goes_is_replaced,
        no_record_and_no_folder_are_each_a_failure_that_says_why,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as root:
            case(Sent(sys.argv[1], Path(root)))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
