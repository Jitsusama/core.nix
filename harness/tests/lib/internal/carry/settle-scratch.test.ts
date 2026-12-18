/**
 * Letting go of what a scratch still holds on the machine its session
 * left: only on the landing's word that it holds all of it, held
 * against this machine's own copy of the archive, entry by entry, and
 * never what was written here since, what a process works in, a
 * repository, or what its hypha shares.
 */

import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	type LeftAsked,
	type LeftLine,
	shedLeft,
} from "../../../../lib/internal/carry/settle-scratch.ts";
import {
	A,
	ARCHIVE,
	doneAnew,
	landed,
	left,
	type Machine,
	machine as machineIn,
} from "./support/left-scratch.ts";
import { folder, removeAll } from "./support/machines.ts";
import { SESSION } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));
const machine = () => machineIn(made);

const ONLY =
	"is neither in the archive that went nor made again by this machine's rules, so this machine holds the only copy of it.";
const LINKED =
	"A link stands on the way to the scratch or to its handover folder, so what lies there may be another's.";
const SHARED =
	"Its hypha's share names it for sharing, so a file removed from it here is taken away on every machine sharing it.";
const FIRST =
	"No settle on this machine had named an entry of a scratch that would go, so this one names it and takes none. The same asking made again takes it.";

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
		away: () => true,
		shared: () => [],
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
			runs: `"runs/one/later.txt" ${ONLY}`,
		});
		expect(standing(scratch)).toEqual(["handover", "runs", "tmp"]);
	});

	it("stays where a file was made here in the place of a folder that went, or a link lies in it", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at, A, (top) => {
			disk.mkdirSync(join(top, "labs", "empty"), { recursive: true });
			disk.writeFileSync(join(top, "labs", "try.txt"), "tried\n");
		});
		disk.rmdirSync(join(scratch, "labs", "empty"));
		disk.writeFileSync(join(scratch, "labs", "empty"), "made since\n");
		disk.symlinkSync("/etc/hostname", join(scratch, "runs", "one", "link"));

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({
			labs: `"labs/empty" ${ONLY}`,
			runs: `"runs/one/link" ${ONLY}`,
		});
		expect(disk.readFileSync(join(scratch, "labs", "empty"), "utf8")).toBe(
			"made since\n",
		);
	});

	it("that is a link is asked after as a file is, and what it names is never entered", async () => {
		const at = await machineThatListed();
		const apart = folder(made, "apart");
		disk.writeFileSync(join(apart, "theirs.txt"), "another's\n");
		const { scratch, from } = await left(at);
		disk.symlinkSync(apart, join(scratch, "since"));

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({ since: `"since" ${ONLY}` });
		expect(standing(scratch)).toEqual(["handover", "since", "tmp"]);
		expect(disk.readdirSync(apart)).toEqual(["theirs.txt"]);
	});

	it("that was a link when it was packed keeps the whole scratch, since no link goes with a carry", async () => {
		const at = await machineThatListed();
		const apart = folder(made, "apart");
		disk.writeFileSync(join(apart, "theirs.txt"), "another's\n");
		const { scratch, from } = await left(at, A, (top) => {
			disk.symlinkSync(apart, join(top, "went"));
		});

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({
			"": `This carry's done file says "went" stayed here and is needed, so this machine holds the only copy of it.`,
		});
		expect(standing(scratch)).toContain("notes.md");
		expect(disk.readdirSync(apart)).toEqual(["theirs.txt"]);
	});

	it("goes by its own name alone, whatever path past the scratch the done file says stayed", async () => {
		const at = await machineThatListed();
		const other = join(at.root, "QEST-20261116-OTHER");
		disk.mkdirSync(join(other, "node_modules"), { recursive: true });
		disk.writeFileSync(join(other, "node_modules", "i.js"), "theirs");
		const { scratch, from } = await left(at);
		doneAnew(from, (done) => {
			const scratch = done.scratch as { stayed: object[] };
			const forged = ["../QEST-20261116-OTHER/node_modules/", "..", "/etc/"];
			const stayed = forged.map((path) => ({
				path,
				why: "build output",
				needed: false,
			}));
			return {
				...done,
				scratch: { ...scratch, stayed: [...scratch.stayed, ...stayed] },
			};
		});

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({});
		expect(standing(scratch)).toEqual(["handover", "tmp"]);
		expect(
			disk.existsSync(join(at.root, "QEST-20261116-FIRST")),
			"the scratch beside it",
		).toBe(true);
		expect(disk.readdirSync(join(other, "node_modules"))).toEqual(["i.js"]);
	});

	it("stays where the done file calls made again what this machine's rules don't, by its name or by what it is", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at, A, (top) => {
			disk.mkdirSync(join(top, "labs", "result-final"), { recursive: true });
			disk.writeFileSync(join(top, "labs", "result-final", "out.txt"), "x");
		});
		doneAnew(from, (done) => {
			const scratch = done.scratch as { stayed: object[] };
			const forged = { path: "runs/", why: "build output", needed: false };
			return {
				...done,
				scratch: { ...scratch, stayed: [...scratch.stayed, forged] },
			};
		});
		disk.writeFileSync(join(scratch, "runs", "one", "later.txt"), "since\n");
		disk.mkdirSync(join(scratch, "node_modules2"));
		disk.writeFileSync(join(scratch, "node_modules2", "i.js"), "y");

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({
			labs: `"labs/result-final/out.txt" ${ONLY}`,
			node_modules2: `"node_modules2/i.js" ${ONLY}`,
			runs: `"runs/one/later.txt" ${ONLY}`,
		});
		expect(disk.existsSync(join(scratch, "node_modules")), "its build").toBe(
			false,
		);
	});

	it("stays where a file in it was written, to the same bytes and time, while an entry before it was judged", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const log = join(scratch, "runs", "one", "log.txt");

		const { lines } = await asked(at, from, {
			holderOf: async (path) => {
				if (!path.endsWith("node_modules")) return undefined;
				const { atime, mtime } = disk.statSync(log);
				disk.writeFileSync(log, "RAN\n");
				disk.utimesSync(log, atime, mtime);
				return undefined;
			},
		});

		expect(stayed(lines, scratch)).toEqual({
			runs: '"runs/one/log.txt" was written here since it was held against the archive, so this machine holds the newer one.',
		});
		expect(disk.readFileSync(log, "utf8")).toBe("RAN\n");
	});

	it("stays where the landing left a file of it unlaid, a newer one standing there", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const unlaid = [{ path: "runs/one/log.txt", why: "newer here" }];
		const handed = landed(from, {
			scratch: { laid: true, files: 1, stayed: unlaid },
		});

		const { lines } = await asked(at, from, { handed });

		expect(stayed(lines, scratch)).toEqual({
			runs: 'osprey left "runs/one/log.txt" unlaid, a newer one standing there, so this machine holds the only copy of it as it went.',
		});
		expect(standing(scratch)).toEqual(["handover", "runs", "tmp"]);
	});

	it("stays where its hypha's share names it, since a file removed from it goes on every machine sharing it", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const asks = new Set<string>();

		const { lines } = await asked(at, from, {
			shared: (hypha) => {
				asks.add(hypha);
				return ["handover", "runs"];
			},
		});

		expect(stayed(lines, scratch)).toEqual({ runs: SHARED });
		expect([...asks]).toEqual([A]);
		expect(standing(scratch)).toEqual(["handover", "runs", "tmp"]);
	});

	it("stays where its hypha's share came to name it after the asking began, read again as late as its removal", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		let named = false;

		const { lines } = await asked(at, from, {
			openIn: async (path) => {
				named ||= path === join(scratch, "runs");
				return undefined;
			},
			shared: () => (named ? ["runs"] : []),
		});

		expect(stayed(lines, scratch)).toEqual({ runs: SHARED });
		expect(standing(scratch)).toEqual(["handover", "runs", "tmp"]);
	});

	it("stays where its hypha's share moved it aside for another machine's copy, named as that", async () => {
		const at = await machineThatListed();
		const aside = ".runs.before-share-20261218T093000Z";
		const { scratch, from } = await left(at);
		disk.mkdirSync(join(scratch, aside));
		disk.writeFileSync(join(scratch, aside, "log.txt"), "ran\n");

		const { lines } = await asked(at, from);

		expect(stayed(lines, scratch)).toEqual({
			[aside]:
				"Its hypha's share moved it aside here when another machine's copy took its place, so this machine holds the only copy of it.",
		});
		expect(standing(scratch)).toEqual([aside, "handover", "tmp"]);
	});

	it("stays where it couldn't be read through in time", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		let clock = Date.now();

		const { lines } = await asked(at, from, {
			// Half a minute passes at each look at the clock.
			now: () => {
				clock += 30_000;
				return clock;
			},
		});

		expect(stayed(lines, scratch).runs).toBe(
			"It holds more than 500000 entries or couldn't be read through in 20 seconds, so whether all of it went can't be told.",
		);
		expect(disk.existsSync(join(scratch, "notes.md")), "a file alone").toBe(
			false,
		);
	});

	it("stays where a session of its hypha is seated here by the time it would go", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		let asks = 0;

		const { lines } = await asked(at, from, {
			seated: () => {
				asks += 1;
				return asks < 3 ? undefined : "Session s-9 of its hypha runs here.";
			},
		});

		expect(lines.map(({ did, why }) => [did, why])).toEqual([
			["let go", undefined],
			["stays", "Session s-9 of its hypha runs here."],
			["stays", "Session s-9 of its hypha runs here."],
		]);
		expect(standing(scratch)).toEqual(["handover", "notes.md", "runs", "tmp"]);
	});

	it.skipIf(process.getuid?.() === 0)(
		"is said kept, and the asking answers so, where its removal began and didn't finish",
		async () => {
			const at = await machineThatListed();
			const { scratch, from } = await left(at);
			const closed = join(scratch, "runs", "one");
			disk.chmodSync(closed, 0o500);

			const { ran, lines } = await asked(at, from).finally(() =>
				disk.chmodSync(closed, 0o700),
			);

			expect(ran).toBe("kept");
			expect(lines.at(-1)).toEqual({
				kind: "scratch",
				path: join(scratch, "runs"),
				did: "kept",
				why: "Its removal began and didn't finish, so part of it may be gone. The same asking made again takes what is left of it: the system's rm refused it",
			});
			expect(recorded(at).at(-1)).toMatchObject({ did: "kept" });
			expect(disk.existsSync(join(closed, "log.txt")), "its log").toBe(true);
		},
	);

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

	it("where this machine's records don't say the session is away on a carry it hasn't come back from", async () => {
		const asks: string[] = [];
		const why = await whole(
			() => {},
			() => ({
				away: (session) => {
					asks.push(session);
					return false;
				},
			}),
		);

		expect(why).toBe(
			"This machine's own records don't say the session is away on a carry it hasn't come back from, so the scratch here may be the one it works in.",
		);
		expect(asks).toEqual([SESSION]);
	});

	it("where this machine can't read what its hypha shares", async () => {
		const why = await whole(
			() => {},
			() => ({ shared: () => "unread" }),
		);

		expect(why).toBe(
			"This machine's record of what its hypha shares can't be read, so which folders of the scratch are named for sharing can't be told.",
		);
	});

	it("where the done file of another session carried from its hypha says something needed stayed", async () => {
		const why = await whole(({ from }) =>
			doneAnew(
				from,
				(done) => ({
					...done,
					session: "s-2",
					scratch: {
						stayed: [{ path: "big.bin", why: "too large", needed: true }],
						stayedNeeded: 1,
					},
				}),
				"s-2",
			),
		);

		expect(why).toBe(
			'The done file of "s-2", carried from this hypha too, says "big.bin" stayed here and is needed, so this machine holds the only copy of it.',
		);
	});

	it("where the done file of another session carried from its hypha can't be read", async () => {
		const why = await whole(({ from }) =>
			disk.writeFileSync(doneFileOf(from, "s-2"), "{"),
		);

		expect(why).toBe(
			"The done file of \"s-2\", carried from this hypha too, can't be read, so what it says stayed here can't be told.",
		);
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

		expect(lines.map((line) => line.why)).toEqual([LINKED]);
		expect(standing(aside), "nothing went").toHaveLength(5);
	});

	it("where a link stands for its handover folder", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await left(at);
		const aside = join(folder(made, "aside"), "kestrel");
		disk.renameSync(from, aside);
		disk.symlinkSync(aside, from);

		const { lines } = await asked(at, from);

		expect(lines.map((line) => line.why)).toEqual([LINKED]);
		expect(standing(scratch), "nothing went").toHaveLength(5);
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

	it.each([
		["another hypha than the one its handover lies in", "quest", "QEST-1-B"],
		["another session than the one asked of", "session", "s-2"],
	])("is so where its done file names %s", async (_what, names, other) => {
		const at = machine();
		const { from } = await left(at);
		const handed = landed(from);
		doneAnew(from, (done) => ({ ...done, [names]: other }));

		const { ran, lines } = await asked(at, from, { handed });

		expect(ran, "no carry of it").toBe(false);
		expect(lines).toEqual([]);
	});
});
