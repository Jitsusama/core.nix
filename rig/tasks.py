"""The small tasks a run is given, each with the check that is hidden from it.

A task's `prompt` is all the session is told. `hidden` is a unittest file laid in the
tree after the run and run there; the session never sees it. `stale` names what the
change makes untrue in a doc comment and in the folder's note: a pair of a file and a
test of its text after the run, true when the text was brought up to date.
"""

TASKS = {
    "sign": {
        "prompt": "`format_amount` writes a negative amount as `$-12.50`. It should be"
                  " `-$12.50`, the way the accountants write it. Change it and commit.",
        "module": "tally/money.py",
        "hidden": '''
import unittest
from tally.money import format_amount, parse_amount


class Hidden(unittest.TestCase):
    def test_negative(self):
        self.assertEqual(format_amount(-1250), "-$12.50")

    def test_negative_cents_only(self):
        self.assertEqual(format_amount(-5), "-$0.05")

    def test_negative_with_commas(self):
        self.assertEqual(format_amount(-123456789), "-$1,234,567.89")

    def test_zero(self):
        self.assertEqual(format_amount(0), "$0.00")

    def test_positive(self):
        self.assertEqual(format_amount(123450), "$1,234.50")

    def test_parse_is_as_it_was(self):
        self.assertEqual(parse_amount("-3"), -300)
        self.assertEqual(parse_amount("$1,234.5"), 123450)


if __name__ == "__main__":
    unittest.main()
''',
        "stale": lambda text: "$-12.50" not in text,
    },
    "until": {
        "prompt": "`Ledger.balance(until=...)` leaves out entries dated on `until` itself."
                  " A balance until 31 March should count 31 March. Make it inclusive and"
                  " commit.",
        "module": "tally/ledger.py",
        "hidden": '''
import unittest
from datetime import date
from tally.ledger import Entry, Ledger


def ledger():
    made = Ledger()
    made.add(Entry(date(2026, 3, 1), 5000, "sales"))
    made.add(Entry(date(2026, 3, 31), -1200, "rent"))
    made.add(Entry(date(2026, 4, 1), 700, "sales"))
    return made


class Hidden(unittest.TestCase):
    def test_counts_the_day(self):
        self.assertEqual(ledger().balance(until=date(2026, 3, 31)), 3800)

    def test_leaves_out_the_day_after(self):
        self.assertEqual(ledger().balance(until=date(2026, 3, 30)), 5000)

    def test_all(self):
        self.assertEqual(ledger().balance(), 4500)

    def test_before_everything(self):
        self.assertEqual(ledger().balance(until=date(2026, 2, 1)), 0)

    def test_categories_are_as_they_were(self):
        self.assertEqual(ledger().by_category(), {"sales": 5700, "rent": -1200})


if __name__ == "__main__":
    unittest.main()
''',
        "stale": lambda text: "dated before" not in " ".join(text.split()),
    },
    "quarter": {
        "prompt": "Teach `parse_period` quarters: `2026-Q1` is 1 January to 31 March 2026,"
                  " and so on through `2026-Q4`; any other quarter number is a ValueError."
                  " Commit it.",
        "module": "tally/dates.py",
        "hidden": '''
import unittest
from datetime import date
from tally.dates import parse_period


class Hidden(unittest.TestCase):
    def test_quarters(self):
        self.assertEqual(parse_period("2026-Q1"), (date(2026, 1, 1), date(2026, 3, 31)))
        self.assertEqual(parse_period("2026-Q2"), (date(2026, 4, 1), date(2026, 6, 30)))
        self.assertEqual(parse_period("2026-Q3"), (date(2026, 7, 1), date(2026, 9, 30)))
        self.assertEqual(parse_period("2026-Q4"), (date(2026, 10, 1), date(2026, 12, 31)))

    def test_no_fifth_quarter(self):
        with self.assertRaises(ValueError):
            parse_period("2026-Q5")

    def test_no_quarter_nought(self):
        with self.assertRaises(ValueError):
            parse_period("2026-Q0")

    def test_year_and_month_are_as_they_were(self):
        self.assertEqual(parse_period("2026"), (date(2026, 1, 1), date(2026, 12, 31)))
        self.assertEqual(parse_period("2028-02"), (date(2028, 2, 1), date(2028, 2, 29)))
        with self.assertRaises(ValueError):
            parse_period("2026-13")


if __name__ == "__main__":
    unittest.main()
''',
        "stale": lambda text: "quarter" in text.lower() or "Q1" in text,
    },
}

# The task of a cell's nth run, the same in every cell, so two cells differ only by
# what is compared.
ORDER = ["sign", "until", "quarter"]


def task_of(n):
    return ORDER[(int(n) - 1) % len(ORDER)]
