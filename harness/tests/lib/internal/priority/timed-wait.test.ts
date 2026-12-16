import { describe, expect, it } from "vitest";
import {
	isTimedWait,
	timedWaitAgain,
} from "../../../../lib/internal/priority/timed-wait.ts";

/** A time spent that every case here cuts a plain sleep by. */
const SPENT = 100_000;

describe("a wait whose whole meaning is a time", () => {
	it.each([
		// A timer, as before.
		["sleep 300; date -u", "sleep 200; date -u"],
		// Words said before its sleep.
		["date -u; sleep 300; date -u", "date -u; sleep 200; date -u"],
		// An hourly tick, as one session wrote it on 16 December.
		[
			'now=$(date -u +%s); target=$(date -u -d "08:08" +%s); sleep $((target-now)); date -u; echo "hour tick 08:08Z: take the lines; pass the bar"',
			'now=$(date -u +%s); target=$(date -u -d "08:08" +%s); sleep $(( (target-now) > 0 ? (target-now) : 0 )); date -u; echo "hour tick 08:08Z: take the lines; pass the bar"',
		],
		[
			"now=$(date -u +%s); t=$(date -u -d '2026-12-16 07:30:40' +%s); sleep $((t-now)) && date -u",
			"now=$(date -u +%s); t=$(date -u -d '2026-12-16 07:30:40' +%s); sleep $(( (t-now) > 0 ? (t-now) : 0 )) && date -u",
		],
		// What is left, named before it is slept.
		[
			"date -u +%FT%TZ; s=$(( $(date -u -d '2026-12-17 08:00' +%s) - $(date +%s) )); sleep $s; date -u",
			"date -u +%FT%TZ; s=$(( $(date -u -d '2026-12-17 08:00' +%s) - $(date +%s) )); sleep $(( (s) > 0 ? (s) : 0 )); date -u",
		],
		// No name at all.
		[
			"sleep $(( $(date -u -d '07:30' +%s) - $(date -u +%s) ))\ndate -u",
			"sleep $(( ($(date -u -d '07:30' +%s) - $(date -u +%s)) > 0 ? ($(date -u -d '07:30' +%s) - $(date -u +%s)) : 0 ))\ndate -u",
		],
		[
			'then=$(date -u -d "2026-12-16T09:00Z" +%s); sleep "$(( $then - $(date +%s) ))"',
			'then=$(date -u -d "2026-12-16T09:00Z" +%s); sleep $(( ($then - $(date +%s)) > 0 ? ($then - $(date +%s)) : 0 ))',
		],
		// A loop until a clock time reads the clock each time round.
		[
			'while [ "$(date -u +%s)" -lt "$(date -u -d \'2026-12-16 08:04\' +%s)" ]; do sleep 20; done; date -u',
			'while [ "$(date -u +%s)" -lt "$(date -u -d \'2026-12-16 08:04\' +%s)" ]; do sleep 20; done; date -u',
		],
		[
			'until [ "$(date +%s)" -ge "$(date -u -d \'07:30\' +%s)" ]; do sleep 5; done',
			'until [ "$(date +%s)" -ge "$(date -u -d \'07:30\' +%s)" ]; do sleep 5; done',
		],
	])("reads %j as one, run again as %j", (command, again) => {
		expect(isTimedWait(command), command).toBe(true);
		expect(timedWaitAgain(command, SPENT)).toBe(again);
	});

	it.each([
		// A time counted from the day it is read names another day later.
		"s=$(( $(date -u -d 'tomorrow 08:00' +%s) - $(date +%s) )); sleep $s; date -u",
		"t=$(date -u -d 'now + 3 hours' +%s); sleep $(( t - $(date +%s) ))",
		"t=$(date -u -d 'next monday' +%s); sleep $(( t - $(date +%s) ))",
		// A clock time each machine would read in its own zone.
		"t=$(date -d '07:30' +%s); now=$(date +%s); sleep $((t-now))",
		// A sum that is no clock time less now, which a later run would
		// work out to something else.
		"sleep $((60 * 5)); date",
		"now=$(date +%s); sleep $((now-now)); date",
		"t=$(date -u -d '07:30' +%s); now=$(date +%s); sleep $((now-t))",
		"t=$(date -u -d '07:30' +%s); now=$(date +%s); sleep $((t-now+60))",
		"t=$(date -u -d '07:30' +%s); sleep $t",
		// A name this command never gave a value, or gave twice, or one
		// bash may treat as special.
		"sleep $n; date",
		"t=$(date -u -d '07:30' +%s); sleep $((t-now))",
		"t=$(date -u -d '07:30' +%s); t=$(date +%s); sleep $((t-t))",
		"NOW=$(date -u +%s); T=$(date -u -d '07:30' +%s); sleep $((T-NOW)); date -u",
		// A value that could hold more than a number.
		"t=$(date -u -d '07:30' +'a[$(touch x)]'); now=$(date +%s); sleep $((t-now))",
		't=$(date -u -d "$when" +%s); now=$(date +%s); sleep $((t-now))',
		"t=$(cat due); now=$(date +%s); sleep $((t-now))",
		"t=$(date -u -d '07:30' +%s) now=$(date +%s); sleep $((t-now))",
		// Something runs beside the wait, or past it.
		"t=$(date -u -d '07:30' +%s); now=$(date +%s); sleep $((t-now)); touch x",
		"t=$(date -u -d '07:30' +%s); now=$(date +%s); sleep $((t-now)); echo $(touch x)",
		"t=$(date -u -d '07:30' +%s); sleep $(( t - $(date +%s) )) & echo started",
		"t=$(date -u -d '07:30' +%s); sleep $(( t - $(date +%s) )) > marker",
		"t=$(date -u -d '07:30' +%s); sleep $(( t - $(date +%s) )) | cat",
		"t=$(date -u -d '07:30' +%s); sleep $(( t - $(date +%s) )); cat result",
		// Two waits, and none.
		"t=$(date -u -d '07:30' +%s); sleep $(( t - $(date +%s) )); sleep 5",
		"date -u; echo due",
		// A loop that reads anything but the clock, or does more than sleep.
		"while ! grep -q rc= log; do sleep 10; done",
		'while [ "$(date -u +%s)" -lt "$(cat due)" ]; do sleep 20; done',
		'while [ "$(date -u +%s)" -lt "$(date -u -d \'08:04\' +%s)" ]; do sleep 20; touch x; done',
		'while [ "$(date -u +%s)" -lt "$(date -u -d \'08:04\' +%s)" ]; do make; done',
		// A step cut where bash cuts none: a substitution left open, in
		// a quoted word or out of one.
		"echo $(date; sleep 5; date)",
		't=$(date -u -d \'07:30\' +%s); sleep $((t-$(date +%s))); echo "$(echo "a; sleep 5; echo b")"',
		// What no reader here is trusted to follow.
		"sleep 5; date \\\n-u; date",
		"date; sleep 5 # then\ndate",
		"date; sleep 5; echo `touch x`",
		"cat <<date\nsleep 5\ndate",
		'date; sleep 5; echo "unpaired',
		"",
	])("reads %j as none", (command) => {
		expect(isTimedWait(command), command).toBe(false);
		expect(timedWaitAgain(command, SPENT)).toBeUndefined();
	});

	it("sleeps nothing where its clock time passed on the way", () => {
		// The guard is bash's own arithmetic, so it is read where it runs.
		const again = timedWaitAgain(
			"sleep $(( $(date -u -d '2026-12-16 07:30' +%s) - $(date +%s) )); echo due",
			SPENT,
		);
		expect(again).toContain(" > 0 ? ");
		expect(again).toContain(" : 0 ))");
	});

	it("is run again from its first words at every move", () => {
		// What runs where it lands is no shape a carry keeps: the call's
		// first command is, and it is read again at each landing.
		const command =
			"t=$(date -u -d '07:30' +%s); sleep $(( t - $(date +%s) )); date";
		const once = timedWaitAgain(command, SPENT) ?? "";
		expect(timedWaitAgain(command, SPENT * 2)).toBe(once);
	});
});
