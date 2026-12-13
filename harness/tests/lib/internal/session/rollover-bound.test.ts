/**
 * How much of the logs a session carries on from one read takes. A
 * seat that had rolled over many times read 3.8 GiB of its old logs in
 * twenty seconds before a compaction on 12 December 2026, looking for
 * a message none of them held, and the machine's memory paid for it
 * out of its person's apps. A read is bounded, and the next carries on
 * where it stopped: the nearest log first and each from its end, since
 * what a session last left on disk lies nearest there. A message wanted
 * for the first time is looked for from the newest end by a walk of its
 * own, so it is found at once whatever an older walk still looks for
 * further back.
 */

import {
	appendFileSync,
	chmodSync,
	closeSync,
	mkdtempSync,
	openSync,
	readFileSync,
	renameSync,
	rmSync,
	statSync,
	truncateSync,
	writeFileSync,
	writeSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	diskFinds,
	type Entry,
	messagesOnDisk,
	messagesOnDiskAsync,
	ROLLOVER_RECORD,
	rollOver,
	writeRolled,
} from "../../../../lib/internal/session/rollover.ts";

const MIB = 1024 * 1024;

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "rollover-bound-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

const user = (text: string) => ({
	role: "user" as const,
	content: text,
	timestamp: Date.now(),
});

const assistant = (text: string) => ({
	role: "assistant" as const,
	content: [{ type: "text" as const, text }],
	api: "anthropic-messages",
	provider: "anthropic",
	model: "claude",
	usage: {
		input: 1,
		output: 1,
		cacheRead: 0,
		cacheWrite: 0,
		totalTokens: 2,
		cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
	},
	stopReason: "stop" as const,
	timestamp: Date.now(),
});

/** Roll a session over into `dir` and open the fresh log as pi would. */
function rolledInto(manager: SessionManager) {
	const rolled = rollOver(manager.getBranch() as unknown as Entry[], {
		parentSession: manager.getSessionFile() ?? "",
		cwd: manager.getCwd(),
		version: manager.getHeader()?.version,
		carried: {},
	});
	if (!rolled) throw new Error("expected a rollover");
	return SessionManager.open(writeRolled(dir, rolled));
}

/**
 * A session that said something early and something late before its
 * compaction, rolled over, with where its old log is.
 */
function rolledOnce() {
	const manager = SessionManager.create(dir, dir);
	const early = manager.appendMessage(user("early said"));
	manager.appendMessage(assistant("early answer"));
	manager.appendMessage(user("between them ".repeat(400)));
	const late = manager.appendMessage(user("late said"));
	manager.appendMessage(assistant("late answer"));
	const kept = manager.appendMessage(user("kept"));
	manager.appendCompaction("what was said", kept, 10);
	const log = manager.getSessionFile() ?? "";
	return { manager, early, late, log, fresh: rolledInto(manager) };
}

/**
 * How many bytes of `log` lie from the line holding `id` to its end,
 * with the newline before that line.
 */
function bytesFrom(log: string, id: string): number {
	const text = readFileSync(log);
	const at = text.indexOf(`"id":"${id}"`);
	expect(at, "the message is in the log").toBeGreaterThan(0);
	return text.length - text.lastIndexOf("\n", at);
}

/**
 * Put `megabytes` of nothing, all holes on disk, before the line of
 * `log` that holds `id`: as lines of a megabyte each, or as one line.
 */
function holesBefore(
	log: string,
	id: string,
	megabytes: number,
	oneLine = false,
): void {
	const text = readFileSync(log);
	const at = text.lastIndexOf("\n", text.indexOf(`"id":"${id}"`)) + 1;
	const fd = openSync(log, "w");
	try {
		writeSync(fd, text.subarray(0, at), 0, at, 0);
		for (let line = oneLine ? megabytes : 1; line <= megabytes; line++) {
			writeSync(fd, "\n", at + line * MIB - 1);
		}
		writeSync(fd, text.subarray(at), 0, text.length - at, at + megabytes * MIB);
	} finally {
		closeSync(fd);
	}
}

/** A log of `lines` empty lines of `each` bytes, all holes on disk. */
function logOfHoles(lines: number, each: number): string {
	const log = join(dir, "held.jsonl");
	const fd = openSync(log, "w");
	try {
		for (let line = 1; line <= lines; line++) {
			writeSync(fd, "\n", line * each - 1);
		}
	} finally {
		closeSync(fd);
	}
	return log;
}

/** A message's line, as pi writes one. */
const lineOf = (id: string, text: string): string =>
	`${JSON.stringify({
		type: "message",
		id,
		parentId: null,
		timestamp: "",
		message: { role: "user", content: text },
	})}\n`;

/** A rollover record's line, naming `parent` as the log before. */
const recordLine = (parent: string): string =>
	`${JSON.stringify({
		type: "custom",
		id: `record-${parent.length}`,
		parentId: null,
		timestamp: "",
		customType: ROLLOVER_RECORD,
		data: { parentSession: parent, parentLeaf: "leaf", carried: {} },
	})}\n`;

/** The branch of a conversation that holds `log` as its older history. */
const carryingOnFrom = (log: string): unknown[] => [
	JSON.parse(recordLine(log)),
];

/** The text of each message read back, in order. */
function texts(entries: readonly Entry[]): string[] {
	return entries.map((entry) => {
		const content = (entry.message as { content?: unknown } | undefined)
			?.content;
		return typeof content === "string" ? content : "";
	});
}

describe("one read of the logs a session carries on from", () => {
	it("takes its bound from a log's end, and carries on towards its start the next time", () => {
		const { early, late, log, fresh } = rolledOnce();
		const wanted = new Set([early, late]);
		const finds = diskFinds();

		const first = messagesOnDisk(
			fresh.getBranch(),
			wanted,
			finds,
			bytesFrom(log, late),
		);

		expect(texts(first)).toEqual(["late said"]);
		expect(finds.unreached, "messages its bound left unreached").toBe(1);
		expect(
			finds.absent.has(early),
			"what it hasn't reached is not found nowhere",
		).toBe(false);

		const second = messagesOnDisk(fresh.getBranch(), wanted, finds);

		expect(texts(second)).toEqual(["early said", "late said"]);
		expect(finds.unreached, "messages its bound left unreached").toBe(0);
	});

	it("reads on to the start of the line its bound ends inside, so every read gets on", () => {
		const { early, late, log, fresh } = rolledOnce();
		// One line of three megabytes between the two.
		holesBefore(log, late, 3, true);
		const wanted = new Set([early]);
		const finds = diskFinds();

		// Into the long line, then a byte a read.
		const first = messagesOnDisk(
			fresh.getBranch(),
			wanted,
			finds,
			bytesFrom(log, late) + MIB,
		);
		let later: Entry[] = [];
		for (let read = 0; read < 4 && later.length === 0; read++) {
			later = messagesOnDisk(fresh.getBranch(), wanted, finds, 1);
		}

		expect(first).toEqual([]);
		expect(texts(later)).toEqual(["early said"]);
	});

	it("goes on into the log before without opening the nearer one again", () => {
		const { early, fresh: first } = rolledOnce();
		const middle = first.appendMessage(user("in the middle"));
		const answer = first.appendMessage(assistant("middle answer"));
		first.appendCompaction("again", answer, 10);
		const nearest = statSync(first.getSessionFile() ?? "").size;
		const second = rolledInto(first);
		const wanted = new Set([early, middle]);
		const finds = diskFinds();

		const read = messagesOnDisk(second.getBranch(), wanted, finds, nearest);

		expect(texts(read)).toEqual(["in the middle"]);
		expect(finds.scanned, "times a log was opened to look").toBe(1);

		const again = messagesOnDisk(second.getBranch(), wanted, finds);

		expect(texts(again)).toEqual(["early said", "in the middle"]);
		expect(finds.scanned, "times a log was opened to look").toBe(2);
	});

	it("looks from the newest end for a message wanted for the first time", () => {
		const { early, late, log, fresh } = rolledOnce();
		const finds = diskFinds();
		// Past the late line, looking for the early one alone.
		messagesOnDisk(
			fresh.getBranch(),
			new Set([early]),
			finds,
			bytesFrom(log, late),
		);

		const read = messagesOnDisk(
			fresh.getBranch(),
			new Set([early, late]),
			finds,
		);

		expect(texts(read)).toEqual(["early said", "late said"]);
	});

	it("finds what a conversation just left on disk while an older walk goes on further back", () => {
		// Far more old history than a read takes: eight megabytes.
		const log = logOfHoles(128, 64 * 1024);
		const branch = carryingOnFrom(log);
		const finds = diskFinds();
		const wanted = new Set(["in-no-log"]);
		const left: string[] = [];

		for (let compaction = 0; compaction < 12; compaction++) {
			// Each compaction leaves one more message on disk, at the log's end.
			appendFileSync(log, lineOf(`left-${compaction}`, `left ${compaction}`));
			wanted.add(`left-${compaction}`);
			left.push(`left ${compaction}`);

			const read = messagesOnDisk(branch, wanted, finds, 2 * MIB);

			expect(texts(read), `after compaction ${compaction}`).toEqual(left);
		}

		expect(
			finds.absent.has("in-no-log"),
			"found nowhere, its walk having reached the log's start",
		).toBe(true);
	});

	it("gives the walk furthest back half of each read, however many begin nearer", () => {
		const log = logOfHoles(128, 64 * 1024);
		const branch = carryingOnFrom(log);
		const finds = diskFinds();
		const wanted = new Set<string>();

		// A message in no log is wanted anew at every read.
		for (let read = 0; read < 16; read++) {
			wanted.add(`in-no-log-${read}`);
			messagesOnDisk(branch, wanted, finds, 2 * MIB);
		}

		expect(
			finds.absent.has("in-no-log-0"),
			"the first walk reached the log's start",
		).toBe(true);
	});

	it("looks for all a walk was begun for, whatever one read wants", () => {
		const { early, late, log, fresh } = rolledOnce();
		const finds = diskFinds();
		const both = new Set([early, late]);
		messagesOnDisk(fresh.getBranch(), both, finds, bytesFrom(log, late));

		// A read between that wants the late one alone passes the early line.
		const between = messagesOnDisk(fresh.getBranch(), new Set([late]), finds);
		const read = messagesOnDisk(fresh.getBranch(), both, finds);

		expect(texts(between)).toEqual(["late said"]);
		expect(texts(read)).toEqual(["early said", "late said"]);
		expect(finds.absent.has(early), "found nowhere").toBe(false);
	});

	it("follows the record furthest on in a log, though a walk stops between two", () => {
		const right = join(dir, "right.jsonl");
		const wrong = join(dir, "wrong.jsonl");
		writeFileSync(right, lineOf("far-back", "far back"));
		writeFileSync(wrong, lineOf("elsewhere", "elsewhere"));
		const nearest = join(dir, "nearest.jsonl");
		writeFileSync(nearest, recordLine(wrong));
		appendFileSync(nearest, lineOf("filler", "between ".repeat(200)));
		appendFileSync(nearest, recordLine(right));
		const branch = carryingOnFrom(nearest);
		const finds = diskFinds();
		const wanted = new Set(["far-back"]);

		// The first read stops between the two records.
		const first = messagesOnDisk(
			branch,
			wanted,
			finds,
			recordLine(right).length + 100,
		);
		const second = messagesOnDisk(branch, wanted, finds);

		expect(first).toEqual([]);
		expect(texts(second)).toEqual(["far back"]);
	});

	it("counts as found nowhere only what a walk to the first log didn't find", () => {
		const { early, fresh } = rolledOnce();
		const wanted = new Set([early, "in-no-log"]);
		const finds = diskFinds();

		messagesOnDisk(fresh.getBranch(), wanted, finds);
		const read = messagesOnDisk(fresh.getBranch(), wanted, finds);

		expect(texts(read)).toEqual(["early said"]);
		expect(finds.absent.has("in-no-log"), "found nowhere").toBe(true);
		expect(finds.scanned, "times a log was opened to look").toBe(1);
	});

	it("ends at a log that names itself as the one it carries on from", () => {
		const { log, fresh } = rolledOnce();
		// As a hosted conversation's log is: its own parent.
		appendFileSync(log, recordLine(log));
		const finds = diskFinds();

		const read = messagesOnDisk(
			fresh.getBranch(),
			new Set(["in-no-log"]),
			finds,
		);

		expect(read).toEqual([]);
		expect(finds.scanned, "times a log was opened to look").toBe(1);
		expect(finds.absent.has("in-no-log"), "found nowhere").toBe(true);
	});

	it("opens no log on a bound of nothing, and keeps looking", () => {
		const { early, fresh } = rolledOnce();
		const finds = diskFinds();

		const read = messagesOnDisk(fresh.getBranch(), new Set([early]), finds, 0);

		expect(read).toEqual([]);
		expect(finds.scanned, "times a log was opened to look").toBe(0);
		expect(finds.unreached, "messages its bound left unreached").toBe(1);
	});

	// Root reads a file whatever its mode, so the log never turns unreadable.
	it.skipIf(process.getuid?.() === 0)(
		"leaves a walk where it stood at a log that can't be read for a while",
		() => {
			const { early, late, log, fresh } = rolledOnce();
			const wanted = new Set([early, late]);
			const finds = diskFinds();
			messagesOnDisk(fresh.getBranch(), wanted, finds, bytesFrom(log, late));
			chmodSync(log, 0o000);
			let unread: Entry[];
			try {
				unread = messagesOnDisk(fresh.getBranch(), wanted, finds);
			} finally {
				chmodSync(log, 0o600);
			}

			expect(unread).toEqual([]);
			// The late line, found before, can't be read where it sits either.
			expect(finds.unreached, "messages still looked for").toBe(2);
			expect(finds.absent.size, "messages found nowhere").toBe(0);
			const read = messagesOnDisk(fresh.getBranch(), wanted, finds);
			expect(texts(read)).toEqual(["early said", "late said"]);
		},
	);

	it("begins again where a log is another file than the one it read", () => {
		const { early, late, log, fresh } = rolledOnce();
		const wanted = new Set([early, late]);
		const finds = diskFinds();
		messagesOnDisk(fresh.getBranch(), wanted, finds, bytesFrom(log, late));
		// Another file under the same name, the early line now its last.
		const lines = readFileSync(log, "utf8").split("\n").filter(Boolean);
		const moved = lines.filter((line) => !line.includes(`"id":"${early}"`));
		moved.push(...lines.filter((line) => line.includes(`"id":"${early}"`)));
		const other = join(dir, "other.jsonl");
		writeFileSync(other, `${moved.join("\n")}\n`);
		renameSync(other, log);

		messagesOnDisk(fresh.getBranch(), wanted, finds);
		const read = messagesOnDisk(fresh.getBranch(), wanted, finds);

		expect(texts(read).sort()).toEqual(["early said", "late said"]);
		expect(finds.absent.has(early), "found nowhere").toBe(false);
	});

	it("begins again where a log is cut shorter than the place a walk stood", () => {
		const { early, late, log, fresh } = rolledOnce();
		const wanted = new Set([early, late]);
		const finds = diskFinds();
		messagesOnDisk(fresh.getBranch(), wanted, finds, bytesFrom(log, late));
		// The same file, cut after the early line.
		const text = readFileSync(log);
		truncateSync(log, text.indexOf("\n", text.indexOf(`"id":"${early}"`)) + 1);

		const cut = messagesOnDisk(fresh.getBranch(), wanted, finds);
		const read = messagesOnDisk(fresh.getBranch(), wanted, finds);

		expect(cut, "what the walk learnt was of a longer file").toEqual([]);
		expect(texts(read)).toEqual(["early said"]);
		expect(finds.absent.has(late), "found nowhere").toBe(true);
	});

	it("hands what a walk still looks for to the older walk it reaches", () => {
		const { early, late, log, fresh } = rolledOnce();
		// Eight lines of a megabyte each lie between the two.
		holesBefore(log, late, 8);
		const branch = fresh.getBranch();
		const finds = diskFinds();
		// Two walks stand in the log, the nearer a line behind its end.
		messagesOnDisk(branch, new Set(["in-no-log"]), finds, 4 * MIB);
		const two = new Set(["in-no-log", "in-none"]);
		messagesOnDisk(branch, two, finds, 4 * MIB);
		// A third reaches the nearer, which then looks for the early line.
		const three = new Set([...two, early]);
		const reached = messagesOnDisk(branch, three, finds, 4 * MIB);

		const read = messagesOnDisk(branch, three, finds);

		expect(reached).toEqual([]);
		expect(texts(read)).toEqual(["early said"]);
	});

	it("holds a reader that waits to the same bound", async () => {
		const { early, late, log, fresh } = rolledOnce();
		const wanted = new Set([early, late]);
		const finds = diskFinds();

		const first = await messagesOnDiskAsync(fresh.getBranch(), wanted, {
			finds,
			most: bytesFrom(log, late),
		});
		const second = await messagesOnDiskAsync(fresh.getBranch(), wanted, {
			finds,
		});

		expect(texts(first)).toEqual(["late said"]);
		expect(texts(second)).toEqual(["early said", "late said"]);
	});

	it("lets a read overtake one that waits, on what both have learnt", async () => {
		const { early, late, fresh } = rolledOnce();
		const wanted = new Set([early, late, "in-no-log"]);
		const finds = diskFinds();

		const waiting = messagesOnDiskAsync(fresh.getBranch(), wanted, { finds });
		const overtook = messagesOnDisk(fresh.getBranch(), wanted, finds);
		const waited = await waiting;
		const after = messagesOnDisk(fresh.getBranch(), wanted, finds);

		expect(texts(overtook)).toEqual(["early said", "late said"]);
		expect(waited, "the read overtaken gives what it had found").toEqual([]);
		expect(texts(after)).toEqual(["early said", "late said"]);
		expect(finds.absent.has("in-no-log"), "found nowhere").toBe(true);
		expect(finds.unreached, "messages still looked for").toBe(0);
	});

	it("leaves a walk where the read that overtook it took it", async () => {
		const { early, log, fresh: first } = rolledOnce();
		// The older log is the longer, so a place in the nearer is one in it.
		holesBefore(log, early, 1);
		const middle = first.appendMessage(user("in the middle"));
		const answer = first.appendMessage(assistant("middle answer"));
		first.appendCompaction("again", answer, 10);
		const nearest = statSync(first.getSessionFile() ?? "").size;
		const second = rolledInto(first);
		const wanted = new Set([early, middle]);
		const finds = diskFinds();

		const waiting = messagesOnDiskAsync(second.getBranch(), wanted, { finds });
		const overtook = messagesOnDisk(second.getBranch(), wanted, finds, nearest);
		await waiting;
		const after = messagesOnDisk(second.getBranch(), wanted, finds);

		expect(texts(overtook)).toEqual(["in the middle"]);
		expect(texts(after)).toEqual(["early said", "in the middle"]);
		expect(finds.absent.has(early), "found nowhere").toBe(false);
	});

	it("takes 64 MiB a read where no bound is named", () => {
		const within = rolledOnce();
		holesBefore(within.log, within.late, 62);
		const past = rolledOnce();
		holesBefore(past.log, past.late, 65);

		const whole = messagesOnDisk(
			within.fresh.getBranch(),
			new Set([within.early]),
			diskFinds(),
		);
		const cut = messagesOnDisk(
			past.fresh.getBranch(),
			new Set([past.early]),
			diskFinds(),
		);

		expect(texts(whole), "63 MiB back").toEqual(["early said"]);
		expect(cut, "66 MiB back").toEqual([]);
	});

	it("reads a log within its bound whole", () => {
		const { early, late, log, fresh } = rolledOnce();

		const read = messagesOnDisk(
			fresh.getBranch(),
			new Set([early, late]),
			diskFinds(),
			statSync(log).size,
		);

		expect(texts(read)).toEqual(["early said", "late said"]);
	});

	it("holds two walks to one bound between them, the furthest taking what the nearer leaves", () => {
		const log = join(dir, "held.jsonl");
		const fd = openSync(log, "w");
		let size = 0;
		const holes = (megabytes: number) => {
			for (let line = 0; line < megabytes * 16; line++) {
				size += 64 * 1024;
				writeSync(fd, "\n", size - 1);
			}
		};
		const said = (id: string, text: string) => {
			size += writeSync(fd, lineOf(id, text), size);
		};
		try {
			// From the log's end: near 4.5 MiB back, deep 5.5 MiB back.
			holes(2);
			said("deep", "deep said");
			holes(1);
			said("near", "near said");
			holes(4.5);
		} finally {
			closeSync(fd);
		}
		const branch = carryingOnFrom(log);
		const finds = diskFinds();
		// One walk, two megabytes back.
		messagesOnDisk(branch, new Set(["deep", "near"]), finds, 2 * MIB);
		appendFileSync(log, lineOf("left", "left said"));
		const wanted = new Set(["deep", "near", "left"]);

		// Of four megabytes the furthest takes two, the walk begun for the
		// line just left one chunk, and the furthest the one left over:
		// five megabytes back in all, past the near line and short of the
		// deep one.
		const second = messagesOnDisk(branch, wanted, finds, 4 * MIB);
		const third = messagesOnDisk(branch, wanted, finds);

		expect(texts(second)).toEqual(["near said", "left said"]);
		expect(texts(third)).toEqual(["deep said", "near said", "left said"]);
	});

	it("reads a log's last line though no newline ends it", () => {
		const log = join(dir, "held.jsonl");
		writeFileSync(log, lineOf("first", "first said"));
		appendFileSync(log, lineOf("last", "last said").trimEnd());

		const read = messagesOnDisk(
			carryingOnFrom(log),
			new Set(["first", "last"]),
			diskFinds(),
		);

		expect(texts(read)).toEqual(["first said", "last said"]);
	});

	it("finds nothing in a log that holds nothing", () => {
		const log = join(dir, "held.jsonl");
		writeFileSync(log, "");
		const finds = diskFinds();

		const read = messagesOnDisk(
			carryingOnFrom(log),
			new Set(["in-no-log"]),
			finds,
		);

		expect(read).toEqual([]);
		expect(finds.absent.has("in-no-log"), "found nowhere").toBe(true);
	});
});

describe("a read of old logs through trouble on disk", () => {
	// Root reads a file whatever its mode, so the log never turns unreadable.
	it.skipIf(process.getuid?.() === 0)(
		"keeps where a message lies through a while its log can't be read",
		() => {
			const { late, log, fresh } = rolledOnce();
			const wanted = new Set([late]);
			const finds = diskFinds();
			messagesOnDisk(fresh.getBranch(), wanted, finds);
			chmodSync(log, 0o000);
			try {
				messagesOnDisk(fresh.getBranch(), wanted, finds);
			} finally {
				chmodSync(log, 0o600);
			}

			// On a bound of nothing only a line found before is read.
			const read = messagesOnDisk(fresh.getBranch(), wanted, finds, 0);

			expect(texts(read)).toEqual(["late said"]);
		},
	);

	it.skipIf(process.getuid?.() === 0)(
		"reads the nearer log though the one before it can't be read",
		() => {
			const older = join(dir, "older.jsonl");
			writeFileSync(older, lineOf("far", "far said"));
			const nearest = join(dir, "nearest.jsonl");
			writeFileSync(nearest, recordLine(older));
			appendFileSync(nearest, lineOf("near-one", "near one"));
			const branch = carryingOnFrom(nearest);
			const finds = diskFinds();
			const wanted = new Set(["far", "near-two"]);
			chmodSync(older, 0o000);
			let unread: Entry[];
			try {
				// A walk goes through the nearest log and stands at the older.
				messagesOnDisk(branch, new Set(["far"]), finds);
				appendFileSync(nearest, lineOf("near-two", "near two"));
				unread = messagesOnDisk(branch, wanted, finds);
			} finally {
				chmodSync(older, 0o600);
			}
			// The nearest and the older for the first walk, then the older
			// once more and the nearest for the second.
			expect(finds.scanned, "times a log was opened to look").toBe(4);

			const read = messagesOnDisk(branch, wanted, finds);

			expect(texts(unread)).toEqual(["near two"]);
			expect(texts(read)).toEqual(["far said", "near two"]);
		},
	);

	it("looks again for a log that was gone when a message is wanted anew", () => {
		const { early, late, log, fresh } = rolledOnce();
		const finds = diskFinds();
		const aside = join(dir, "aside.jsonl");
		renameSync(log, aside);
		messagesOnDisk(fresh.getBranch(), new Set([early]), finds);
		renameSync(aside, log);

		const read = messagesOnDisk(
			fresh.getBranch(),
			new Set([early, late]),
			finds,
		);

		// The early one was looked for while the log was gone.
		expect(texts(read)).toEqual(["late said"]);
		expect(finds.absent.has(early), "found nowhere").toBe(true);
	});

	it("says what a read that began again left unreached", () => {
		const { early, late, log, fresh } = rolledOnce();
		const wanted = new Set([early, late]);
		const finds = diskFinds();
		messagesOnDisk(fresh.getBranch(), wanted, finds, bytesFrom(log, late));
		// The same file, cut after the early line.
		const text = readFileSync(log);
		truncateSync(log, text.indexOf("\n", text.indexOf(`"id":"${early}"`)) + 1);

		messagesOnDisk(fresh.getBranch(), wanted, finds);

		expect(finds.unreached, "messages still to look for").toBe(2);
	});

	it("begins again where a log was written over in place, a walk left inside a line", () => {
		const log = join(dir, "held.jsonl");
		const first = lineOf("first", "first said");
		writeFileSync(log, first);
		appendFileSync(log, lineOf("last", "last said"));
		const branch = carryingOnFrom(log);
		const wanted = new Set(["first"]);
		const finds = diskFinds();
		// A walk stands at the last line's first byte, having read that
		// line and the newline before it.
		messagesOnDisk(
			branch,
			wanted,
			finds,
			lineOf("last", "last said").length + 1,
		);
		// The same file written again, longer: that byte is now inside
		// the first line.
		const fd = openSync(log, "r+");
		try {
			writeSync(
				fd,
				`${lineOf("new", "n")}${first}${lineOf("last", "last said")}`,
				0,
			);
		} finally {
			closeSync(fd);
		}

		messagesOnDisk(branch, wanted, finds);
		const read = messagesOnDisk(branch, wanted, finds);

		expect(texts(read)).toEqual(["first said"]);
		expect(finds.absent.has("first"), "found nowhere").toBe(false);
	});
});
