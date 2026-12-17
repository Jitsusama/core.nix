import { describe, expect, it } from "vitest";
import {
	timerOf,
	timerWithLeft,
} from "../../../../lib/internal/priority/only-timer.ts";

describe("a command that is only a timer", () => {
	it.each([
		["sleep 270", 270, ""],
		["sleep 840; date -u +%FT%TZ", 840, "; date -u +%FT%TZ"],
		["sleep 10800; date -u", 10_800, "; date -u"],
		[
			"sleep 3300; date -u +%H:%M:%SZ; echo JOURNEY-DUE",
			3300,
			"; date -u +%H:%M:%SZ; echo JOURNEY-DUE",
		],
		[
			'sleep 540; date -u +"waker: %H:%MZ pass due"',
			540,
			'; date -u +"waker: %H:%MZ pass due"',
		],
		[
			'sleep 3420; date -u +%FT%TZ; echo "hourly count and holds; then the card"',
			3420,
			'; date -u +%FT%TZ; echo "hourly count and holds; then the card"',
		],
		[
			`sleep 7200; echo "tick: two hours since $(date -d '120 minutes ago' +%H:%M)"`,
			7200,
			`; echo "tick: two hours since $(date -d '120 minutes ago' +%H:%M)"`,
		],
		["sleep 5m && echo due", 300, " && echo due"],
		["sleep 1.5h\ndate", 5400, "\ndate"],
		["  sleep 2d ; echo two days", 172_800, " ; echo two days"],
		[
			`sleep 60; date -u '+%F %T'; date -u -d "08:00" +%s; date -Iseconds`,
			60,
			`; date -u '+%F %T'; date -u -d "08:00" +%s; date -Iseconds`,
		],
		[
			'sleep 60; echo "woke $n of $total at $(date -u +"%H:%M"), rc=$?"',
			60,
			'; echo "woke $n of $total at $(date -u +"%H:%M"), rc=$?"',
		],
		["sleep 60; echo 'a | b; c > d'", 60, "; echo 'a | b; c > d'"],
	])("reads %j as one", (command, seconds, rest) => {
		expect(timerOf(command)).toEqual({ seconds, rest });
	});

	it.each([
		// A wait, and no timer: what it reads is on the machine it left.
		"sleep 60; cat /tmp/result",
		"while ! grep -q rc= log; do sleep 10; done",
		"sleep 60; tail -5 run.log",
		'sleep 30; echo "$(cat state)"',
		// No plain number to cut.
		"sleep $n; date",
		"sleep $((60 * 5)); date",
		"sleep 60 30; date",
		"sleep infinity",
		"sleep -1; date",
		// Something runs past the sleep, or beside it.
		"sleep 60; make test",
		"sleep 60; echo done > marker",
		"sleep 60 & echo started",
		"sleep 60 | cat",
		"sleep 60 || echo woke",
		"sleep 60; date -s 12:00",
		'sleep 60; echo "a"; rm -rf x; echo "b"',
		"sleep 60; echo `touch x`",
		"sleep 60; echo $(touch x)",
		// A step that says and then hands on to a command that reads.
		"sleep 60; echo x | cat /tmp/result",
		"sleep 60; echo x || tail -5 run.log",
		"sleep 60; echo a | sleep 3000; date",
		"sleep 5; echo watching | tail -f build.log",
		"sleep 60; echo x & cat state",
		"sleep 60; echo x < state",
		"sleep 60; (cat state); echo x",
		"sleep 60; echo x; { cat state; }",
		// A substitution that runs more than `date`.
		'sleep 30; echo "$(date ; cat state)"',
		'sleep 30; echo "$(date | cat state)"',
		'sleep 30; echo "$(date && cat state)"',
		"sleep 30; echo $(date\ncat state)",
		'sleep 30; echo "$(date -u +%s $(cat state))"',
		'sleep 30; echo "$(dated)"',
		// A quote paired to hide a step.
		'sleep 60; echo "$(date +"%H"); cat x; echo "$(date)"',
		// A variable worked on, or arithmetic, which may run what it holds.
		// Bash's own `${}`, written in two so no template is misread.
		['sleep 60; echo "$', '{x:=$(cat state)}"'].join(""),
		"sleep 60; echo $((n + 1))",
		// A word `date` reads a file by, or sets the clock by.
		"sleep 60; date -f /etc/hostname",
		"sleep 60; date -r run.log",
		"sleep 60; date --file=/etc/hostname",
		"sleep 60; date --set=12:00",
		"sleep 60; date 11230440",
		'sleep 60; echo "$(date -f /etc/hostname)"',
		'sleep 60; echo "$(date -s 12:00)"',
		"sleep 60; date -d",
		// Not a sleep at its start.
		"date; sleep 60",
		"cd /tmp && sleep 60",
		"timeout 90 sleep 60",
		"bash wait.sh 3000",
		"",
	])("reads %j as none", (command) => {
		expect(timerOf(command)).toBeUndefined();
		expect(timerWithLeft(command, 1000)).toBeUndefined();
	});
});

describe("a timer run again with the sleep it had left", () => {
	it("sleeps what is left of its sleep and then says what it said", () => {
		expect(
			timerWithLeft(
				'sleep 3540; date -u +%H:%M:%SZ; echo "card 269 timer"',
				1_000_000,
			),
		).toBe('sleep 2540; date -u +%H:%M:%SZ; echo "card 269 timer"');
	});

	it("rounds what is left up to a whole second, so it never ends early", () => {
		expect(timerWithLeft("sleep 10; date", 1)).toBe("sleep 10; date");
		expect(timerWithLeft("sleep 10; date", 1001)).toBe("sleep 9; date");
		expect(timerWithLeft("sleep 1.5m; date", 30_500)).toBe("sleep 60; date");
	});

	it("sleeps nothing once its whole sleep is spent", () => {
		expect(timerWithLeft("sleep 60; echo due", 60_000)).toBe(
			"sleep 0; echo due",
		);
		expect(timerWithLeft("sleep 60; echo due", 9_000_000)).toBe(
			"sleep 0; echo due",
		);
	});

	it("keeps its whole sleep for a time spent that reads as none", () => {
		expect(timerWithLeft("sleep 60", -5000)).toBe("sleep 60");
		expect(timerWithLeft("sleep 60", Number.NaN)).toBe("sleep 60");
	});

	it("is a timer still, so it can be cut again at the next move", () => {
		const once = timerWithLeft("sleep 2h; echo due", 600_000) ?? "";
		expect(timerOf(once)).toEqual({ seconds: 6600, rest: "; echo due" });
	});
});
