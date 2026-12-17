# The check that every bound on how long a test's step took allows for how
# busy the host is: every-timed-step-allows-for-load.py, beside this, says
# what counts. It's core's alone, unlike the rules beside it, since its way
# through in Rust is core's own test-pace crate, named by path. It first
# sees the rule judge a planted tree, a Rust test and a Python one, and name
# just the bounds held at idle, past a paced one in each language, a bound
# named in a comment, and a Python window of quiet its loop starts again.
{
  lib,
  python3,
  runCommandLocal,
  writeText,
}:
let
  # The planted Rust test, one shape of bound each, under the tests folder
  # the rule reads.
  rust = writeText "steps.rs" ''
    // The planted tree's Rust test, one shape of bound each: held under, held
    // past in an `if`, paced, and named in a comment.
    use std::time::{Duration, Instant};

    fn held_under() {
        let began = Instant::now();
        assert!(began.elapsed() < Duration::from_secs(2));
    }

    fn held_past_in_an_if() {
        let began = Instant::now();
        if began.elapsed() > Duration::from_secs(2) {
            panic!("it took too long");
        }
    }

    fn paced() {
        let began = test_pace::Timed::start();
        assert!(began.within(Duration::from_secs(2)));
    }

    fn named_in_a_comment() {
        // began.elapsed() < Duration::from_secs(2) once bounded it.
    }
  '';
  # The planted Python test: a window of quiet is read from the clock again
  # as its loop starts it over, so it isn't counted, but a time read once
  # is, though another function reads one of its name again, and so is one
  # read twice for two steps in a row, read afresh at each turn of a loop
  # timing a step a turn, or read again only in a helper nested in the loop.
  python = writeText "steps-test.py" ''
    """The planted tree's Python test, one shape of bound each."""

    import time


    def held_under():
        began = time.monotonic()
        assert time.monotonic() - began < 2


    def paced():
        began = time.perf_counter()
        assert time.perf_counter() - began < 2 * vm_helpers.pace(vm_helpers.busyness())


    def until_a_deadline(ready):
        began = time.monotonic()
        while time.monotonic() - began < 10:
            if ready():
                return


    def until_still(rows):
        seen, still_since = rows(), time.monotonic()
        while time.monotonic() - still_since < 1:
            if (now := rows()) != seen:
                seen, still_since = now, time.monotonic()


    def read_once_where_another_function_reads_it_again():
        still_since = time.monotonic()
        assert time.monotonic() - still_since < 1


    def two_steps_timed_with_one_name(open_it, close_it):
        began = time.monotonic()
        open_it()
        assert time.monotonic() - began < 2
        began = time.monotonic()
        close_it()
        assert time.monotonic() - began < 2


    def a_step_a_turn(steps):
        for step in steps:
            began = time.monotonic()
            step()
            assert time.monotonic() - began < 2


    def beside_a_helper_reading_its_name(step):
        began = time.monotonic()
        while True:
            def helper():
                began = time.monotonic()
                return began
            step(helper)
            assert time.monotonic() - began < 2
  '';
  # What the rule says of the planted tree: its bounds held at idle alone.
  said = writeText "said" ''
    tests/steps-test.py holds 7 bounds at idle, 0 of them waiting: start the step with test_pace::Timed::start() and judge it with its within, or in Python multiply the bound by vm_helpers.pace(vm_helpers.busyness()). Where the wrong behaviour takes a fixed time, hold the bound short of it (Timed::start().short_of(wrong)), or it passes the wrong one when busy.
      tests/steps-test.py:8: assert time.monotonic() - began < 2
      tests/steps-test.py:18: while time.monotonic() - began < 10:
      tests/steps-test.py:32: assert time.monotonic() - still_since < 1
      tests/steps-test.py:38: assert time.monotonic() - began < 2
      tests/steps-test.py:41: assert time.monotonic() - began < 2
      tests/steps-test.py:48: assert time.monotonic() - began < 2
      tests/steps-test.py:58: assert time.monotonic() - began < 2
    tests/steps.rs holds 2 bounds at idle, 0 of them waiting: start the step with test_pace::Timed::start() and judge it with its within, or in Python multiply the bound by vm_helpers.pace(vm_helpers.busyness()). Where the wrong behaviour takes a fixed time, hold the bound short of it (Timed::start().short_of(wrong)), or it passes the wrong one when busy.
      tests/steps.rs:7: assert!(began.elapsed() < Duration::from_secs(2));
      tests/steps.rs:12: if began.elapsed() > Duration::from_secs(2) {
  '';
in
{
  # The repository's tree, as its flake sees it.
  src,
  # How many bounds at idle each test file held before the rule, while each
  # comes to allow for the host's pace. The check fails on a file holding
  # more, and on one holding fewer until its count is lowered.
  waiting ? { },
  name ? "every-timed-step-allows-for-load",
}:
# Kept in Nix because its lines only lay out store paths Nix names (the
# planted tests, the rule and the tree) and run the rule twice; the rule
# itself lives in every-timed-step-allows-for-load.py.
runCommandLocal name { } ''
  mkdir -p planted/tests
  cp ${rust} planted/tests/steps.rs
  cp ${python} planted/tests/steps-test.py
  echo '{}' > none.json
  if ${lib.getExe python3} ${./every-timed-step-allows-for-load.py} planted none.json 2> heard; then
    echo "every-timed-step-allows-for-load passed a planted tree holding bounds at idle" >&2
    exit 1
  fi
  diff ${said} heard
  ${lib.getExe python3} ${./every-timed-step-allows-for-load.py} ${import ../lib/as-stored.nix src} ${writeText "waiting.json" (builtins.toJSON waiting)}
  touch $out
''
