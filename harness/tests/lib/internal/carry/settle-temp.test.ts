/**
 * Shedding a carried hypha's temporary folder at a settle: it goes
 * only once a settle on the machine has named one, never while a
 * session of the hypha may run here or anything its carry left stands
 * in it, and what else its scratch holds is never touched.
 */

import * as disk from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	type Seats,
	type Shedding,
	seatedIn,
	shedsHere,
	shedTemp,
	type TempLine,
} from "../../../../lib/internal/carry/settle-temp.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
	removeAll,
} from "./support/machines.ts";
import { carriedAway, settledSaid, worktreeIn } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const A = "QEST-20261116-A";
const B = "QEST-20261116-B";
const MAY_RUN = "Session s-2 of its hypha runs on this machine, or may.";
const FIRST =
	"No settle on this machine had named a temporary folder that would go, so this one names it and takes none.";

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
 * The scratch of `hypha` under the machine's root, holding a note and
 * a temporary folder with a file of 5 bytes, its one session carried
 * away from the machine kestrel with the trees `trees` makes in that
 * folder.
 */
async function carriedHypha(
	at: Machine,
	hypha: string,
	trees: (temp: string) => Promise<string[]> = async () => [],
) {
	const scratch = join(at.root, hypha);
	const temp = join(scratch, "tmp");
	disk.mkdirSync(join(temp, "build"), { recursive: true });
	disk.writeFileSync(join(temp, "build", "out.o"), "built");
	disk.writeFileSync(join(scratch, "notes.md"), "kept by hand\n");
	const from = join(scratch, "handover", "kestrel");
	await carriedAway({ home: at.home, from }, hypha, await trees(temp), scratch);
	return { scratch, temp, from };
}

/** A settle's shedding of the carry in `from`, and the lines it said. */
function shedding(
	at: Machine,
	from: string,
	over: Partial<Shedding> = {},
): { lines: TempLine[]; ask: Shedding } {
	const lines: TempLine[] = [];
	return {
		lines,
		ask: {
			roots: [at.root],
			seated: () => undefined,
			state: at.state,
			from,
			session: "s-1",
			home: at.home,
			holderOf: async () => undefined,
			say: (line) => lines.push(line),
			...over,
		},
	};
}

/** What a shedding of the carry in `from` said, as `over` has it. */
async function shed(at: Machine, from: string, over?: Partial<Shedding>) {
	const { lines, ask } = shedding(at, from, over);
	await shedTemp(ask);
	return lines;
}

/** A machine one of whose settles has named a folder that would go. */
async function machineThatListed() {
	const at = machine();
	await shed(at, (await carriedHypha(at, "QEST-20261116-FIRST")).from);
	return at;
}

/** Whether this runs as root, whom no folder's mode stops. */
const ROOT = process.getuid?.() === 0;

/** What the one done file in `from` holds, and a way to write it anew. */
function doneFile(from: string) {
	const file = doneFileOf(from, "s-1");
	return {
		held: JSON.parse(disk.readFileSync(file, "utf8")),
		write: (held: object) => disk.writeFileSync(file, JSON.stringify(held)),
	};
}

/** What the machine's record holds of `hypha`: each line's folder and what was done. */
function recorded(at: Machine, hypha: string) {
	return disk
		.readFileSync(join(at.state, "shed.jsonl"), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line))
		.filter((line) => line.hypha === hypha)
		.map(({ path, did, bytes }) => ({ path, did, bytes }));
}

describe("a machine's first temporary folders that would go", () => {
	it("are each named with its bytes and left, under every root, and nothing else of the scratch is touched", async () => {
		const at = machine();
		const cache = join(folder(made, "cache"), A);
		disk.mkdirSync(join(cache, "tmp"), { recursive: true });
		const { temp, from, scratch } = await carriedHypha(at, A);

		const lines = await shed(at, from, { roots: [at.root, join(cache, "..")] });

		const line = { kind: "scratch", did: "listed", why: FIRST };
		expect(lines).toEqual([
			{ ...line, path: temp, bytes: 5 },
			{ ...line, path: join(cache, "tmp"), bytes: 0 },
		]);
		expect(disk.existsSync(join(temp, "build", "out.o")), "it stands").toBe(
			true,
		);
		expect(disk.existsSync(join(cache, "tmp")), "the other stands").toBe(true);
		expect(disk.existsSync(join(scratch, "notes.md")), "the note").toBe(true);
	});

	it("stay, and a settle after it takes its own carry's, written down as going before it goes", async () => {
		const at = machine();
		const first = await carriedHypha(at, A);
		await shed(at, first.from);
		const second = await carriedHypha(at, B);

		const lines = await shed(at, second.from);

		expect(lines).toEqual([
			{ kind: "scratch", path: second.temp, did: "let go", bytes: 5 },
		]);
		expect(disk.existsSync(first.temp), "the one named stands").toBe(true);
		expect(disk.existsSync(second.temp), "its own is gone").toBe(false);
		expect(recorded(at, A)).toEqual([
			{ path: first.temp, did: "listed", bytes: 5 },
		]);
		expect(recorded(at, B)).toEqual([
			{ path: second.temp, did: "going", bytes: 5 },
			{ path: second.temp, did: "let go", bytes: 5 },
		]);
		for (const one of [first, second]) {
			expect(
				disk.readFileSync(join(one.scratch, "notes.md"), "utf8"),
				"the note stands",
			).toBe("kept by hand\n");
			expect(
				disk.existsSync(doneFileOf(one.from, "s-1")),
				"its handover stands",
			).toBe(true);
		}
	});

	it("leave no mark where a settle finds none that would go", async () => {
		const at = machine();
		const { from } = await carriedHypha(at, A);

		const lines = await shed(at, from, { seated: () => MAY_RUN });
		const after = await shed(at, from);

		expect(lines.map((line) => line.did)).toEqual(["stays"]);
		expect(
			after.map((line) => line.did),
			"the first to name one",
		).toEqual(["listed"]);
	});
});

describe("a temporary folder on a machine that has named one", () => {
	it("goes under each root its hypha has a scratch in", async () => {
		const at = await machineThatListed();
		const cache = join(folder(made, "cache"), A);
		const { temp, from } = await carriedHypha(at, A);
		disk.mkdirSync(join(cache, "tmp"), { recursive: true });

		const lines = await shed(at, from, { roots: [at.root, join(cache, "..")] });

		expect(lines.slice(-2)).toEqual([
			{ kind: "scratch", path: temp, did: "let go", bytes: 5 },
			{ kind: "scratch", path: join(cache, "tmp"), did: "let go", bytes: 0 },
		]);
		expect(disk.readdirSync(cache), "its folder stands, empty").toEqual([]);
	});

	it.skipIf(ROOT)(
		"is written down as going though it then won't go, and is said to stay",
		async () => {
			const at = await machineThatListed();
			const { temp, from, scratch } = await carriedHypha(at, A);
			disk.chmodSync(scratch, 0o555);

			const lines = await shed(at, from).finally(() =>
				disk.chmodSync(scratch, 0o755),
			);

			expect(lines.at(-1)).toMatchObject({
				path: temp,
				did: "stays",
				why: expect.stringContaining(
					"It wouldn't go whole, and part of it may be gone: ",
				),
			});
			expect(recorded(at, A).map((line) => line.did)).toEqual([
				"going",
				"stays",
			]);
			expect(disk.existsSync(temp), "it stands").toBe(true);
		},
	);

	it("stays where its going can't be written down first", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		disk.rmSync(join(at.state, "shed.jsonl"));
		disk.mkdirSync(join(at.state, "shed.jsonl"));

		const lines = await shed(at, from);

		expect(lines.at(-1)).toEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why: "It couldn't be written down in this machine's record before it goes, so it stays.",
		});
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});

	it("stays while another session of its hypha may run here, and no settle of another carry takes it", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const lines = await shed(at, from, {
			seated: (hypha, but) =>
				hypha === A && but === "s-1" ? MAY_RUN : undefined,
		});
		const later = await carriedHypha(at, B);

		const after = await shed(at, later.from);

		expect(lines.at(-1)).toEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why: MAY_RUN,
		});
		expect(after.map((line) => line.path)).toEqual([later.temp]);
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});

	it("stays where the look through it is cut short, by its clock or by a folder it can't read", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const cut = {
			kind: "scratch",
			path: temp,
			did: "stays",
			why: "It holds more than 500000 entries or couldn't be read through in 20 seconds, so whether a repository lies in it can't be told.",
		};
		let clock = 0;
		const now = () => {
			clock += 30_000;
			return clock;
		};

		const late = await shed(at, from, { now });
		disk.chmodSync(join(temp, "build"), 0o000);
		const unread = await shed(at, from).finally(() =>
			disk.chmodSync(join(temp, "build"), 0o755),
		);

		expect(late.at(-1)).toEqual(cut);
		if (!ROOT) expect(unread.at(-1)).toEqual(cut);
		expect(disk.existsSync(join(temp, "build", "out.o")), "it stands").toBe(
			true,
		);
	});

	it("stays where a process works in it", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const why = "Process 7 works inside it.";

		const lines = await shed(at, from, {
			holderOf: async (asked) => (asked === temp ? why : undefined),
		});

		expect(lines.at(-1)).toEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why,
		});
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});

	it("stays where a repository lies in it, a bare one too, naming where", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const bare = join(temp, "build", "mirror");
		for (const name of ["objects", "refs"]) {
			disk.mkdirSync(join(bare, name), { recursive: true });
		}
		disk.writeFileSync(join(bare, "HEAD"), "ref: refs/heads/main\n");

		const lines = await shed(at, from);
		disk.rmSync(bare, { recursive: true });
		disk.mkdirSync(join(temp, "build", "clone", ".git"), { recursive: true });
		const after = await shed(at, from);

		const stays = { kind: "scratch", path: temp, did: "stays" };
		expect(lines.at(-1)).toEqual({
			...stays,
			why: `A repository lies in it at ${bare}.`,
		});
		expect(after.at(-1)).toEqual({
			...stays,
			why: `A repository lies in it at ${join(temp, "build", "clone")}.`,
		});
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});

	it("stays where its carry left in it something it counted needed", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const done = doneFile(from);
		done.held.scratch.stayed.push({
			path: "tmp/lab/",
			why: "a tree its carry left",
			needed: true,
		});
		done.held.scratch.stayedNeeded += 1;
		done.write(done.held);

		const lines = await shed(at, from);

		expect(lines.at(-1)).toEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why: "A carry of its hypha left tmp/lab/ in it and counted it needed.",
		});
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});

	it("stays where another session's carry of its hypha left in it something it counted needed", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const done = doneFile(from);
		const stayed = [
			{ path: "tmp/lab/", why: "a tree its carry left", needed: true },
		];
		disk.writeFileSync(
			doneFileOf(from, "s-2"),
			JSON.stringify({
				...done.held,
				session: "s-2",
				scratch: { ...done.held.scratch, stayed, stayedNeeded: 1 },
			}),
		);

		const lines = await shed(at, from);

		expect(lines.at(-1)).toEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why: "A carry of its hypha left tmp/lab/ in it and counted it needed.",
		});
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});

	it.skipIf(!disk.existsSync("/proc/self/fd"))(
		"stays where a process has a file open in it, though none works in it",
		async () => {
			const at = await machineThatListed();
			const { temp, from } = await carriedHypha(at, A);
			const open = disk.openSync(join(temp, "build", "out.o"), "r");

			const lines = await shed(at, from).finally(() => disk.closeSync(open));

			expect(lines.at(-1)).toEqual({
				kind: "scratch",
				path: temp,
				did: "stays",
				why: `Process ${process.pid} has a file open in it.`,
			});
			expect(disk.existsSync(temp), "it stands").toBe(true);
		},
	);

	it("stays where its carry counted more needed than it named", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const done = doneFile(from);
		done.held.scratch.stayedNeeded += 2;
		done.write(done.held);

		const lines = await shed(at, from);

		expect(lines.at(-1)).toEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why: "A carry of its hypha counted 2 needed that it left without naming, so whether one lies in it can't be told.",
		});
	});

	it("stays where its done file says nothing of what the carry left", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		const done = doneFile(from);
		const { scratch: _, ...rest } = done.held;
		done.write(rest);

		const lines = await shed(at, from);

		expect(lines.at(-1)).toEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why: "A carry of its hypha says nothing in its done file of what it left in the scratch, so whether a tree it left stands in it can't be told.",
		});
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});

	it("says nothing where its done file names another hypha than its scratch is of", async () => {
		const at = await machineThatListed();
		const other = await carriedHypha(at, B);
		const { from } = await carriedHypha(at, A);
		const done = doneFile(from);
		done.write({ ...done.held, quest: B });

		const lines = await shed(at, from);

		expect(lines, "nothing is said").toEqual([]);
		expect(disk.existsSync(other.temp), "the other hypha's stands").toBe(true);
	});

	it("says nothing of one that is a link, or whose scratch is one, and leaves what each leads to", async () => {
		const at = await machineThatListed();
		const { from } = await carriedHypha(at, A);
		const elsewhere = folder(made, "elsewhere");
		disk.mkdirSync(join(elsewhere, "tmp"));
		disk.writeFileSync(join(elsewhere, "tmp", "kept.txt"), "another's\n");
		const linked = folder(made, "linked-temp");
		disk.mkdirSync(join(linked, A));
		disk.symlinkSync(join(elsewhere, "tmp"), join(linked, A, "tmp"));
		const through = folder(made, "linked-scratch");
		disk.symlinkSync(elsewhere, join(through, A));

		const lines = await shed(at, from, { roots: [linked, through] });

		expect(lines, "nothing is said of either").toEqual([]);
		expect(
			disk.existsSync(join(elsewhere, "tmp", "kept.txt")),
			"it stands",
		).toBe(true);
	});
});

describe("a hypha's temporary folder that lies apart from its scratch", () => {
	/** The folder temporary folders lie apart under, holding `hypha`'s with 4 bytes. */
	function tempsWith(hypha: string) {
		const temps = folder(made, "temps");
		const apart = join(temps, hypha);
		disk.mkdirSync(join(apart, "lab"), { recursive: true });
		disk.writeFileSync(join(apart, "lab", "core"), "dump");
		return { temps, apart };
	}

	it("is named with the scratch's own by a machine's first settle, as a line of its own kind, and left", async () => {
		const at = machine();
		const { temp, from } = await carriedHypha(at, A);
		const { temps, apart } = tempsWith(A);

		const lines = await shed(at, from, { temps });

		expect(lines).toEqual([
			{ kind: "scratch", path: temp, did: "listed", bytes: 5, why: FIRST },
			{ kind: "temp", path: apart, did: "listed", bytes: 4, why: FIRST },
		]);
		expect(disk.existsSync(join(apart, "lab", "core")), "it stands").toBe(true);
	});

	it("goes whole, written down as going first, and the folder of the others' stands", async () => {
		const at = await machineThatListed();
		const { from } = await carriedHypha(at, A);
		const { temps, apart } = tempsWith(A);
		disk.mkdirSync(join(temps, B));

		const lines = await shed(at, from, { temps });

		expect(lines.at(-1)).toEqual({
			kind: "temp",
			path: apart,
			did: "let go",
			bytes: 4,
		});
		expect(disk.readdirSync(temps), "only the other hypha's is left").toEqual([
			B,
		]);
		expect(recorded(at, A).slice(-2)).toEqual([
			{ path: apart, did: "going", bytes: 4 },
			{ path: apart, did: "let go", bytes: 4 },
		]);
	});

	it("goes where its scratch holds no temporary folder of its own, as on a room", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		disk.rmSync(temp, { recursive: true });
		const { temps, apart } = tempsWith(A);

		const lines = await shed(at, from, { temps });

		expect(lines).toEqual([
			{ kind: "temp", path: apart, did: "let go", bytes: 4 },
		]);
	});

	it("stays while a session of the hypha may run on the machine", async () => {
		const at = await machineThatListed();
		const { from } = await carriedHypha(at, A);
		const { temps, apart } = tempsWith(A);

		const lines = await shed(at, from, { temps, seated: () => MAY_RUN });

		expect(lines.at(-1)).toEqual({
			kind: "temp",
			path: apart,
			did: "stays",
			why: MAY_RUN,
		});
		expect(disk.existsSync(join(apart, "lab", "core")), "it stands").toBe(true);
	});

	it("is left unsaid where its name, or the folder they lie under, is a link", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		disk.rmSync(temp, { recursive: true });
		const { temps, apart } = tempsWith(B);
		disk.symlinkSync(apart, join(temps, A));
		const linked = join(folder(made, "links"), "temps");
		disk.symlinkSync(temps, linked);

		const byName = await shed(at, from, { temps });
		disk.unlinkSync(join(temps, A));
		disk.renameSync(apart, join(temps, A));
		const byRoot = await shed(at, from, { temps: linked });

		expect(byName, "a link at its name").toEqual([]);
		expect(byRoot, "a link where the folder of them should be").toEqual([]);
		expect(disk.existsSync(join(temps, A, "lab", "core")), "it stands").toBe(
			true,
		);
	});

	it("is said under the folder they lie in as the disk names the way to it", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);
		disk.rmSync(temp, { recursive: true });
		const { temps, apart } = tempsWith(A);
		const way = join(folder(made, "links"), "cache");
		disk.symlinkSync(join(temps, ".."), way);

		const lines = await shed(at, from, { temps: join(way, basename(temps)) });

		expect(lines.map((line) => [line.path, line.did])).toEqual([
			[apart, "let go"],
		]);
	});

	it("is the first a machine names where no scratch holds one of its own, and the settle after takes its own", async () => {
		const at = machine();
		const first = await carriedHypha(at, A);
		const second = await carriedHypha(at, B);
		disk.rmSync(first.temp, { recursive: true });
		disk.rmSync(second.temp, { recursive: true });
		const { temps } = tempsWith(A);
		disk.mkdirSync(join(temps, B));

		const named = await shed(at, first.from, { temps });
		const taken = await shed(at, second.from, { temps });

		expect(named.map((line) => `${line.kind} ${line.did}`)).toEqual([
			"temp listed",
		]);
		expect(taken).toEqual([
			{ kind: "temp", path: join(temps, B), did: "let go", bytes: 0 },
		]);
		expect(disk.readdirSync(temps), "the first named stands").toEqual([A]);
	});
});

describe("a session of the hypha that may run on the machine", () => {
	/** How a record says its session ended, where it does. */
	type Ended = { closedAt?: string; endReason?: string };
	const closed = (endReason: string): Ended => ({
		closedAt: "2026-11-16T01:00:00.000Z",
		endReason,
	});

	/**
	 * A registry holding the carried session s-1 of hypha A, s-2 of
	 * hypha B, and s-3 of hypha A ended as `third` says.
	 */
	function registry(third: Ended | null = closed("quit")): string {
		const dir = folder(made, "registry");
		const records = [
			{ sessionId: "s-1", quest: A },
			{ sessionId: "s-2", quest: B },
			...(third === null ? [] : [{ sessionId: "s-3", quest: A, ...third }]),
		];
		for (const record of records) {
			disk.writeFileSync(
				join(dir, `${record.sessionId}.json`),
				JSON.stringify({
					instanceId: "i-1",
					cwd: "/",
					openedAt: "2026-11-16T00:00:00.000Z",
					...record,
				}),
			);
		}
		return dir;
	}
	const gone: Seats = {
		runs: () => "gone",
		parked: () => false,
		away: () => false,
	};
	const said = "Session s-3 of its hypha runs on this machine, or may.";

	it("is named where one other than the carried session runs, can't be told of or is parked", () => {
		const dir = registry();

		for (const runs of ["runs", "unknown"] as const) {
			expect(seatedIn(dir, A, "s-1", { ...gone, runs: () => runs }), runs).toBe(
				said,
			);
		}
		expect(
			seatedIn(dir, A, "s-1", { ...gone, parked: (id) => id === "s-3" }),
			"parked",
		).toBe(said);
	});

	it("is named where one's record was never closed on purpose, as a boot leaves it, unless a carry took it from here", () => {
		const away = { ...gone, away: (id: string) => id === "s-3" };

		for (const ended of [
			{},
			closed("died"),
			closed("signalled"),
			closed("parked"),
		]) {
			const dir = registry(ended);
			const how = ended.endReason ?? "never closed";
			expect(seatedIn(dir, A, "s-1", gone), how).toBe(said);
			expect(seatedIn(dir, A, "s-1", away), `${how}, away`).toBeUndefined();
		}
	});

	it("is none where each other one was closed on purpose or is on another hypha, or there is no registry", () => {
		for (const ended of [
			closed("quit"),
			closed("swapped"),
			closed("vanished"),
			null,
		]) {
			expect(
				seatedIn(registry(ended), A, "s-1", {
					...gone,
					runs: (record) => (record.quest === A ? "gone" : "runs"),
				}),
				ended?.endReason ?? "none there",
			).toBeUndefined();
		}
		expect(seatedIn(join(registry(), "none"), A, "s-1", gone)).toBeUndefined();
	});

	it("is one that can't be told of where a record naming the hypha can't be read", () => {
		const dir = registry(null);
		disk.writeFileSync(join(dir, "s-9.json"), `{"quest": "${A}", "sessionId`);

		expect(seatedIn(dir, A, "s-1", gone)).toBe(
			"A session's record on this machine that names its hypha can't be read, so whether one runs here can't be told.",
		);
		expect(
			seatedIn(dir, "QEST-20261116-C", "s-1", gone),
			"another hypha's",
		).toBeUndefined();
	});
});

describe("a settle given a machine's way to shed", () => {
	/** What a settle of the carry in `from` says, shedding as the machine does. */
	const settledLines = async (at: Machine, from: string) => {
		const temp = { roots: [at.root], state: at.state };
		return (await settledSaid({ home: at.home, from }, { temp })).lines;
	};

	it("is given the folder temporary folders lie apart under, where the machine keeps one", () => {
		const cache = folder(made, "cache");
		const store = folder(made, "store");
		vi.stubEnv("XDG_CACHE_HOME", cache);
		vi.stubEnv("PI_QUEST_WORKSPACES", store);
		const apart = shedsHere(store).temp.temps;
		vi.stubEnv("PI_QUEST_WORKSPACES", "");
		const within = shedsHere(store).temp.temps;
		vi.unstubAllEnvs();

		expect(apart, "a room's, under its own cache").toBe(
			join(cache, "pi", "agentic-harness.pi", "quest-temp"),
		);
		expect(within, "where each is its scratch's own tmp").toBeUndefined();
	});

	it("lets its hypha's temporary folder go before it says it settled", async () => {
		const at = await machineThatListed();
		const { temp, from } = await carriedHypha(at, A);

		const lines = await settledLines(at, from);

		expect(lines.slice(-2)).toEqual([
			{ kind: "scratch", path: temp, did: "let go", bytes: 5 },
			{ kind: "settled", session: "s-1", let: 0 },
		]);
		expect(disk.existsSync(temp), "gone").toBe(false);
	});

	it("leaves the folder a checkout that stays stands in, naming the checkout", async () => {
		const at = await machineThatListed();
		const origin = await bareOrigin(made);
		const { temp, from } = await carriedHypha(at, A, async (into) => [
			await cloneAt(origin, join(into, "lab")),
		]);

		const lines = await settledLines(at, from);

		expect(lines).toContainEqual({
			kind: "scratch",
			path: temp,
			did: "stays",
			why: `${join(temp, "lab")}, which stays, stands in it.`,
		});
		expect(disk.existsSync(join(temp, "lab", ".git")), "it stands").toBe(true);
	});

	it("leaves the folder with a tree the settle kept, naming the tree", async () => {
		const at = await machineThatListed();
		const tree = await worktreeIn(made, at.home);
		const { temp, from } = await carriedHypha(at, A, async () => [tree]);
		await commit(tree, "later.txt", "after the carry\n");

		const lines = await settledLines(at, from);

		expect(lines.slice(-2)).toEqual([
			{
				kind: "scratch",
				path: temp,
				did: "stays",
				why: "~/trees/app-topic stays on this machine, so its hypha's temporary folder stays with it.",
			},
			expect.objectContaining({ kind: "failed" }),
		]);
		expect(disk.existsSync(temp), "it stands").toBe(true);
	});
});
