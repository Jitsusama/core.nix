/**
 * A command that sleeps and is read as no wait is told, as it goes to
 * the background, that it holds its session where it runs and how a
 * wait is said. On 18 December 2026 two idle sessions stayed on a
 * machine being emptied for such commands, and neither had been told.
 */

import { describe, expect, it } from "vitest";
import { heldSleepSaid } from "../../../../lib/internal/priority/held-sleep.ts";

/** One session's wake at a clock time, as it wrote it on 18 December. */
const WAKE_IN_PYTHON = `python3 -c "import time,calendar; t=calendar.timegm((2026,12,18,17,0,0)); time.sleep(max(0,t-time.time())); print('CLOSING-DUE', time.strftime('%H:%M:%SZ', time.gmtime()))"`;

/** Another's wait on a run's end, its pattern holding a backslash. */
const POLL_WITH_BACKSLASH = String.raw`o=/srv/runs/tern-s2/out; while ! grep -q '^ended rc=' $o/steps.txt 2>/dev/null; do sleep 30; done; cut -c1-400 $o/steps.txt; grep -a "ready\|yes\|behind" $o/ready.log | tail -14 | cut -c1-500`;

describe("a command that sleeps and is read as no wait", () => {
	it("is told it holds its session here, for the program it runs", () => {
		const said = heldSleepSaid(WAKE_IN_PYTHON);

		expect(said).toContain(
			"this session can't be carried to another machine at its node's order",
		);
		expect(said).toContain("it runs more than `sleep`, `grep`, `test`");
		expect(said).toContain("`sleep SECONDS; echo WORD`");
	});

	it("is told so for a backslash no wait is read past", () => {
		const said = heldSleepSaid(POLL_WITH_BACKSLASH);

		expect(said).toContain("it holds a backslash, a backquote or a `#`");
		expect(said).toContain("a loop of `grep`, `test` and `sleep`");
	});

	it("is told whatever tongue it sleeps in", () => {
		expect(heldSleepSaid("perl -e 'sleep 600; print qq(due)'")).toContain(
			"it sleeps, yet it is not read as only waiting",
		);
	});
});

describe("a command that is told nothing", () => {
	it.each([
		["a timer", "sleep 3540; date -u +%H:%M:%SZ; echo TRIPWIRE-DUE"],
		[
			"a loop until a clock time",
			`until [ "$(date -u +%s)" -ge "$(date -u -d '2026-12-18 17:00' +%s)" ]; do sleep 20; done; echo due`,
		],
		[
			"a poll of a file",
			"while ! grep -q '^ended rc=' /srv/runs/tern-s2/out/steps.txt 2>/dev/null; do sleep 30; done",
		],
	])("is %s, which is read as a wait", (_name, command) => {
		expect(heldSleepSaid(command)).toBeUndefined();
	});

	it("is work that sleeps nowhere, which knows what it is", () => {
		expect(heldSleepSaid("cargo build --release")).toBeUndefined();
		expect(heldSleepSaid("python3 train.py --epochs 3")).toBeUndefined();
	});

	it("is a wait on a program its machine names as only waiting", () => {
		const command = "sleep 5; bash /srv/waits/run-ended.sh tern-s2 600";

		expect(heldSleepSaid(command)).toContain("not read as only waiting");
		expect(
			heldSleepSaid(command, (path) =>
				path === "/srv/waits/run-ended.sh" ? "sleep 1" : undefined,
			),
		).toBeUndefined();
	});
});
