import { describe, expect, it } from "vitest";
import {
	isTimedWait,
	timedWaitAgain,
} from "../../../../lib/internal/priority/timed-wait.ts";

/** A time spent that every case here cuts a plain sleep by. */
const SPENT = 100_000;

/** The second every case here is run again at, on 16 December. */
const NOW = Date.parse("2026-12-16T07:00:00Z");

const DAY = 24 * 60 * 60 * 1000;

describe("a wait whose whole meaning is a time", () => {
	it.each([
		// A timer, as before.
		["sleep 300; date -u", "sleep 200; date -u"],
		// Words said before its sleep.
		["date -u; sleep 300; date -u", "date -u; sleep 200; date -u"],
		// An hourly tick, as one session wrote it on 16 December.
		[
			'now=$(date -u +%s); target=$(date -u -d "08:08" +%s); sleep $((target-now)); date -u; echo "hour tick 08:08Z: take the lines; pass the bar"',
			'now=$(date -u +%s); target=$(date -u -d "2026-12-16 08:08" +%s); sleep $(( (target-now) > 0 ? (target-now) : 0 )); date -u; echo "hour tick 08:08Z: take the lines; pass the bar"',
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
			"sleep $(( ($(date -u -d '2026-12-16 07:30' +%s) - $(date -u +%s)) > 0 ? ($(date -u -d '2026-12-16 07:30' +%s) - $(date -u +%s)) : 0 ))\ndate -u",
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
			'until [ "$(date +%s)" -ge "$(date -u -d \'2026-12-16 07:30\' +%s)" ]; do sleep 5; done',
		],
	])("reads %j as one, run again as %j", (command, again) => {
		expect(isTimedWait(command), command).toBe(true);
		expect(timedWaitAgain(command, SPENT, undefined, NOW)).toBe(again);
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
		// `_` is bash's own: the last word of the command before.
		"t=$(date -u -d '07:30' +%s); _=$(date +%s); sleep $((t-_))",
		"_x=$(date -u -d '07:30' +%s); sleep $(( _x - $(date +%s) ))",
		// Brackets that pair across a sum, not in it: bash reads no sum.
		"t=$(date -u -d '07:30' +%s); sleep $(( t) - ($(date +%s) ))",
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
		// A loop that sleeps nothing, or next to it, turns a core.
		'while [ "$(date -u +%s)" -lt "$(date -u -d \'08:04\' +%s)" ]; do sleep 0; done',
		'until [ "$(date +%s)" -ge "$(date -u -d \'08:04\' +%s)" ]; do sleep 0.01; done',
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

	// `date` reads a time of day as today's: run again after midnight
	// it would be the next day's, and a waker due at 23:10 a day late.
	it("names the day its wait began, whichever day it is run again on", () => {
		const command =
			"t=$(date -u -d '23:10' +%s); sleep $(( t - $(date +%s) )); date";
		const began = Date.parse("2026-12-16T22:30:00Z");
		const said =
			"t=$(date -u -d '2026-12-16 23:10' +%s); sleep $(( (t - $(date +%s)) > 0 ? (t - $(date +%s)) : 0 )); date";

		expect(
			timedWaitAgain(command, 10 * 60_000, undefined, began + 10 * 60_000),
			"the same evening",
		).toBe(said);
		expect(
			timedWaitAgain(
				command,
				2 * 60 * 60_000,
				undefined,
				began + 2 * 60 * 60_000,
			),
			"after midnight",
		).toBe(said);
		expect(
			timedWaitAgain(command, 3 * DAY, undefined, began + 3 * DAY),
			"days on, at a second landing",
		).toBe(said);
	});

	it("leaves a time that names its date as it is", () => {
		const command =
			"sleep $(( $(date -u -d '2026-12-16 07:30' +%s) - $(date +%s) )); echo due";

		expect(timedWaitAgain(command, 3 * DAY, undefined, NOW + 3 * DAY)).toBe(
			"sleep $(( ($(date -u -d '2026-12-16 07:30' +%s) - $(date +%s)) > 0 ? ($(date -u -d '2026-12-16 07:30' +%s) - $(date +%s)) : 0 )); echo due",
		);
	});

	// A record may say any start: one still to come spends nothing, and
	// one before any clock's is the first day a clock has.
	it("reads a start no record could have as the nearest one a wait can", () => {
		const command = "t=$(date -u -d '07:30' +%s); sleep $(( t - $(date +%s) ))";
		const left = "sleep $(( (t - $(date +%s)) > 0 ? (t - $(date +%s)) : 0 ))";

		expect(
			timedWaitAgain(command, -3 * DAY, undefined, NOW),
			"a start still to come",
		).toBe(`t=$(date -u -d '2026-12-16 07:30' +%s); ${left}`);
		expect(
			timedWaitAgain(command, 1e300, undefined, NOW),
			"a start before any clock's",
		).toBe(`t=$(date -u -d '1970-01-01 07:30' +%s); ${left}`);
		expect(
			timedWaitAgain(command, Number.NaN, undefined, NOW),
			"a start that is no time",
		).toBe(`t=$(date -u -d '2026-12-16 07:30' +%s); ${left}`);
	});
});

describe("a wait on a program the machine names", () => {
	const WAITS = "/srv/runs/wait.sh";
	const named = () => [WAITS];

	it.each([
		// Its limit is what it has left.
		[`bash ${WAITS} skiff-build-1 3000`, `bash ${WAITS} skiff-build-1 2900`],
		// Given none, it keeps the program's own.
		[`bash ${WAITS} skiff-build-1`, `bash ${WAITS} skiff-build-1`],
		// Words said around it.
		[
			`date -u; bash ${WAITS} tern-7 300 && echo ended`,
			`date -u; bash ${WAITS} tern-7 200 && echo ended`,
		],
		// A limit that passed on the way ends it at once.
		[`bash ${WAITS} tern-7 60; date -u`, `bash ${WAITS} tern-7 1; date -u`],
	])("runs %j again as %j", (command, again) => {
		expect(isTimedWait(command, named), command).toBe(true);
		expect(timedWaitAgain(command, SPENT, named)).toBe(again);
	});

	// A record's start still to come would else add to the limit.
	it("gives it no more than the limit it had, whatever a record says of its start", () => {
		const command = `bash ${WAITS} tern-7 300`;

		for (const spent of [-3 * DAY, Number.NaN, 0])
			expect(timedWaitAgain(command, spent, named), String(spent)).toBe(
				command,
			);
	});

	it.each([
		// Another program, or this one by another road.
		"bash /srv/runs/other.sh skiff-build-1",
		"bash /srv/runs/../runs/wait.sh skiff-build-1",
		`${WAITS} skiff-build-1`,
		`sh ${WAITS} skiff-build-1`,
		`bash -x ${WAITS} skiff-build-1`,
		// Words it was never to be given.
		`bash ${WAITS}`,
		`bash ${WAITS} skiff-build-1 300 more`,
		`bash ${WAITS} $tag 300`,
		`bash ${WAITS} "skiff build"`,
		`bash ${WAITS} ../ended 300`,
		`bash ${WAITS} skiff-build-1 5m`,
		// A limit too long to be written out in full where it is said again.
		`bash ${WAITS} skiff-build-1 9999999999999999999999`,
		`bash ${WAITS} skiff-build-1 > out`,
		`bash ${WAITS} skiff-build-1 | tail -1`,
		// More than a wait: a read after it, a second wait, a name set.
		`bash ${WAITS} skiff-build-1; cut -c1-200 out`,
		`bash ${WAITS} skiff-build-1; sleep 5`,
		`bash ${WAITS} skiff-build-1; bash ${WAITS} tern-7`,
		`tag=skiff-build-1; bash ${WAITS} skiff-build-1`,
	])("reads %j as none", (command) => {
		expect(isTimedWait(command, named), command).toBe(false);
		expect(timedWaitAgain(command, SPENT, named)).toBeUndefined();
	});

	it("is none where the machine names no program", () => {
		const command = `bash ${WAITS} skiff-build-1 3000`;

		expect(isTimedWait(command), "with none named").toBe(false);
		expect(
			isTimedWait(command, () => []),
			"with none here",
		).toBe(false);
	});

	it("asks which programs wait only where a step runs one", () => {
		let asked = 0;
		const counted = () => {
			asked += 1;
			return [WAITS];
		};

		isTimedWait("sleep 300; date -u", counted);
		isTimedWait("pnpm test", counted);
		isTimedWait("now=$(date +%s); sleep 5", counted);

		expect(asked).toBe(0);
	});

	// Each asking reads the machine's setting and its files from disk.
	it("asks once for a command, however many of its steps run one", () => {
		let asked = 0;
		const counted = () => {
			asked += 1;
			return [WAITS];
		};

		isTimedWait(`bash ${WAITS} tern-7; bash ${WAITS} skiff-build-1`, counted);

		expect(asked).toBe(1);
	});
});
