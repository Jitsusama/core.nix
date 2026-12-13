/**
 * What a carry's record that can't be read is thrown as
 * (lib/internal/carry/unread.ts), and the words an asker is given to
 * say of it once a day (unread-said.ts), a turn's failures at a
 * time, those past its count of places taking turns.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MachineUnread } from "../../../../lib/internal/carry/machine-here.ts";
import {
	RecordUnread,
	unreadAt,
} from "../../../../lib/internal/carry/unread.ts";
import { unreadSayer as sayerOfTurns } from "../../../../lib/internal/carry/unread-said.ts";
import { NAMES_NONE } from "../../../../lib/internal/machine/machine.ts";

/**
 * A sayer asked of one failure a turn, which gives that turn's one
 * line or none: how most of these cases ask.
 */
function unreadSayer(most?: number): (error: unknown) => string | undefined {
	const say = sayerOfTurns(most);
	return (error) => {
		const lines = say([error]);
		expect(lines.length, "a turn of one failure").toBeLessThan(2);
		return lines[0];
	};
}

/** An error holding `code`, as a filesystem's does, or as anything may. */
const failure = (code: unknown): Error =>
	Object.assign(new Error("made up"), { code });

describe("a record that can't be read, as an error", () => {
	it("holds where it lies and the code, in words that hold no path", () => {
		const error = unreadAt("/scratch/QEST-1/handover", failure("EACCES"));

		expect(error).toBeInstanceOf(RecordUnread);
		expect(error).toMatchObject({
			name: "RecordUnread",
			path: "/scratch/QEST-1/handover",
			code: "EACCES",
			message: "a carry's record can't be read: EACCES",
		});
	});

	it.each(["eacces", "E", "EIO\nforged: a line", "../../etc", 13, undefined])(
		"keeps no code that isn't shaped as the kernel's: %j",
		(code) => {
			expect(unreadAt("/scratch", failure(code))).toMatchObject({
				code: "no error code",
				message: "a carry's record can't be read: no error code",
			});
		},
	);

	it("reads what is thrown and is no error as holding no code", () => {
		expect(unreadAt("/scratch", "words alone").code).toBe("no error code");
	});

	it("names its record in other words where it is told them", () => {
		const error = new RecordUnread("/scratch/word", "EIO", "failed word");

		expect(error.message).toBe("a carry's failed word can't be read: EIO");
	});
});

/** Whether this account is held back by no mode: root's is not. */
const ROOT = process.getuid?.() === 0;

describe("a record whose look was refused for want of a right", () => {
	let root: string;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "unread-"));
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});

	// The kernel refuses a look for want of the right to search a
	// folder above: that folder is the place to mend, whichever name
	// below it was looked for, and that name may not be there at all.
	it.skipIf(ROOT)("lies at the folder that can't be searched", () => {
		const shut = join(root, "handover");
		mkdirSync(join(shut, "desk"), { recursive: true });
		chmodSync(shut, 0o000);
		try {
			const error = unreadAt(
				join(shut, "desk", "s-1.done.json"),
				failure("EACCES"),
			);

			expect(error).toMatchObject({ path: shut, code: "EACCES" });
			// Another failure there says nothing of the folder above.
			expect(
				unreadAt(join(shut, "desk", "s-1.done.json"), failure("EIO")).path,
			).toBe(join(shut, "desk", "s-1.done.json"));
		} finally {
			chmodSync(shut, 0o700);
		}
	});

	it("lies at the record where the record itself can be looked at", () => {
		const file = join(root, "word.json");
		writeFileSync(file, "{}");

		expect(unreadAt(file, failure("EACCES")).path).toBe(file);
	});

	it("lies at the record where no folder above it refuses a look", () => {
		const file = join(root, "none", "word.json");

		expect(unreadAt(file, failure("EACCES")).path).toBe(file);
	});

	it("is asked of no folder where the code is another", () => {
		const file = join(root, "none", "word.json");

		expect(unreadAt(file, failure("EIO")).path).toBe(file);
	});
});

describe("what an asker is given to say of records it couldn't read", () => {
	it("names where the record lies and its code", () => {
		const say = unreadSayer();

		expect(say(new RecordUnread("/scratch/QEST-1/handover", "EACCES"))).toBe(
			"A carry's record at /scratch/QEST-1/handover can't be read (EACCES)",
		);
	});

	it("says each place and code once", () => {
		const say = unreadSayer();
		say(new RecordUnread("/scratch/a", "EIO"));

		expect(say(new RecordUnread("/scratch/a", "EIO"))).toBeUndefined();
		expect(say(new RecordUnread("/scratch/a", "EACCES"))).toBe(
			"A carry's record at /scratch/a can't be read (EACCES)",
		);
		expect(say(new RecordUnread("/scratch/b", "EIO"))).toBe(
			"A carry's record at /scratch/b can't be read (EIO)",
		);
	});

	it("writes a path's breaks as codes, so no name forges a line", () => {
		const say = unreadSayer();

		expect(say(new RecordUnread("/scratch/a\nlooks: forged", "EIO"))).toBe(
			"A carry's record at /scratch/a\\x0alooks: forged can't be read (EIO)",
		);
	});

	// A path's names are whatever a command fenced to that quest wrote
	// under its scratch: only its end is shown, which names the record.
	it("shows a long path by its last two hundred characters, said as cut", () => {
		const say = unreadSayer();
		const long = `/scratch/${"a".repeat(300)}/QEST-1/handover`;

		expect(say(new RecordUnread(long, "EIO"))).toBe(
			`A carry's record at the path ending ${long.slice(-200)} can't be read (EIO)`,
		);
	});

	it("cuts a path after its breaks are written as codes, by whole characters", () => {
		const say = unreadSayer();
		// A character of two code units, so a cut by units would halve one.
		const wide = "\u{1F600}".repeat(150);
		const long = `/scratch/${"\n".repeat(100)}${wide}`;

		expect(say(new RecordUnread(long, "EIO"))).toBe(
			`A carry's record at the path ending 0a${"\\x0a".repeat(12)}${wide} can't be read (EIO)`,
		);
	});

	it("says a failure that is no record's by its code alone, once", () => {
		const say = unreadSayer();

		expect(say(failure("EMFILE"))).toBe(
			"What a carry's records say can't be asked (EMFILE)",
		);
		expect(say(failure("EMFILE"))).toBeUndefined();
		expect(say(new Error("words of its own"))).toBe(
			"What a carry's records say can't be asked (no error code)",
		);
	});

	it("names no more places than its count, then says once that more fail", () => {
		const say = unreadSayer(2);
		say(new RecordUnread("/scratch/a", "EIO"));
		say(new RecordUnread("/scratch/b", "EIO"));

		expect(say(new RecordUnread("/scratch/c", "EIO"))).toBe(
			"More of a carry's records can't be read than are named here",
		);
		expect(say(new RecordUnread("/scratch/d", "EIO"))).toBeUndefined();
		expect(
			say(new RecordUnread("/scratch/a", "EIO")),
			"one it named before",
		).toBeUndefined();
	});
});

/** A day, in milliseconds. */
const DAY = 24 * 60 * 60 * 1000;

describe("a failure that lasts, as the sayer says it over days", () => {
	// Both clocks are made up: advancing moves the wall clock and the
	// time the process has run alike, and setting the time moves the
	// wall clock alone, as a step of a real one does.
	beforeEach(() => {
		vi.useFakeTimers({ toFake: ["Date", "performance"] });
		vi.setSystemTime(new Date("2026-03-01T00:00:00Z"));
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	const A = "A carry's record at /scratch/a can't be read (EIO)";

	// Whoever looks on the third day finds it in that day's journal,
	// where one line on the first may have gone with the journal's turn.
	it("says a place again once a day has passed since it said it", () => {
		const say = unreadSayer();
		expect(say(new RecordUnread("/scratch/a", "EIO"))).toBe(A);

		vi.advanceTimersByTime(DAY - 1);
		expect(
			say(new RecordUnread("/scratch/a", "EIO")),
			"within the day",
		).toBeUndefined();
		vi.advanceTimersByTime(1);
		expect(say(new RecordUnread("/scratch/a", "EIO"))).toBe(A);
		expect(
			say(new RecordUnread("/scratch/a", "EIO")),
			"said anew, so not again that day",
		).toBeUndefined();
	});

	// Eight places spent would else end the saying for as long as the
	// process lives, and a host lives for weeks. Asked of one a turn,
	// each turn's failure takes a place while one is free.
	it("frees its places once those it named are a day old", () => {
		const say = unreadSayer(2);
		say(new RecordUnread("/scratch/a", "EIO"));
		say(new RecordUnread("/scratch/b", "EIO"));
		say(new RecordUnread("/scratch/c", "EIO"));

		vi.advanceTimersByTime(DAY);

		expect(say(new RecordUnread("/scratch/c", "EIO"))).toBe(
			"A carry's record at /scratch/c can't be read (EIO)",
		);
		expect(say(new RecordUnread("/scratch/d", "EIO"))).toBe(
			"A carry's record at /scratch/d can't be read (EIO)",
		);
		expect(say(new RecordUnread("/scratch/e", "EIO"))).toBe(
			"More of a carry's records can't be read than are named here",
		);
		expect(say(new RecordUnread("/scratch/f", "EIO"))).toBeUndefined();
	});

	it("says that more fail no more than once a day", () => {
		const say = unreadSayer(1);
		say(new RecordUnread("/scratch/a", "EIO"));
		say(new RecordUnread("/scratch/b", "EIO"));

		// Within the day it isn't said again; a day on, the one place
		// goes to another name and that more fail is said once more.
		vi.advanceTimersByTime(DAY / 2);
		expect(say(new RecordUnread("/scratch/c", "EIO"))).toBeUndefined();
		vi.advanceTimersByTime(DAY / 2);
		say(new RecordUnread("/scratch/c", "EIO"));
		expect(say(new RecordUnread("/scratch/d", "EIO"))).toBe(
			"More of a carry's records can't be read than are named here",
		);
	});

	const B = "A carry's record at /scratch/b can't be read (EIO)";
	const MORE = "More of a carry's records can't be read than are named here";

	/** What a clock that asks of `names`, one a turn in that order, is given. */
	const turn = (
		say: ReturnType<typeof unreadSayer>,
		names: string[],
	): (string | undefined)[] =>
		names.map((name) => say(new RecordUnread(`/scratch/${name}`, "EIO")));

	it("ages each place by when it was said, not by the oldest", () => {
		const say = unreadSayer(2);
		expect(turn(say, ["a"])).toEqual([A]);
		vi.advanceTimersByTime(DAY / 2);
		expect(turn(say, ["b"])).toEqual([B]);

		vi.advanceTimersByTime(DAY / 2);
		expect(turn(say, ["a", "b"]), "a is a day old, b half").toEqual([
			A,
			undefined,
		]);
		vi.advanceTimersByTime(DAY / 2);
		expect(turn(say, ["a", "b"]), "b is a day old, a half").toEqual([
			undefined,
			B,
		]);
	});

	// A host that lives for weeks frees its places at different
	// hours: that more fail is timed by when it was said, not said
	// again each time a place frees.
	it("says that more fail a day after it said so, whenever places free", () => {
		const say = unreadSayer(1);
		expect(turn(say, ["a"])).toEqual([A]);
		vi.advanceTimersByTime(DAY / 2);
		expect(turn(say, ["b"])).toEqual([MORE]);

		vi.advanceTimersByTime(DAY / 2);
		expect(turn(say, ["b", "d"]), "a's place frees").toEqual([B, undefined]);
		vi.advanceTimersByTime(DAY / 2 - 1);
		expect(turn(say, ["e"]), "a moment short of its day").toEqual([undefined]);
		vi.advanceTimersByTime(1);
		expect(turn(say, ["e"])).toEqual([MORE]);
	});

	// A machine that came up with its clock ahead and was then set
	// right would else say nothing for as long as the clock was out
	// and a day more.
	it("says again a day of running on, where the clock is set back", () => {
		const say = unreadSayer(1);
		expect(turn(say, ["a", "b"])).toEqual([A, MORE]);

		vi.setSystemTime(Date.now() - 30 * DAY);

		expect(turn(say, ["a", "b"]), "said that day as the clock has it").toEqual([
			undefined,
			undefined,
		]);
		vi.advanceTimersByTime(DAY - 1);
		expect(turn(say, ["a", "b"])).toEqual([undefined, undefined]);
		vi.advanceTimersByTime(1);
		expect(turn(say, ["a", "b"]), "a day from the step").toEqual([A, MORE]);
	});

	// Dated anew at the step back, a saying would look a month old
	// once the clock was put right, and be said twice within minutes.
	it("says nothing twice where a clock set back is then put right", () => {
		const say = unreadSayer(1);
		expect(turn(say, ["a", "b"])).toEqual([A, MORE]);

		vi.setSystemTime(Date.now() - 30 * DAY);
		expect(turn(say, ["a", "b"])).toEqual([undefined, undefined]);
		vi.advanceTimersByTime(60_000);
		vi.setSystemTime(Date.now() + 30 * DAY);

		expect(turn(say, ["a", "b"]), "a minute after it was said").toEqual([
			undefined,
			undefined,
		]);
	});

	it("counts the day from the saying where a clock steps back and forth", () => {
		const say = unreadSayer(1);
		expect(turn(say, ["a"])).toEqual([A]);

		vi.setSystemTime(Date.now() - DAY / 4);
		expect(turn(say, ["a"])).toEqual([undefined]);
		vi.setSystemTime(Date.now() + DAY / 4);

		vi.advanceTimersByTime(DAY - 1);
		expect(turn(say, ["a"]), "a moment short of its day").toEqual([undefined]);
		vi.advanceTimersByTime(1);
		expect(turn(say, ["a"])).toEqual([A]);
	});

	// Each is owned apart: a day of running after a step back, and a
	// wall clock set ahead a day. Put right after that day of
	// running, a clock meets both.
	it("says again where a clock set back is put right after a day of running", () => {
		const say = unreadSayer(1);
		expect(turn(say, ["a", "b"])).toEqual([A, MORE]);

		vi.setSystemTime(Date.now() - 30 * DAY);
		vi.advanceTimersByTime(DAY);
		expect(turn(say, ["a", "b"]), "a day of running on").toEqual([A, MORE]);
		vi.advanceTimersByTime(60_000);
		vi.setSystemTime(Date.now() + 30 * DAY);

		expect(turn(say, ["a", "b"]), "a month on by the wall clock").toEqual([
			A,
			MORE,
		]);
	});

	// A machine asleep runs no day while the wall clock's day passes.
	it("says again once the wall clock's day has passed, however short the run", () => {
		const say = unreadSayer(1);
		expect(turn(say, ["a", "b"])).toEqual([A, MORE]);

		vi.setSystemTime(Date.now() + DAY);

		expect(turn(say, ["a", "b"])).toEqual([A, MORE]);
	});

	// Forgotten at a step, what was said a moment before would be said
	// again, and a place past the count named.
	it("names no place past its count where the clock steps back in a turn", () => {
		const say = unreadSayer(1);
		expect(turn(say, ["a"])).toEqual([A]);

		vi.setSystemTime(Date.now() - 1);

		expect(turn(say, ["b", "a"])).toEqual([MORE, undefined]);
	});
});

describe("this machine's record of its name, as the sayer says it", () => {
	beforeEach(() => {
		vi.useFakeTimers({ toFake: ["Date", "performance"] });
		vi.setSystemTime(new Date("2026-03-01T00:00:00Z"));
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	const RECORD = "/state/mycelium/machine";
	const UNREAD = `This machine's record of its name at ${RECORD} can't be read (EISDIR)`;
	const UNNAMED = `This machine's record of its name at ${RECORD} names no machine`;
	const MORE_WAYS = `This machine's record of its name at ${RECORD} fails in more ways than are named here`;
	const MORE = "More of a carry's records can't be read than are named here";

	/** What is said of the record failing with `code`. */
	const coded = (code: string): string =>
		`This machine's record of its name at ${RECORD} can't be read (${code})`;

	// The asking throws one anew for every session at every turn.
	it("says it once a day, however many times it is thrown", () => {
		const say = unreadSayer();

		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBe(UNREAD);
		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBeUndefined();
		vi.advanceTimersByTime(DAY);
		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBe(UNREAD);
	});

	// It holds every ended session's question at once, so no count of
	// carries' places spent that day may leave it unnamed.
	it("says it past the count of places, and takes none of them", () => {
		const say = unreadSayer(1);
		say(new RecordUnread("/scratch/a", "EIO"));
		say(new RecordUnread("/scratch/b", "EIO"));

		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBe(UNREAD);

		const other = unreadSayer(1);
		other(new MachineUnread(RECORD, "EISDIR"));
		expect(other(new RecordUnread("/scratch/a", "EIO"))).toBe(
			"A carry's record at /scratch/a can't be read (EIO)",
		);
	});

	// A record that keeps failing another way would else write a line
	// a turn. And with no word past its count, a way it fails after
	// the named ones were mended would read as the mend having taken.
	it("names four ways it fails in a day, then says once that it fails in more", () => {
		const say = unreadSayer();
		say(new MachineUnread(RECORD, "EISDIR"));

		expect(say(new MachineUnread(RECORD, NAMES_NONE))).toBe(UNNAMED);
		expect(say(new MachineUnread(RECORD, "EACCES"))).toBe(coded("EACCES"));
		expect(say(new MachineUnread(RECORD, "EIO"))).toBe(coded("EIO"));
		expect(say(new MachineUnread(RECORD, "EMFILE"))).toBe(MORE_WAYS);
		expect(say(new MachineUnread(RECORD, "ELOOP"))).toBeUndefined();
		expect(
			say(new MachineUnread(RECORD, "EMFILE")),
			"that it fails in more, once that day",
		).toBeUndefined();

		vi.advanceTimersByTime(DAY);
		expect(say(new MachineUnread(RECORD, "EMFILE"))).toBe(coded("EMFILE"));
	});

	// One word that more fail for both counts, or a failure of no
	// place counted as the machine's, would say the wrong line or none.
	it("keeps its count, and its word that it fails in more, apart from the carries'", () => {
		const say = unreadSayer(1);
		expect(say(failure("EMFILE")), "a failure of no place").toBe(
			"What a carry's records say can't be asked (EMFILE)",
		);
		expect(
			say(new RecordUnread("/scratch/a", "EIO")),
			"which took the carries' one place",
		).toBe(MORE);

		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBe(UNREAD);
		for (const code of [NAMES_NONE, "EACCES", "EIO"]) {
			say(new MachineUnread(RECORD, code));
		}
		expect(
			say(new MachineUnread(RECORD, "ELOOP")),
			"the day the carries' more was said",
		).toBe(MORE_WAYS);
	});

	// Each count forgets what is a day old as it is asked of. A wall
	// clock that stood a day ahead and was put right leaves what the
	// count not asked of meanwhile had said: said once that day still.
	it("keeps its saying where only a carry is asked of while the clock stands ahead", () => {
		const say = unreadSayer();
		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBe(UNREAD);

		vi.setSystemTime(Date.now() + DAY);
		say(new RecordUnread("/scratch/a", "EIO"));
		vi.setSystemTime(Date.now() - DAY);

		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBeUndefined();
	});

	// The one record every ended session's question waits on: a clock
	// set back may silence it a day of running, and no longer.
	it("says it again a day of running on, where the clock is set back", () => {
		const say = unreadSayer();
		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBe(UNREAD);

		vi.setSystemTime(Date.now() - 30 * DAY);
		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBeUndefined();
		vi.advanceTimersByTime(DAY - 1);
		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBeUndefined();
		vi.advanceTimersByTime(1);
		expect(say(new MachineUnread(RECORD, "EISDIR"))).toBe(UNREAD);
	});

	// Its place is whatever the state folder's name holds.
	it("writes its path's breaks as codes, so no name forges a line", () => {
		const say = unreadSayer();

		expect(say(new MachineUnread("/state\nlooks: forged/machine", "EIO"))).toBe(
			"This machine's record of its name at /state\\x0alooks: forged/machine can't be read (EIO)",
		);
	});
});

describe("a turn's failures, where more fail than there are places", () => {
	// The day is one a sayer that starts afresh begins at the lowest
	// key on, for the counts these cases use (see the last of them).
	beforeEach(() => {
		vi.useFakeTimers({ toFake: ["Date", "performance"] });
		vi.setSystemTime(new Date("2026-03-08T00:00:00Z"));
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	const MORE = "More of a carry's records can't be read than are named here";

	/** What is said of the record named `name`. */
	const said = (name: string): string =>
		`A carry's record at /scratch/${name} can't be read (EIO)`;

	/** What a turn that asked of `names`, in that order, failed with. */
	const failed = (...names: string[]): RecordUnread[] =>
		names.map((name) => new RecordUnread(`/scratch/${name}`, "EIO"));

	// Given to whichever was asked of first, the places went to the
	// same names each day, and one past the count was never named.
	it("names, a day on, the place it left unnamed", () => {
		const say = sayerOfTurns(2);
		expect(say(failed("a", "b", "c"))).toEqual([said("a"), said("b"), MORE]);
		expect(say(failed("a", "b", "c")), "within the day").toEqual([]);

		vi.advanceTimersByTime(DAY);
		expect(say(failed("a", "b", "c")), "the second day").toEqual([
			said("c"),
			said("a"),
			MORE,
		]);
		vi.advanceTimersByTime(DAY);
		expect(say(failed("a", "b", "c")), "the third").toEqual([
			said("b"),
			said("c"),
			MORE,
		]);
	});

	// A host that lives for weeks frees its places at different hours.
	it("gives a place that frees to the one left unnamed, not back to its holder", () => {
		const say = sayerOfTurns(2);
		expect(say(failed("a"))).toEqual([said("a")]);
		vi.advanceTimersByTime(DAY / 2);
		expect(say(failed("a", "b", "c"))).toEqual([said("b"), MORE]);
		expect(say(failed("a", "b", "c")), "a turn with no place").toEqual([]);

		vi.advanceTimersByTime(DAY / 2);
		expect(say(failed("a", "b", "c")), "a's place frees").toEqual([said("c")]);
		vi.advanceTimersByTime(DAY / 2);
		expect(say(failed("a", "b", "c")), "b's frees, and a waited").toEqual([
			said("a"),
			MORE,
		]);
	});

	// A turn its places hold whole takes nobody's turn. Moved back by
	// one, the turn gave the next free place to the same name each day.
	it("keeps whose turn it is through a turn its places hold whole", () => {
		const say = sayerOfTurns(2);
		expect(say(failed("a"))).toEqual([said("a")]);
		expect(say(failed("a", "b", "c"))).toEqual([said("b"), MORE]);

		vi.advanceTimersByTime(DAY);
		expect(say(failed("a")), "a turn that fits").toEqual([said("a")]);
		expect(say(failed("a", "b", "c")), "the turn is still c's").toEqual([
			said("c"),
			MORE,
		]);
	});

	// The clock asks of the newest look first: whoever makes a new
	// look each day would else take a place each day.
	it("names the same places whatever the order they were asked of in", () => {
		const say = sayerOfTurns(2);

		expect(say(failed("c", "b", "a"))).toEqual([said("a"), said("b"), MORE]);
	});

	// With a place to spare, so that the count of places hides nothing.
	it("says a place a turn holds twice once", () => {
		const say = sayerOfTurns(3);

		expect(say(failed("b", "a", "b"))).toEqual([said("a"), said("b")]);
	});

	// Where its places hold all a turn failed with, nobody's turn is
	// taken: the lines come in the order of their keys.
	it("says a turn its places hold whole by its keys, whoever was named last", () => {
		const say = sayerOfTurns(2);
		expect(say(failed("a", "b", "c"))).toEqual([said("a"), said("b"), MORE]);

		vi.advanceTimersByTime(DAY);
		expect(say(failed("c", "a")), "though the turn is c's").toEqual([
			said("a"),
			said("c"),
		]);
	});

	// Taking turns keeps no place back for one whose turn it is: a
	// place stands empty only where no failure of the turn is unsaid.
	it("names what is unsaid wherever the turn stands, while a place is free", () => {
		const say = sayerOfTurns(2);
		expect(say(failed("a", "b", "c"))).toEqual([said("a"), said("b"), MORE]);

		vi.advanceTimersByTime(DAY);
		expect(say(failed("b")), "though the turn is c's").toEqual([said("b")]);
		expect(say(failed("a")), "and the last place").toEqual([said("a")]);
		expect(say(failed("c"))).toEqual([MORE]);
	});

	// The machine's record holds every ended session's question, so
	// its lines come before any carry's.
	it("says the machine's record first, and each count's own word that more fail", () => {
		const say = sayerOfTurns(1);
		const record = "/state/mycelium/machine";
		const ways = ["ELOOP", "EMFILE", "EISDIR", "EIO", "EACCES"].map(
			(code) => new MachineUnread(record, code),
		);

		expect(say([...failed("b", "a"), ...ways])).toEqual([
			...["EACCES", "EIO", "EISDIR", "ELOOP"].map(
				(code) =>
					`This machine's record of its name at ${record} can't be read (${code})`,
			),
			`This machine's record of its name at ${record} fails in more ways than are named here`,
			said("a"),
			MORE,
		]);
	});

	// A sayer forgets whose turn it was when its process starts anew,
	// as a host's does at each lay. Started from the day, one that
	// starts anew each day still names each place in its turn. The
	// day is the wall clock's: a process started anew has run no day,
	// so the last step moves the wall clock alone.
	it("starts, where it knows no turn, from where the day puts it", () => {
		expect(sayerOfTurns(2)(failed("a", "b", "c"))).toEqual([
			said("a"),
			said("b"),
			MORE,
		]);
		expect(sayerOfTurns(2)(failed("a", "b", "c")), "anew that day").toEqual([
			said("a"),
			said("b"),
			MORE,
		]);

		vi.setSystemTime(Date.now() + DAY);
		expect(sayerOfTurns(2)(failed("a", "b", "c")), "anew a day on").toEqual([
			said("c"),
			said("a"),
			MORE,
		]);
	});
});
