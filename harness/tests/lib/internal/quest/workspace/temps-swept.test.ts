/**
 * What the machine's sweep takes of hyphae's temporary folders where
 * those lie apart from the scratches: a sealed hypha's, a day after
 * its last write, where nothing of the hypha is seated, stood in or
 * owed here; and each way it takes nothing, said with why.
 */

import * as disk from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Standing } from "../../../../../lib/core/work/node-stands.ts";
import {
	type HyphaRead,
	TEMP_QUIET_MS,
	type TempsSight,
	type TempsSweptAsking,
	tempsSweptPass,
} from "../../../../../lib/internal/quest/workspace/temps-swept.ts";

const SEALED = "QEST-20261203-AAAAAA";
const OTHER = "QEST-20261203-BBBBBB";
const SESSION = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";

/** A time well past the day a folder must lie quiet. */
const LONG_AGO = new Date(Date.now() - 3 * TEMP_QUIET_MS);

const made: string[] = [];

afterEach(() => {
	for (const dir of made.splice(0)) {
		disk.rmSync(dir, { recursive: true, force: true });
	}
});

/** A machine: its temporary folders apart, its hyphae's records and what it keeps. */
function machine() {
	const home = disk.realpathSync(
		disk.mkdtempSync(join(tmpdir(), "temps-swept-")),
	);
	made.push(home);
	const at = {
		home,
		temps: join(home, "temps"),
		records: join(home, "hyphae"),
		registry: join(home, "sessions"),
		root: join(home, "scratch"),
		state: join(home, "state"),
		hyphae: new Map<string, HyphaRead>(),
	};
	for (const dir of [at.temps, at.registry, at.root, at.state]) {
		disk.mkdirSync(dir);
	}
	// A pass of the sweep before these listed one that would go.
	disk.writeFileSync(join(at.state, ".listed-by-sweep"), "");
	return at;
}

type Machine = ReturnType<typeof machine>;

/** Writes a hypha's record on the machine, saying `status`, and has the pass read it. */
function hypha(
	at: Machine,
	id: string,
	status: string,
	trees: readonly string[] = [],
): void {
	disk.mkdirSync(join(at.records, id), { recursive: true });
	disk.writeFileSync(
		join(at.records, id, "README.md"),
		`---\nid: ${id}\nstatus: ${status}\n---\n\n# A Hypha\n`,
	);
	at.hyphae.set(id, { status, records: at.records, trees });
}

/** A hypha's temporary folder holding 4 bytes, nothing of it written since long ago. */
function temp(at: Machine, id: string): string {
	const folder = join(at.temps, id);
	disk.mkdirSync(join(folder, "lab"), { recursive: true });
	disk.writeFileSync(join(folder, "lab", "core"), "dump");
	for (const one of [
		join(folder, "lab", "core"),
		join(folder, "lab"),
		folder,
	]) {
		disk.utimesSync(one, LONG_AGO, LONG_AGO);
	}
	return folder;
}

/** Writes a session's record naming `quest`, closed on purpose unless `open`. */
function session(at: Machine, quest: string, open = false, id = SESSION): void {
	disk.writeFileSync(
		join(at.registry, `${id}.json`),
		JSON.stringify({
			sessionId: id,
			instanceId: "i-1",
			cwd: at.home,
			openedAt: "2026-12-03T10:00:00.000Z",
			quest,
			...(open ? {} : { closedAt: "2026-12-03T11:00:00.000Z" }),
		}),
	);
}

/** One pass over the machine; answers what it said and what it logged. */
async function pass(
	at: Machine,
	over: Partial<TempsSweptAsking> = {},
	sight: TempsSight = {},
): Promise<{ lines: string[]; logged: Record<string, unknown>[] }> {
	const lines: string[] = [];
	const logged: Record<string, unknown>[] = [];
	await tempsSweptPass({
		temps: at.temps,
		listOnly: false,
		tell: (line) => lines.push(line),
		log: (line) => logged.push(line),
		hyphae: async () => at.hyphae,
		nodeSays: async (ids) =>
			new Map(ids.map((id): [string, Standing] => [id, "ended"])),
		stoodIn: async () => undefined,
		...over,
		sight: {
			registries: [at.registry],
			runs: () => "gone",
			parked: () => [],
			roots: [at.root],
			owed: () => ({ owed: [], unread: 0 }),
			state: at.state,
			working: () => [],
			...sight,
		},
	});
	return { lines, logged };
}

/** Whether anything lies at `path`, said so a failed expect names which. */
const lies = (path: string): string =>
	disk.existsSync(path) ? "there" : "gone";

/** How a line names the sealed hypha's folder. */
const named = (folder: string, id = SEALED): string =>
	`temporary folders: ${folder}, of hypha ${id}, autolysed`;

/** The line of counts a pass over `at` ends on. */
const counts = (at: Machine, took: string, rest: string): string =>
	`temporary folders: under ${at.temps} this machine ${took}; ${rest}`;

const NONE_ELSE =
	"of a hypha under way, never taken, 0; of a hypha no record here names 0; not a hypha's folder 0";

describe("the sweep's pass over hyphae's temporary folders", () => {
	it("takes a sealed hypha's a day after its last write, said with its bytes", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);

		const { lines, logged } = await pass(at);

		expect(lines).toEqual([
			`${named(folder)}: taken, 4 bytes.`,
			counts(
				at,
				"took 1, 4 bytes",
				`left of a hypha autolysed or regressed 0; ${NONE_ELSE}`,
			),
		]);
		expect(disk.existsSync(folder), "it is gone").toBe(false);
		expect(logged).toEqual([
			{ tempFolder: folder, hypha: SEALED, did: "taken", bytes: 4 },
		]);
		const record = disk.readFileSync(join(at.state, "shed.jsonl"), "utf8");
		expect(
			record
				.trim()
				.split("\n")
				.map((line) => JSON.parse(line).did),
			"its going is written in the machine's record first",
		).toEqual(["going", "let go"]);
	});

	it("takes a regressed hypha's as it takes an autolysed one's", async () => {
		const at = machine();
		hypha(at, SEALED, "retired");
		const folder = temp(at, SEALED);

		const { lines } = await pass(at);

		expect(lines[0]).toBe(
			`temporary folders: ${folder}, of hypha ${SEALED}, regressed: taken, 4 bytes.`,
		);
		expect(lies(folder)).toBe("gone");
	});

	it("never takes the folder of a hypha that is not sealed, however old", async () => {
		const at = machine();
		hypha(at, SEALED, "active");
		const folder = temp(at, SEALED);

		const { lines } = await pass(at);

		expect(lines).toEqual([
			counts(
				at,
				"took 0, 0 bytes",
				"left of a hypha autolysed or regressed 0; of a hypha under way, never taken, 1; of a hypha no record here names 0; not a hypha's folder 0",
			),
		]);
		expect(lies(join(folder, "lab", "core"))).toBe("there");
	});

	it("never takes the folder of a hypha no record on this machine names", async () => {
		const at = machine();
		const folder = temp(at, SEALED);

		const { lines } = await pass(at);

		expect(lines).toEqual([
			counts(
				at,
				"took 0, 0 bytes",
				"left of a hypha autolysed or regressed 0; of a hypha under way, never taken, 0; of a hypha no record here names 1; not a hypha's folder 0",
			),
		]);
		expect(lies(folder)).toBe("there");
	});

	it("takes nothing where the hyphae's records can't all be read, and says so", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);

		const { lines } = await pass(at, {
			hyphae: async () => ({ unread: "the hyphae at /kept can't be listed" }),
		});

		expect(lines).toEqual([
			"temporary folders: this machine took none, since the hyphae at /kept can't be listed; a pass once that is mended judges them.",
		]);
		expect(lies(folder)).toBe("there");
	});

	it("takes nothing where its node gives no word of how sessions stand, and says so", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const asked: string[][] = [];

		const { lines } = await pass(at, {
			nodeSays: async (ids) => {
				asked.push([...ids]);
				return "no node's socket stands on this machine";
			},
		});

		expect(lines).toEqual([
			"temporary folders: this machine took none, since its node gave no word of how sessions stand: no node's socket stands on this machine; a pass once its node gives that word judges them.",
		]);
		expect(lies(folder)).toBe("there");
		expect(
			asked,
			"asked of an id no session bears, so a node with nothing to say still answers",
		).toEqual([["00000000-0000-0000-0000-000000000000"]]);
	});

	it("takes nothing where this run is told no store the scratches lie in, and says so", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);

		const { lines } = await pass(at, {}, { roots: [] });

		expect(lines).toEqual([
			"temporary folders: this machine took none, since this run is told no store its hyphae's scratch folders lie in, so no record of a carry from this machine can be read; a pass once its run is told that store judges them.",
		]);
		expect(lies(folder)).toBe("there");
	});

	it("takes nothing where a realm of this machine may go unnamed, and says so", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);

		const { lines } = await pass(
			at,
			{},
			{ realms: () => "the realms' folder can't be listed" },
		);

		expect(lines).toEqual([
			"temporary folders: this machine took none, since the realms' folder can't be listed; a pass once that is mended judges them.",
		]);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a record names a session of its hypha by what its node can't be asked of", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED, false, "not-an-id");

		const { lines } = await pass(at);

		expect(lines[0]).toBe(
			`${named(folder)}: stays. A record on this machine names a session of its hypha by what is no session's id, so its node can't be asked how that session stands. A pass once no session of its hypha runs or is parked here judges it afresh.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a session's record that names its hypha can't be read", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		disk.writeFileSync(
			join(at.registry, "half.json"),
			`{"sessionId": "x", "quest": "${SEALED}", `,
		);

		const { lines } = await pass(at);

		expect(lines[0]).toBe(
			`${named(folder)}: stays. A session's record on this machine that names its hypha can't be read, so whether one runs here can't be told. A pass once no session of its hypha runs or is parked here judges it afresh.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a session of its hypha may run on this machine", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED, true);

		const { lines } = await pass(at, {}, { runs: () => "unknown" });

		expect(lines[0]).toBe(
			`${named(folder)}: stays. Session ${SESSION} of its hypha runs on this machine, or may. A pass once no session of its hypha runs or is parked here judges it afresh.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a session of its hypha is parked after it was judged, as it goes", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED);
		let listings = 0;

		const { lines } = await pass(
			at,
			{},
			{
				// No marker as it is judged; one as its taking asks.
				parked: () => {
					listings += 1;
					return listings === 1 ? [] : [SESSION];
				},
			},
		);

		expect(lines[0]).toBe(
			`${named(folder)}: stays. Session ${SESSION} of its hypha runs on this machine, or may.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a park's marker names a session of its hypha", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED);

		const { lines } = await pass(at, {}, { parked: () => [SESSION] });

		expect(lines[0]).toMatch(
			/: stays\. Session .* runs on this machine, or may\./,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where the parks' markers can't be listed, since any session may be parked", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED);

		const { lines } = await pass(at, {}, { parked: () => undefined });

		expect(lines[0]).toMatch(
			/: stays\. Session .* runs on this machine, or may\./,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where its node says a session of its hypha is parked, whatever the records here say", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED);
		const asked: string[][] = [];

		const { lines } = await pass(at, {
			nodeSays: async (ids) => {
				asked.push([...ids]);
				return new Map<string, Standing>([[SESSION, "parked"]]);
			},
		});

		expect(asked[0]).toContain(SESSION);
		expect(lines[0]).toBe(
			`${named(folder)}: stays. This machine's node says session ${SESSION} of its hypha is parked. A pass once no session of its hypha runs or is parked here judges it afresh.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("takes it where its sessions' records are closed and its node says they ended", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED);

		const { lines } = await pass(at);

		expect(lines[0]).toBe(`${named(folder)}: taken, 4 bytes.`);
	});

	it("leaves it where something stands in a tree of its hypha on this machine", async () => {
		const at = machine();
		const tree = join(at.home, "tree");
		disk.mkdirSync(tree);
		hypha(at, SEALED, "concluded", [tree, join(at.home, "tree-gone")]);
		const folder = temp(at, SEALED);
		const asked: string[] = [];

		const { lines } = await pass(at, {
			stoodIn: async (path) => {
				asked.push(path);
				return "a parked session holds it.";
			},
		});

		expect(asked, "a tree that no longer stands is asked of nobody").toEqual([
			tree,
		]);
		expect(lines[0]).toBe(
			`${named(folder)}: stays. Its hypha's tree at ${tree} is stood in: a parked session holds it. A pass once nothing stands in that tree judges it afresh.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a carry from this machine is owed a settle", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const asked: string[] = [];

		const { lines } = await pass(
			at,
			{},
			{
				owed: (workspaces, id) => {
					asked.push(`${workspaces} ${id}`);
					return { owed: [{ session: SESSION, trees: 1 }], unread: 0 };
				},
			},
		);

		expect(asked).toEqual([`${at.root} ${SEALED}`]);
		expect(lines[0]).toBe(
			`${named(folder)}: stays. A carry of session ${SESSION} from this machine is owed a settle, which reads what that carry left here. A pass once that carry is settled judges it afresh.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a carry's done file can't be read, or can't be asked after", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const unread =
			/: stays\. A record of a carry from this machine in its hypha's scratch can't be read/;

		const torn = await pass(at, {}, { owed: () => ({ owed: [], unread: 1 }) });
		const thrown = await pass(
			at,
			{},
			{
				owed: () => {
					throw new Error("EIO");
				},
			},
		);

		expect(torn.lines[0]).toMatch(unread);
		expect(thrown.lines[0]).toMatch(unread);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where anything in it was written within a day, naming what", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const hourAgo = new Date(Date.now() - 60 * 60 * 1000);
		disk.utimesSync(join(folder, "lab", "core"), hourAgo, hourAgo);

		const { lines } = await pass(at);

		expect(lines[0]).toBe(
			`${named(folder)}: stays. lab/core in it was written within a day; a pass a day after the last write in it takes it.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where the folder itself was written within a day", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		disk.utimesSync(folder, new Date(), new Date());

		const { lines } = await pass(at);

		expect(lines[0]).toMatch(/: stays\. It was written within a day;/);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where it can't be read through in its time", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		let clock = Date.now();

		const { lines } = await pass(
			at,
			{},
			{
				// An hour passes at each look at the time.
				now: () => {
					clock += 60 * 60 * 1000;
					return clock;
				},
			},
		);

		expect(lines[0]).toMatch(
			/: stays\. It couldn't be read through in 5 minutes, so whether it was written within a day can't be told;/,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a process works in it", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);

		const { lines, logged } = await pass(at, {}, { working: () => [4242] });

		expect(lines[0]).toBe(
			`${named(folder)}: stays. Process 4242 works in it or has a file open in it.`,
		);
		expect(logged[0]).toMatchObject({ tempFolder: folder, did: "stays" });
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where the record read again as it goes doesn't say its hypha ended", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		// Undone since the hyphae were read.
		disk.writeFileSync(
			join(at.records, SEALED, "README.md"),
			`---\nid: ${SEALED}\nstatus: active\n---\n`,
		);

		const { lines } = await pass(at);

		expect(lines[0]).toBe(
			`${named(folder)}: stays. Its hypha's record here doesn't say it has ended.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("lists a machine's first and takes none, and the pass after takes it", async () => {
		const at = machine();
		disk.rmSync(join(at.state, ".listed-by-sweep"));
		// An ask of the node's listed one here, which spends none of the sweep's own.
		disk.writeFileSync(join(at.state, ".listed"), "");
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);

		const first = await pass(at);

		expect(first.lines[0]).toBe(
			`${named(folder)}: listed with 4 bytes and left standing, since no pass of this machine's sweep had listed a temporary folder that would go; the pass after this one takes it where it reads the same then.`,
		);
		expect(disk.existsSync(folder), "it stands").toBe(true);

		const second = await pass(at);

		expect(second.lines[0]).toBe(`${named(folder)}: taken, 4 bytes.`);
		expect(disk.existsSync(folder), "it is gone").toBe(false);
	});

	it("asked only to list, says what a pass would take and changes nothing", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);

		const { lines, logged } = await pass(at, { listOnly: true });

		expect(lines).toEqual([
			`${named(folder)}: would be taken, 4 bytes.`,
			counts(
				at,
				"would take 1, 4 bytes",
				`left of a hypha autolysed or regressed 0; ${NONE_ELSE}`,
			),
		]);
		expect(lies(join(folder, "lab", "core"))).toBe("there");
		expect(logged).toEqual([]);
		expect(lies(join(at.state, "shed.jsonl"))).toBe("gone");
	});

	it("stops taking at what stands the sweep down, and says how many are left", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		hypha(at, OTHER, "concluded");
		const first = temp(at, SEALED);
		const second = temp(at, OTHER);
		const downs: (string | undefined)[] = [
			undefined,
			"a call the person is on",
		];
		let waited = 0;

		const { lines } = await pass(at, {
			standsDownFor: async () => downs.shift(),
			between: async () => {
				waited += 1;
			},
		});

		expect(lines).toEqual([
			`${named(first)}: taken, 4 bytes.`,
			"temporary folders: this machine stood down for a call the person is on with 1 folder still to judge; a pass after it judges the rest.",
			counts(
				at,
				"took 1, 4 bytes",
				`left of a hypha autolysed or regressed 1; ${NONE_ELSE}`,
			),
		]);
		expect(lies(second)).toBe("there");
		expect(waited, "no wait before the first take").toBe(0);
	});

	it("lists again where a machine's first pass stood down before it judged every folder", async () => {
		const at = machine();
		const mark = join(at.state, ".listed-by-sweep");
		disk.rmSync(mark);
		hypha(at, SEALED, "concluded");
		hypha(at, OTHER, "concluded");
		const first = temp(at, SEALED);
		const second = temp(at, OTHER);
		const downs: (string | undefined)[] = [undefined, "a switch armed"];

		await pass(at, { standsDownFor: async () => downs.shift() });

		expect(lies(mark), "a pass cut short leaves no mark").toBe("gone");

		const { lines } = await pass(at);

		expect(lines.slice(0, 2).map((line) => line.split(":")[2])).toEqual([
			" listed with 4 bytes and left standing, since no pass of this machine's sweep had listed a temporary folder that would go; the pass after this one takes it where it reads the same then.",
			" listed with 4 bytes and left standing, since no pass of this machine's sweep had listed a temporary folder that would go; the pass after this one takes it where it reads the same then.",
		]);
		expect(lies(first)).toBe("there");
		expect(lies(second)).toBe("there");
		expect(lies(mark), "a whole pass leaves its mark").toBe("there");
	});

	it("waits between two takes as it is handed", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		hypha(at, OTHER, "concluded");
		temp(at, SEALED);
		temp(at, OTHER);
		let waited = 0;

		const { lines } = await pass(at, {
			between: async () => {
				waited += 1;
			},
		});

		expect(waited).toBe(1);
		expect(lines.at(-1)).toMatch(/this machine took 2, 8 bytes;/);
	});
});

describe("the pass over temporary folders follows no link", () => {
	it("reads nothing where the folder of them is a link", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const linked = join(at.home, "linked");
		disk.symlinkSync(at.temps, linked);

		const { lines } = await pass(at, { temps: linked });

		expect(lines).toEqual([
			`temporary folders: this machine took none, since ${linked} is no folder itself and nothing a link leads to is read; a pass once a folder stands there judges what it holds.`,
		]);
		expect(lies(join(folder, "lab", "core"))).toBe("there");
	});

	it("says a machine that keeps none apart holds none to take", async () => {
		const at = machine();
		const absent = join(at.home, "never-made");

		const { lines } = await pass(at, { temps: absent });

		expect(lines).toEqual([
			`temporary folders: this machine keeps none apart from its hyphae's scratch folders, as ${absent} isn't there, so none stands to take.`,
		]);
	});

	it("passes over a link named for a sealed hypha, and what it leads to stands", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const elsewhere = join(at.home, "elsewhere");
		disk.mkdirSync(elsewhere);
		disk.writeFileSync(join(elsewhere, "kept"), "work");
		disk.symlinkSync(elsewhere, join(at.temps, SEALED));

		const { lines } = await pass(at);

		expect(lines).toEqual([
			counts(
				at,
				"took 0, 0 bytes",
				"left of a hypha autolysed or regressed 0; of a hypha under way, never taken, 0; of a hypha no record here names 0; not a hypha's folder 1",
			),
		]);
		expect(disk.readFileSync(join(elsewhere, "kept"), "utf8")).toBe("work");
		expect(
			disk.lstatSync(join(at.temps, SEALED)).isSymbolicLink(),
			"the link itself stands",
		).toBe(true);
	});

	it("takes a link lying in a folder as a link, and what it leads to stands", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const elsewhere = join(at.home, "elsewhere");
		disk.mkdirSync(elsewhere);
		disk.writeFileSync(join(elsewhere, "kept"), "work");
		disk.symlinkSync(elsewhere, join(folder, "lab", "out"));
		disk.lutimesSync(join(folder, "lab", "out"), LONG_AGO, LONG_AGO);
		disk.utimesSync(join(folder, "lab"), LONG_AGO, LONG_AGO);

		const { lines } = await pass(at);

		expect(lines[0], "the link's own bytes aren't a file's").toBe(
			`${named(folder)}: taken, 4 bytes.`,
		);
		expect(lies(folder)).toBe("gone");
		expect(disk.readFileSync(join(elsewhere, "kept"), "utf8")).toBe("work");
	});

	it("counts what is named by no hypha's id and leaves it", async () => {
		const at = machine();
		disk.mkdirSync(join(at.temps, "not-a-hypha"));
		disk.writeFileSync(join(at.temps, "a-file"), "x");

		const { lines } = await pass(at);

		expect(lines[0]).toMatch(/not a hypha's folder 2$/);
		expect(disk.readdirSync(at.temps).sort()).toEqual([
			"a-file",
			"not-a-hypha",
		]);
	});
});
