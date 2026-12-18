/**
 * A letting-go of the scratch a carry left writes this machine's
 * record of the session and says one line of it last
 * (lib/internal/carry/settle-landed-recorded.ts): when it does and
 * doesn't, what the record says by the landing's word and the
 * archive it took, and how it and a settle of the whole carry make
 * one record in either order.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ASKED_WRONGLY } from "../../../../lib/internal/carry/help.ts";
import { keepLeft } from "../../../../lib/internal/carry/left-kept.ts";
import {
	leftRecordAt,
	type RecordLine,
} from "../../../../lib/internal/carry/left-record.ts";
import {
	landedRecord,
	landedRecorded,
} from "../../../../lib/internal/carry/settle-landed-recorded.ts";
import { settledRecorded } from "../../../../lib/internal/carry/settle-recorded.ts";
import { shedLeft } from "../../../../lib/internal/carry/settle-scratch.ts";
import type { LandedWays } from "../../../../lib/internal/carry/settle-scratch-here.ts";
import {
	doneIn,
	landed,
	landedInParts,
	left,
	leftInParts,
	type Machine,
	machine,
	partsSaid,
	saidOver,
} from "./support/left-scratch.ts";
import { exec, lies, removeAll } from "./support/machines.ts";
import { SESSION } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The hypha whose scratch is left, by an id the program takes. */
const A = "QEST-20261218-LANDED";
const HANDED = { on: "osprey", arrival: { session: SESSION, whole: true } };
const ROW = { kind: "scratch", path: "/scratch/notes.md", did: "let go" };
const LINE: RecordLine = {
	kind: "record",
	session: SESSION,
	to: "osprey",
	whole: true,
};

/** The names a machine of these tests reads for itself: its node goes by kestrel. */
const NAMES = {
	hostname: "kestrel",
	recordAt: "/state/mycelium/machine",
	keptAt: "/kept/name",
	kept: "kestrel",
};

const NO_SETTLE =
	"No settle of its whole carry is known of on this machine, so its trees aren't known let go.";

/** One asking by `ways`: its lines, its code and what its record was asked with. */
async function answered(
	ways: Partial<LandedWays> = {},
	values: Record<string, string | undefined> = { session: SESSION },
	written: () => RecordLine | undefined = () => LINE,
) {
	const lines: object[] = [];
	const recorded: object[] = [];
	const code = await landedRecorded(
		["settle", A],
		values,
		(said) => lines.push(said),
		{
			read: async () => JSON.stringify(HANDED),
			shed: async ({ say }) => {
				say({ kind: "scratch", path: "/scratch/notes.md", did: "let go" });
				return true;
			},
			...ways,
		},
		(ran) => {
			recorded.push(ran);
			return written();
		},
	);
	return { code, lines, recorded };
}

describe("a letting-go of a scratch, asked with its record", () => {
	it("says each line of the letting-go, then the record's, and ends with the letting-go's code", async () => {
		const { code, lines, recorded } = await answered();

		expect(code).toBe(0);
		expect(lines).toEqual([ROW, LINE]);
		expect(recorded).toEqual([
			{ hypha: A, session: SESSION, handed: HANDED, rows: [ROW] },
		]);
	});

	it("records one whose removal didn't finish, and still ends 1", async () => {
		const { code, lines } = await answered({ shed: async () => "kept" });

		expect(code).toBe(1);
		expect(lines).toEqual([LINE]);
	});

	it("says no line of a record where none was written", async () => {
		const { code, lines } = await answered(
			{},
			{ session: SESSION },
			() => undefined,
		);

		expect(code).toBe(0);
		expect(lines).toEqual([ROW]);
	});

	it.each([
		["it was asked wrongly", {}, { session: undefined }, ASKED_WRONGLY],
		[
			"nothing was handed",
			{ read: async () => undefined },
			{ session: SESSION },
			ASKED_WRONGLY,
		],
		[
			"no carry of the session lies here",
			{ shed: async () => false as const },
			{ session: SESSION },
			1,
		],
		[
			"which handover is this machine's can't be told",
			{ shed: async () => ({ untold: "no name is recorded" }) },
			{ session: SESSION },
			1,
		],
		[
			"the letting-go stopped",
			{
				shed: async () => {
					throw new Error("the disk went away");
				},
			},
			{ session: SESSION },
			1,
		],
	])("writes no record where %s", async (_what, ways, values, ends) => {
		const { code, lines, recorded } = await answered(ways, values);

		expect(code).toBe(ends);
		expect(recorded, "no record was asked for").toEqual([]);
		expect(lines.map((line) => (line as { kind?: string }).kind)).toEqual([
			"failed",
		]);
	});
});

/** What a landing's node hands: the machine, and its arrival's word. */
interface Handed {
	readonly on: string;
	readonly arrival: Record<string, unknown>;
}

/**
 * A scratch kestrel's one session left, in one archive or `inParts`,
 * and the asks of its carry there.
 */
async function carried(inParts = false) {
	const at = machine(made);
	const { scratch, from } = await (inParts ? leftInParts(at, A) : left(at, A));
	const said: object[] = [];
	const asked = { workspaces: at.root, hypha: A, session: SESSION };
	return {
		at,
		scratch,
		from,
		said,
		/** The letting-go, handed what osprey said but for `over`. */
		letGo: (handed: Handed = inParts ? landedInParts(from) : landed(from)) =>
			lettingGo(at, from, handed, said),
		/** The settle of the whole carry. */
		settle: () =>
			settledRecorded({
				...asked,
				exec,
				home: at.home,
				self: process.pid,
				names: NAMES,
				state: at.state,
				say: (line) => said.push(line),
			}),
		/** The record on disk. */
		record: () => JSON.parse(readFileSync(leftRecordAt(from, SESSION), "utf8")),
	};
}

/** `pi-carry settle --landed` of the carry in `from`, as the machine `at` answers it. */
function lettingGo(at: Machine, from: string, handed: Handed, said: object[]) {
	return landedRecorded(
		["settle", A],
		{ session: SESSION },
		(line) => said.push(line),
		{
			read: async () => JSON.stringify(handed),
			shed: (asking) =>
				shedLeft({
					from,
					here: "kestrel",
					session: asking.session,
					handed: asking.handed,
					apart: false,
					seated: () => undefined,
					away: () => true,
					shared: () => [],
					holderOf: async () => undefined,
					openIn: async () => undefined,
					state: at.state,
					say: asking.say,
				}),
		},
		(ran) =>
			landedRecord({
				...ran,
				workspaces: at.root,
				names: NAMES,
				state: at.state,
			}),
	);
}

describe("the record a letting-go writes of the session that left", () => {
	it("says whole once a settle of the carry is kept and the landing took this machine's own archive", async () => {
		const { settle, letGo, said, record, from } = await carried();
		await settle();
		expect(said.at(-1), "no landing's word is here yet").toEqual({
			kind: "record",
			session: SESSION,
			whole: false,
			lacks: ["No word of its landing has reached this machine."],
		});

		const code = await letGo();

		expect(code).toBe(0);
		expect(said.at(-1)).toEqual(LINE);
		const { file, bytes, sha256 } = landed(from).arrival.scratchTaken;
		expect(record()).toMatchObject({
			session: SESSION,
			hypha: A,
			to: "osprey",
			taken: { file, bytes, sha256 },
			whole: true,
			lacks: [],
		});
	});

	it("says whole for a scratch that left in parts, by the one sum of the parts its landing took and this machine holds", async () => {
		const { settle, letGo, said, record, from } = await carried(true);
		await settle();

		const code = await letGo();

		expect(code).toBe(0);
		expect(said.at(-1)).toEqual(LINE);
		expect(record()).toMatchObject({
			session: SESSION,
			to: "osprey",
			taken: partsSaid(from),
			whole: true,
			lacks: [],
		});
		expect(record().taken, "parts, and no one file").not.toHaveProperty("file");
	});

	it("says whole though a part stays here: a part is no entry of the scratch, and the record is of its entries", async () => {
		const { settle, letGo, said, record, from } = await carried(true);
		await settle();
		const counted = { carry: String(doneIn(from).at), parts: [] };

		await letGo({ ...landedInParts(from), counted } as Handed);

		expect(said, "each part is said, as one that stays").toContainEqual(
			expect.objectContaining({ kind: "part", did: "stays" }),
		);
		expect(said.at(-1)).toEqual(LINE);
		expect(record()).toMatchObject({ whole: true, lacks: [] });
	});

	it("says a scratch in parts isn't known whole where the landing says no part taken", async () => {
		const { settle, letGo, said, record, from } = await carried(true);
		await settle();

		await letGo(landedInParts(from, { scratchPartsTaken: undefined }));

		expect((said.at(-1) as RecordLine).lacks?.[0]).toMatch(
			/^Its scratch isn't known whole where it landed: osprey doesn't say that one laying there counted every part/,
		);
		expect("taken" in record(), "no parts are named as held").toBe(false);
	});

	it("says the trees aren't known let go where no settle of the carry is kept", async () => {
		const { letGo, said, record } = await carried();

		await letGo();

		expect(said.at(-1)).toEqual({
			...LINE,
			whole: false,
			lacks: [NO_SETTLE],
		});
		expect(record().whole, "the record kept says not whole").toBe(false);
	});

	it("is kept for the settle that comes after, which then says whole by it", async () => {
		const { settle, letGo, said, record } = await carried();
		await letGo();

		const code = await settle();

		expect(code, "the settle's own code").toBe(0);
		expect(said.at(-1)).toEqual(LINE);
		expect(record()).toMatchObject({ to: "osprey", whole: true });
	});

	it("names an entry written since the carry packed, which stays", async () => {
		const { settle, letGo, said, scratch } = await carried();
		await settle();
		writeFileSync(join(scratch, "since.md"), "written since\n");

		await letGo();

		const last = said.at(-1) as RecordLine;
		expect(last.whole, "an entry of its scratch stays").toBe(false);
		expect(last.lacks).toHaveLength(1);
		expect(last.lacks?.[0]).toMatch(
			new RegExp(`^${join(scratch, "since.md")} of its scratch stays here: `),
		);
	});

	it("says why where the landing's word rests no letting-go, and names no archive", async () => {
		const { settle, letGo, said, record, from } = await carried();
		await settle();

		await letGo(saidOver(landed(from), { from: "skiff" }));

		expect(said.at(-1)).toEqual({
			...LINE,
			whole: false,
			lacks: [
				"Its scratch isn't known whole where it landed: What osprey said doesn't name this machine as the one the session came from, as a harness from before this doesn't.",
			],
		});
		expect("taken" in record(), "no archive is named as held").toBe(false);
	});

	it("reads nothing kept of an earlier carry of the session", async () => {
		const { at, settle, said } = await carried();
		keepLeft(at.state, A, SESSION, {
			carry: "2026-01-01T00:00:00.000Z",
			landed: { handed: HANDED, shed: { entries: [] } },
		});

		await settle();

		expect(said.at(-1)).toMatchObject({
			kind: "record",
			whole: false,
			lacks: ["No word of its landing has reached this machine."],
		});
	});

	it("writes none where this machine holds no done file of the session", async () => {
		const { at, from } = await carried();

		const line = landedRecord({
			workspaces: at.root,
			hypha: A,
			session: "s-unknown",
			handed: HANDED,
			rows: [],
			names: NAMES,
			state: at.state,
		});

		expect(line).toBe(undefined);
		expect(lies(leftRecordAt(from, "s-unknown"))).toBe("gone");
	});
});
