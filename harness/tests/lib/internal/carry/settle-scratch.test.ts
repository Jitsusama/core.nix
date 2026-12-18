/**
 * Letting go of what a scratch still holds on the machine its session
 * left: only on the landing's word that it holds all of it, held
 * against this machine's own copy of the archive, entry by entry, and
 * never what was written here since, what a process works in, or a
 * repository.
 */

import { createHash } from "node:crypto";
import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	doneFileOf,
	type Handover,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import {
	type LeftAsked,
	type LeftLine,
	restsOn,
	shedLeft,
} from "../../../../lib/internal/carry/settle-scratch.ts";
import { folder, removeAll } from "./support/machines.ts";
import { carriedAway, SESSION } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const A = "QEST-20261116-A";
const ARCHIVE = `${SESSION}.scratch.tar`;
const FIRST =
	"No settle on this machine had named an entry of a scratch that would go, so this one names it and takes none.";

/** A machine: a home, a root of scratches and the record its settles keep. */
function machine() {
	return {
		home: folder(made, "home"),
		root: folder(made, "scratches"),
		state: join(folder(made, "state"), "carry-settle"),
	};
}
type Machine = ReturnType<typeof machine>;

/**
 * The scratch of `hypha` on the machine kestrel, its one session
 * carried away: a note of 5 bytes and a run's log of 4 that went, a
 * folder of build output of 1 and a temporary folder that stayed,
 * with what `more` writes in it before it is packed.
 */
async function left(
	at: Machine,
	hypha = A,
	more: (scratch: string) => void = () => {},
) {
	const scratch = join(at.root, hypha);
	for (const [path, holds] of [
		["notes.md", "kept\n"],
		["runs/one/log.txt", "ran\n"],
		["node_modules/x/i.js", "x"],
		["tmp/build/out.o", "built"],
	] as const) {
		disk.mkdirSync(join(scratch, path, ".."), { recursive: true });
		disk.writeFileSync(join(scratch, path), holds);
	}
	more(scratch);
	const from = join(scratch, "handover", "kestrel");
	await carriedAway({ home: at.home, from }, hypha, [], scratch);
	return { scratch, from };
}

/** The done file of the carry in `from`, as it is read. */
function doneIn(from: string): Handover {
	const done = readHandover(doneFileOf(from, SESSION));
	if (done === undefined) throw new Error("no done file was written");
	return done;
}

/** The done file in `from` written anew as `change` makes it. */
function doneAnew(
	from: string,
	change: (done: Record<string, unknown>) => Record<string, unknown>,
): void {
	const file = doneFileOf(from, SESSION);
	const done = JSON.parse(disk.readFileSync(file, "utf8"));
	disk.writeFileSync(file, JSON.stringify(change(done)));
}

/**
 * What the node of osprey hands of the carry in `from`: its arrival
 * there whole, a second after the done file was written, the scratch
 * laid whole and the archive taken by its bytes and sum, but for what
 * `over` says of that arrival.
 */
function landed(from: string, over: Record<string, unknown> = {}) {
	const packed = disk.readFileSync(join(from, ARCHIVE));
	const at = new Date(Date.parse(String(doneIn(from).at)) + 1000).toISOString();
	return {
		on: "osprey",
		arrival: {
			session: SESSION,
			at,
			whole: true,
			from: "kestrel",
			scratch: { laid: true, files: 2, stayed: [] },
			scratchTaken: {
				file: ARCHIVE,
				bytes: packed.length,
				sha256: createHash("sha256").update(packed).digest("hex"),
				at,
			},
			...over,
		},
	};
}

/** An asking of the carry in `from`, and what it said and whether a carry lay there. */
async function asked(at: Machine, from: string, over: Partial<LeftAsked> = {}) {
	const lines: LeftLine[] = [];
	const ran = await shedLeft({
		from,
		here: "kestrel",
		session: SESSION,
		handed: over.handed ?? landed(from),
		apart: false,
		seated: () => undefined,
		holderOf: async () => undefined,
		openIn: async () => undefined,
		state: at.state,
		say: (line) => lines.push(line),
		...over,
	});
	return { ran, lines };
}

/** A machine one of whose askings has named an entry that would go. */
async function machineThatListed() {
	const at = machine();
	await asked(at, (await left(at, "QEST-20261116-FIRST")).from);
	return at;
}

/** What the machine's record holds of `hypha`, each line without its time. */
function recorded(at: Machine, hypha = A) {
	return disk
		.readFileSync(join(at.state, "shed.jsonl"), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line))
		.filter((line) => line.hypha === hypha)
		.map(({ at: _at, hypha: _hypha, session: _session, ...line }) => line);
}

/** The lines of one asking that say an entry of `scratch` stays, by its name. */
const stayed = (lines: readonly LeftLine[], scratch: string) =>
	Object.fromEntries(
		lines
			.filter((line) => line.did === "stays")
			.map((line) => [line.path.slice(scratch.length + 1), line.why]),
	);

/** The names that stand right in `scratch`. */
const standing = (scratch: string) => disk.readdirSync(scratch).sort();

describe("a machine's first scratch whose entries would go", () => {
	it("has each named with its bytes and left, and neither its handover nor its temporary folder is asked of", async () => {
		const at = machine();
		const { scratch, from } = await left(at);

		const { ran, lines } = await asked(at, from);

		const line = { kind: "scratch", did: "listed", why: FIRST };
		expect(ran, "a carry lay there").toBe(true);
		expect(lines).toEqual([
			{ ...line, path: join(scratch, "node_modules"), bytes: 1 },
			{ ...line, path: join(scratch, "notes.md"), bytes: 5 },
			{ ...line, path: join(scratch, "runs"), bytes: 4 },
		]);
		expect(standing(scratch)).toEqual([
			"handover",
			"node_modules",
			"notes.md",
			"runs",
			"tmp",
		]);
		expect(recorded(at)).toEqual(lines);
	});

	it("stays, and the asking after it takes its own, each written down as going, with the landing's word, before it goes", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const { on, arrival } = landed(from);

		const { lines } = await asked(at, from);

		const went = (name: string, bytes: number) => ({
			kind: "scratch",
			path: join(scratch, name),
			did: "let go",
			bytes,
		});
		expect(lines).toEqual([
			went("node_modules", 1),
			went("notes.md", 5),
			went("runs", 4),
		]);
		expect(standing(scratch), "what a settle of the trees sheds").toEqual([
			"handover",
			"tmp",
		]);
		expect(disk.existsSync(join(from, ARCHIVE)), "its own archive").toBe(true);
		expect(
			disk.existsSync(join(at.root, "QEST-20261116-FIRST", "notes.md")),
			"the one only named",
		).toBe(true);
		const rests = { on, taken: arrival.scratchTaken };
		expect(recorded(at).slice(0, 2)).toEqual([
			{ path: join(scratch, "node_modules"), did: "going", bytes: 1, rests },
			went("node_modules", 1),
		]);
	});
});

describe("an entry of a scratch a session left", () => {
	it("stays where a file in it was made here since it was packed, and the rest goes", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		disk.writeFileSync(join(scratch, "runs", "one", "later.txt"), "since\n");

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({
			runs: '"runs/one/later.txt" is neither in the archive that went nor named by the done file as made again, so this machine holds the only copy of it.',
		});
		expect(standing(scratch)).toEqual(["handover", "runs", "tmp"]);
	});

	it("stays where a file in it was written here after it was packed", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const log = join(scratch, "runs", "one", "log.txt");
		disk.writeFileSync(log, "ran again\n");
		const later = Date.now() / 1000 + 3600;
		disk.utimesSync(log, later, later);

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({
			runs: '"runs/one/log.txt" was written here after it was packed, so this machine holds the newer one.',
		});
		expect(disk.readFileSync(log, "utf8")).toBe("ran again\n");
		expect(disk.existsSync(join(scratch, "notes.md")), "the note").toBe(false);
	});

	it("stays where a repository lies in it, one made bare too", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at, A, (top) => {
			disk.mkdirSync(join(top, "labs"));
			disk.writeFileSync(join(top, "labs", "try.txt"), "tried\n");
		});
		disk.mkdirSync(join(scratch, "runs", "one", ".git"));
		for (const name of ["objects", "refs"]) {
			disk.mkdirSync(join(scratch, "labs", "mirror", name), {
				recursive: true,
			});
		}
		disk.writeFileSync(join(scratch, "labs", "mirror", "HEAD"), "ref: x\n");

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({
			labs: 'A repository lies in it at "labs/mirror".',
			runs: 'A repository lies in it at "runs/one".',
		});
		expect(disk.existsSync(join(scratch, "labs", "try.txt")), "labs").toBe(
			true,
		);
	});

	it("stays where something live stands in it, or a process holds a file open in it, or this machine can't say which do", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const runs = join(scratch, "runs");

		const { lines } = await asked(at, from, {
			holderOf: async (path) =>
				path === runs ? "Process 41 runs in it." : undefined,
			openIn: async (path) =>
				path.endsWith("notes.md")
					? 42
					: path.endsWith("node_modules")
						? "untold"
						: undefined,
		});

		expect(stayed(lines, scratch)).toEqual({
			node_modules:
				"This machine doesn't say which files its processes hold open, so whether one works in it can't be told.",
			"notes.md": "Process 42 has a file open in it.",
			runs: "Process 41 runs in it.",
		});
		expect(standing(scratch)).toHaveLength(5);
	});

	it("stays where it can't be written down before it goes", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		disk.unlinkSync(join(at.state, "shed.jsonl"));
		disk.mkdirSync(join(at.state, "shed.jsonl"));

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)["notes.md"]).toBe(
			"It couldn't be written down in this machine's record before it goes, so it stays.",
		);
		expect(standing(scratch)).toHaveLength(5);
	});

	it("goes at the asking after one that was cut short, what went before being no lack", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		disk.unlinkSync(join(scratch, "notes.md"));
		disk.unlinkSync(join(scratch, "runs", "one", "log.txt"));

		const { lines } = await asked(at, from);

		expect(lines.map(({ path, did, bytes }) => [path, did, bytes])).toEqual([
			[join(scratch, "node_modules"), "let go", 1],
			[join(scratch, "runs"), "let go", 0],
		]);
		expect(standing(scratch)).toEqual(["handover", "tmp"]);
	});
});

describe("a scratch a session left stays whole", () => {
	/** What one asking said of the whole scratch, where it said only that. */
	async function whole(
		change: (carry: { scratch: string; from: string }) => void,
		over: (from: string) => Partial<LeftAsked> = () => ({}),
	) {
		const at = await machineThatListed();
		const carry = await left(at);
		const handed = landed(carry.from);
		change(carry);
		const { lines } = await asked(at, carry.from, {
			handed,
			...over(carry.from),
		});
		expect(standing(carry.scratch), "nothing went").toHaveLength(5);
		expect(lines).toEqual([
			{
				kind: "scratch",
				path: carry.scratch,
				did: "stays",
				why: expect.any(String),
			},
		]);
		return lines[0]?.why;
	}

	it("where this asking can't see the machine's processes", async () => {
		expect(
			await whole(
				() => {},
				() => ({ apart: true }),
			),
		).toBe(
			"This settle runs in a process space of its own, where it can't see whether a process of the machine works in the scratch, so nothing of it goes.",
		);
	});

	it("where a session of its hypha is seated here, the carried one among them", async () => {
		const asks: string[] = [];
		const why = await whole(
			() => {},
			() => ({
				seated: (hypha, but) => {
					asks.push(`${hypha} but ${JSON.stringify(but)}`);
					return "Session s-1 of its hypha runs on this machine, or may.";
				},
			}),
		);

		expect(why).toBe("Session s-1 of its hypha runs on this machine, or may.");
		expect(asks, "none is left out").toEqual([`${A} but ""`]);
	});

	it("where this machine's own copy of the archive is gone", async () => {
		const why = await whole(({ from }) => disk.unlinkSync(join(from, ARCHIVE)));

		expect(why).toBe(
			"This machine's own copy of the archive is gone from beside its done file, so nothing here says which carry osprey laid.",
		);
	});

	it("where the landing took an archive of another sum than this machine's own copy", async () => {
		const why = await whole(
			() => {},
			(from) => {
				const { on, arrival } = landed(from);
				const taken = { ...arrival.scratchTaken, sha256: "0".repeat(64) };
				return { handed: { on, arrival: { ...arrival, scratchTaken: taken } } };
			},
		);

		expect(why).toBe(
			"This machine's own copy of the archive is another, by its bytes or its SHA-256, than the one osprey took, so osprey laid another carry's.",
		);
	});

	it("where a file the archive holds stands here as another, written no later", async () => {
		const why = await whole(({ scratch }) => {
			const note = join(scratch, "notes.md");
			disk.writeFileSync(note, "other\n");
			disk.utimesSync(note, 1_000_000_000, 1_000_000_000);
		});

		expect(why).toMatch(
			/^This machine's own copy of the archive doesn't hold against the scratch: /,
		);
	});

	it("where a link stands for the scratch", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const aside = join(folder(made, "aside"), A);
		disk.renameSync(scratch, aside);
		disk.symlinkSync(aside, scratch);

		const { lines } = await asked(at, from);

		expect(lines.map((line) => line.why)).toEqual([
			"A link stands on the way to the scratch or to its handover folder, so what lies there may be another's.",
		]);
		expect(standing(aside), "nothing went").toHaveLength(5);
	});
});

describe("a session no carry of which lies on a machine", () => {
	it("has nothing said of it and nothing written down", async () => {
		const at = machine();
		const { scratch, from } = await left(at);
		const handed = landed(from);
		disk.unlinkSync(doneFileOf(from, SESSION));

		const { ran, lines } = await asked(at, from, { handed });

		expect(ran, "no carry lay there").toBe(false);
		expect(lines).toEqual([]);
		expect(disk.existsSync(at.state), "no record").toBe(false);
		expect(standing(scratch)).toHaveLength(5);
	});

	it("is so where its done file names another hypha than the one its handover lies in", async () => {
		const at = machine();
		const { from } = await left(at);
		const handed = landed(from);
		doneAnew(from, (done) => ({ ...done, quest: "QEST-20261116-B" }));

		const { ran, lines } = await asked(at, from, { handed });

		expect(ran, "no carry of that hypha").toBe(false);
		expect(lines).toEqual([]);
	});
});

describe("what a landing's word gives a letting-go to rest on", () => {
	/** A carry's done file and what osprey hands of it. */
	async function carry() {
		const { from } = await left(machine());
		return { done: doneIn(from), handed: landed(from), from };
	}

	it("is the machine landed on and the archive it took, where the word is of this carry laid whole", async () => {
		const { done, handed } = await carry();

		expect(restsOn(done, handed, "kestrel")).toEqual({
			on: "osprey",
			taken: handed.arrival.scratchTaken,
		});
	});

	it.each([
		["names no machine", () => ({ arrival: {} }), /names no machine/],
		[
			"is of another session",
			(h: Handed) => over(h, { session: "s-2" }),
			/isn't that this session arrived there whole/,
		],
		[
			"is of an arrival that didn't come whole",
			(h: Handed) => over(h, { whole: false }),
			/isn't that this session arrived there whole/,
		],
		[
			"names no machine it came from, as an older harness's doesn't",
			(h: Handed) => over(h, { from: undefined }),
			/doesn't name this machine as the one the session came from/,
		],
		[
			"names another machine it came from",
			(h: Handed) => over(h, { from: "skiff" }),
			/doesn't name this machine as the one the session came from/,
		],
		[
			"is stamped before this carry's done file",
			(h: Handed) => over(h, { at: "2026-12-01T00:00:00.000Z" }),
			/is of an earlier carry/,
		],
		[
			"bears no time",
			(h: Handed) => over(h, { at: undefined }),
			/is of an earlier carry/,
		],
		[
			"says the scratch wasn't laid",
			(h: Handed) => over(h, { scratch: { laid: false, stayed: [] } }),
			/doesn't say the scratch was laid whole there/,
		],
		[
			"says more of the scratch is still to come",
			(h: Handed) =>
				over(h, { scratch: { laid: true, stayed: [], more: { bytes: 1 } } }),
			/doesn't say the scratch was laid whole there/,
		],
		[
			"names no archive taken",
			(h: Handed) => over(h, { scratchTaken: undefined }),
			/doesn't say it held the archive against the scratch it laid and took it away/,
		],
		[
			"names an archive taken by no SHA-256",
			(h: Handed) =>
				over(h, {
					scratchTaken: { ...h.arrival.scratchTaken, sha256: "abc" },
				}),
			/doesn't say it held the archive against the scratch it laid and took it away/,
		],
		[
			"names an archive of another name taken",
			(h: Handed) =>
				over(h, {
					scratchTaken: {
						...h.arrival.scratchTaken,
						file: "s-2.scratch.tar",
					},
				}),
			/took an archive of another name/,
		],
	])("is nothing where the word %s", async (_what, change, why) => {
		const { done, handed } = await carry();

		const rests = restsOn(done, change(handed), "kestrel");

		expect(rests).toEqual({ why: expect.stringMatching(why) });
	});

	it.each([
		[
			"says part of the scratch crossed ahead",
			(scratch: Record<string, unknown>) => ({
				...scratch,
				ahead: { files: 1 },
			}),
			/crossed ahead of the carry/,
		],
		[
			"names no one archive, as a scratch in parts doesn't",
			({ file: _file, ...scratch }: Record<string, unknown>) => scratch,
			/names no one archive the scratch went in/,
		],
		[
			"doesn't say what stayed",
			({ stayed: _stayed, ...scratch }: Record<string, unknown>) => scratch,
			/doesn't say what of the scratch stayed here/,
		],
		[
			"names something needed that stayed",
			(scratch: Record<string, unknown>) => ({
				...scratch,
				stayed: [{ path: "big.bin", why: "too large", needed: true }],
				stayedNeeded: 1,
			}),
			/says "big.bin" stayed here and is needed/,
		],
		[
			"counts something needed that stayed without naming it",
			(scratch: Record<string, unknown>) => ({ ...scratch, stayedNeeded: 2 }),
			/counts 2 needed that stayed here without naming them/,
		],
	])("is nothing where the done file %s", async (_what, change, why) => {
		const { from, handed } = await carry();
		doneAnew(from, (done) => ({
			...done,
			scratch: change(done.scratch as Record<string, unknown>),
		}));

		const rests = restsOn(doneIn(from), handed, "kestrel");

		expect(rests).toEqual({ why: expect.stringMatching(why) });
	});
});

type Handed = ReturnType<typeof landed>;

/** What was handed with its arrival saying `change` over what it said. */
function over(handed: Handed, change: Record<string, unknown>) {
	return { on: handed.on, arrival: { ...handed.arrival, ...change } };
}
