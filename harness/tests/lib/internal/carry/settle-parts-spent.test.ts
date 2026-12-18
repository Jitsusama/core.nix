/**
 * Letting go of this machine's own parts of a scratch that left in
 * parts: they are its last copy once the files went, so they go
 * only on a count of what stands where the session landed that the
 * landing's node made outside the fence and handed beside the
 * arrival, held against the count each part's own headers come to.
 */

import { createHash } from "node:crypto";
import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { shedSpent } from "../../../../lib/internal/carry/settle-parts-spent.ts";
import {
	type LeftAsked,
	type LeftSaid,
	shedLeft,
} from "../../../../lib/internal/carry/settle-scratch.ts";
import {
	A,
	doneIn,
	landedInParts,
	leftInParts,
	type Machine,
	machine as machineIn,
	partOf,
} from "./support/left-scratch.ts";
import { removeAll } from "./support/machines.ts";
import { SESSION } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));
const machine = () => machineIn(made);

const FIRST =
	"No settle on this machine had named a part that would go, so this one names it and takes none. The same asking made again takes it.";

/**
 * What a node counts of a part that holds the one file `path` of
 * `size` bytes, where it stands as it went: counted here by hand.
 */
function countOf(n: number, path: string, size: number) {
	const line = `${path}\u0000file\u0000${size}\n`;
	return {
		file: partOf(n),
		entries: 1,
		bytes: size,
		sha256: createHash("sha256").update(line).digest("hex"),
	};
}

/** Each part of {@link leftInParts}, counted as standing where it landed. */
const ONE = countOf(1, "notes.md", 5);
const TWO = countOf(2, "runs/one/log.txt", 4);
const BOTH = [ONE, TWO];

/** What osprey's node hands of the carry in `from`: its arrival, and `parts` counted. */
function handedCounted(from: string, parts: readonly object[] = BOTH) {
	return {
		...landedInParts(from),
		counted: { carry: String(doneIn(from).at), parts },
	};
}

/** An asking of the carry in `from`, and what it said. */
async function asked(at: Machine, from: string, handed: unknown) {
	const lines: LeftSaid[] = [];
	const asking: LeftAsked = {
		from,
		here: "kestrel",
		session: SESSION,
		handed,
		apart: false,
		seated: () => undefined,
		away: () => true,
		shared: () => [],
		holderOf: async () => undefined,
		openIn: async () => undefined,
		state: at.state,
		say: (line) => lines.push(line),
	};
	const ran = await shedLeft(asking);
	return { ran, lines, parts: lines.filter(({ kind }) => kind === "part") };
}

/** What the machine's record holds of the parts of hypha {@link A}, each line without its time. */
function recorded(at: Machine) {
	return disk
		.readFileSync(join(at.state, "shed.jsonl"), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line))
		.filter((line) => line.hypha === A && String(line.path).includes("/bulk/"))
		.map(({ at: _at, hypha: _hypha, session: _session, ...line }) => line);
}

/** A carry in parts on a machine whose askings have named entries and parts, and taken the entries. */
async function filesGone() {
	const at = machine();
	const first = await leftInParts(at, "QEST-20261116-FIRST");
	await asked(at, first.from, handedCounted(first.from));
	const one = await leftInParts(at);
	return { at, ...one };
}

describe("this machine's own parts of a scratch that left in parts", () => {
	it("are named at the first asking on a machine that could take one, after the entries, and none is taken", async () => {
		const at = machine();
		const { scratch, from, into } = await leftInParts(at);

		const { lines, parts } = await asked(at, from, handedCounted(from));

		const line = { kind: "part", did: "listed", bytes: 2048, why: FIRST };
		expect(parts).toEqual([
			{ ...line, path: join(scratch, "bulk", "kestrel", partOf(1)) },
			{ ...line, path: join(scratch, "bulk", "kestrel", partOf(2)) },
		]);
		expect(lines.slice(-2), "said after every entry").toEqual(parts);
		expect(disk.readdirSync(into).sort()).toEqual([partOf(1), partOf(2)]);
	});

	it("go at the asking after, each written down first with the count it rests on", async () => {
		const { at, scratch, from, into } = await filesGone();

		const { lines } = await asked(at, from, handedCounted(from));

		const path = (n: number) => join(scratch, "bulk", "kestrel", partOf(n));
		const went = (n: number) => ({
			kind: "part",
			path: path(n),
			did: "let go",
			bytes: 2048,
		});
		expect(lines.slice(-2)).toEqual([went(1), went(2)]);
		expect(disk.readdirSync(into), "its parts are gone").toEqual([]);
		const going = (n: number) => ({
			path: path(n),
			did: "going",
			bytes: 2048,
			rests: { on: "osprey", counted: BOTH[n - 1] },
		});
		expect(recorded(at)).toEqual([going(1), went(1), going(2), went(2)]);
	});

	it("go at a later asking where the files went before any count was handed", async () => {
		const { at, from, into } = await filesGone();
		await asked(at, from, landedInParts(from));
		expect(disk.readdirSync(into)).toHaveLength(2);

		const { lines } = await asked(at, from, handedCounted(from));

		expect(lines.map(({ kind, did }) => [kind, did])).toEqual([
			["part", "let go"],
			["part", "let go"],
		]);
		expect(disk.readdirSync(into)).toEqual([]);
	});

	it.each([
		[
			"nothing was handed counted",
			(h: object) => ({ ...h, counted: undefined }),
		],
		[
			"what was counted is said by the arrival, which is the session's word",
			({ counted, ...h }: ReturnType<typeof handedCounted>) => ({
				on: h.on,
				arrival: { ...h.arrival, counted },
			}),
		],
		[
			"what was counted is of another carry",
			(h: ReturnType<typeof handedCounted>) => ({
				...h,
				counted: { ...h.counted, carry: "2026-11-16T00:00:00.000Z" },
			}),
		],
		[
			"what was counted reads as no count",
			(h: ReturnType<typeof handedCounted>) => ({
				...h,
				counted: { ...h.counted, parts: [{ file: "../x.scratch.1.tar" }] },
			}),
		],
	])("stay, and no line is said of them, where %s", async (_where, change) => {
		const { at, from, into } = await filesGone();

		const { parts } = await asked(at, from, change(handedCounted(from)));

		expect(parts).toEqual([]);
		expect(disk.readdirSync(into).sort()).toEqual([partOf(1), partOf(2)]);
	});

	it("are judged one by one: a part whose file doesn't stand where the session landed stays, and the other goes", async () => {
		const { at, scratch, from, into } = await filesGone();
		const gone = { ...countOf(2, "runs/one/log.txt", 4), entries: 0, bytes: 0 };

		const { parts } = await asked(at, from, handedCounted(from, [ONE, gone]));

		expect(parts).toEqual([
			{
				kind: "part",
				path: join(scratch, "bulk", "kestrel", partOf(1)),
				did: "let go",
				bytes: 2048,
			},
			{
				kind: "part",
				path: join(scratch, "bulk", "kestrel", partOf(2)),
				did: "stays",
				why: "osprey's node counted 0 of the 1 entries this part holds standing where the session landed, or another size or kind of one, so this machine may hold the only copy of what differs.",
			},
		]);
		expect(disk.readdirSync(into)).toEqual([partOf(2)]);
	});

	it("stay where the count is of a file of another size there", async () => {
		const { at, from, into } = await filesGone();
		const other = countOf(1, "notes.md", 6);

		const { parts } = await asked(at, from, handedCounted(from, [other, TWO]));

		expect(parts.map(({ did }) => did)).toEqual(["stays", "let go"]);
		expect(disk.readdirSync(into)).toEqual([partOf(1)]);
	});

	it("stay where the node counted nothing of them", async () => {
		const { at, from, into } = await filesGone();

		const { parts } = await asked(at, from, handedCounted(from, [ONE]));

		expect(parts[1]).toMatchObject({
			did: "stays",
			why: "osprey's node counted nothing of this part where the session landed, so nothing made outside the fence says what it holds stands there.",
		});
		expect(disk.readdirSync(into)).toEqual([partOf(2)]);
	});
});

describe("one part, at the moment it would go", () => {
	/** The first part of a carry in parts, with what lets it go but for `over`. */
	async function spent(over: object = {}) {
		const at = machine();
		const { scratch, into, parts } = await leftInParts(at);
		const [part] = parts;
		if (part === undefined) throw new Error("no part");
		const said: object[] = [];
		const counted = ONE;
		return {
			into,
			said,
			asking: {
				top: disk.realpathSync(scratch),
				here: "kestrel",
				on: "osprey",
				own: [{ part, counted, stood: disk.lstatSync(join(into, part.file)) }],
				counted: { carry: "c", parts: [counted] },
				listed: true,
				kept: false,
				said: (line: object) => {
					said.push(line);
					return true;
				},
				...over,
			},
		};
	}

	it("goes where it is still the file that was summed", async () => {
		const { asking, into } = await spent();

		expect(shedSpent(asking)).toEqual(["let go"]);
		expect(disk.readdirSync(into)).toEqual([partOf(2)]);
	});

	it("stays where another file stands at its name since it was summed", async () => {
		const { asking, into, said } = await spent();
		const held = disk.readFileSync(join(into, partOf(1)));
		disk.rmSync(join(into, partOf(1)));
		disk.writeFileSync(join(into, partOf(1)), held);

		expect(shedSpent(asking)).toEqual(["stays"]);
		expect(said).toEqual([
			expect.objectContaining({
				did: "stays",
				why: "It is no longer the file that was summed, so what it holds now isn't known.",
			}),
		]);
		expect(disk.readdirSync(into)).toHaveLength(2);
	});

	it("stays where something of it changed since it was summed, though its bytes and their time are as they were", async () => {
		const { asking, into } = await spent();
		const [own] = asking.own;
		if (own === undefined) throw new Error("no part");
		// As a writing in place that set its time back leaves it.
		const stood = Object.assign(Object.create(own.stood), {
			ctimeMs: own.stood.ctimeMs - 1,
		});

		expect(shedSpent({ ...asking, own: [{ ...own, stood }] })).toEqual([
			"stays",
		]);
		expect(disk.readdirSync(into), "both parts still").toHaveLength(2);
	});

	it("stays where a link stands at its name", async () => {
		const { asking, into } = await spent();
		disk.renameSync(join(into, partOf(1)), join(into, "aside"));
		disk.symlinkSync(join(into, "aside"), join(into, partOf(1)));

		expect(shedSpent(asking)).toEqual(["stays"]);
		expect(disk.readdirSync(into)).toHaveLength(3);
	});

	it("stays where it can't be written down first", async () => {
		const { asking, into, said } = await spent();

		const became = shedSpent({
			...asking,
			said: (line) => {
				said.push(line);
				return !("did" in line && String(line.did) === "going");
			},
		});

		expect(became).toEqual(["stays"]);
		expect(disk.readdirSync(into)).toHaveLength(2);
	});

	it("stays while an entry of the scratch began to go and didn't finish", async () => {
		const { asking, into, said } = await spent({ kept: true });

		expect(shedSpent(asking)).toEqual(["stays"]);
		expect(said).toEqual([
			expect.objectContaining({
				why: "An entry of the scratch began to go in this asking and didn't finish, and what is left of it goes on this part, so the part stays until it has.",
			}),
		]);
		expect(disk.readdirSync(into)).toHaveLength(2);
	});
});
