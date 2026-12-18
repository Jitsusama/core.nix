/**
 * The record a machine keeps of a session that left it
 * (lib/internal/carry/left-record.ts): what it says of a carry from
 * both ends' words, each thing it names as keeping the session from
 * being whole elsewhere, what its landing counted of a scratch sent
 * ahead, what a letting-go of its scratch adds to that, and what is
 * read back of one on disk.
 */

import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Handover } from "../../../../lib/internal/carry/handover.ts";
import {
	type LandingHanded,
	leftRecordAt,
	leftRecordSaid,
	recordLine,
	recordOf,
	type ScratchShed,
	writeLeftRecord,
} from "../../../../lib/internal/carry/left-record.ts";
import type { SettleLine } from "../../../../lib/internal/carry/settle.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "01a19111-left";
const HYPHA = "QEST-20261218-LEFT01";
const LEFT = Date.parse("2026-12-18T07:00:00.000Z");
const NOW = LEFT + 10 * 60_000;
const HEAD = "a".repeat(40);

/** A settle that let one tree go and ended settled. */
const SETTLED: SettleLine[] = [
	{ kind: "tree", path: "~/trees/app-topic", did: "let go" },
	{ kind: "settled", session: SESSION, let: 1 },
];

/** A done file of the session whose scratch held nothing, but for `over`. */
function done(over: Partial<Handover> = {}): Handover {
	return {
		session: SESSION,
		quest: HYPHA,
		cwd: "~",
		trees: [],
		at: new Date(LEFT).toISOString(),
		scratch: { files: 0, bytes: 0, stayed: [], stayedNeeded: 0 },
		...over,
	};
}

/** What tern said of the session's arrival a minute after it left, but for `over`. */
function landing(over: Record<string, unknown> = {}): LandingHanded {
	return {
		on: "tern",
		arrival: {
			session: SESSION,
			at: new Date(LEFT + 60_000).toISOString(),
			whole: true,
			scratch: { laid: true, files: 0, bytes: 0, stayed: [], stayedNeeded: 0 },
			...over,
		},
	};
}

/** The record of a carry that left nothing, but for what `over` says of it. */
const record = (
	over: {
		done?: Handover;
		landing?: LandingHanded | undefined;
		settled?: SettleLine[] | undefined;
		shed?: ScratchShed;
	} = {},
) =>
	recordOf({
		done: over.done ?? done(),
		landing: "landing" in over ? over.landing : landing(),
		settled: "settled" in over ? over.settled : SETTLED,
		shed: over.shed,
		now: NOW,
	});

/** The archive the session's scratch went in, as tern took it. */
const TAKEN = {
	file: `${SESSION}.scratch.tar`,
	bytes: 10_240,
	sha256: "b".repeat(64),
};

/** What both ends say of a scratch of two files that crossed in that archive. */
const CROSSED = {
	done: done({
		scratch: {
			file: TAKEN.file,
			files: 2,
			bytes: 9,
			stayed: [],
			stayedNeeded: 0,
		},
	}),
	landing: landing({
		scratch: { laid: true, files: 2, bytes: 9, stayed: [], stayedNeeded: 0 },
	}),
};

describe("the record a machine keeps of a session that left it", () => {
	it("says whole of one whose scratch held nothing, landed whole and settled", () => {
		expect(record()).toEqual({
			session: SESSION,
			hypha: HYPHA,
			at: new Date(NOW).toISOString(),
			carry: new Date(LEFT).toISOString(),
			to: "tern",
			arrived: new Date(LEFT + 60_000).toISOString(),
			went: { files: 0, bytes: 0 },
			landed: { files: 0, bytes: 0 },
			stayed: { needed: 0, bytes: 0, unweighed: 0, named: [] },
			unlaid: { needed: 0, bytes: 0, unweighed: 0, named: [] },
			trees: { went: 0, left: [] },
			whole: true,
			lacks: [],
		});
	});

	it("names each path its packing left that is needed, with what it weighed", () => {
		const said = record({
			done: done({
				scratch: {
					files: 0,
					bytes: 0,
					stayed: [
						{
							path: "handover-in/",
							why: "past 500000 entries in all",
							needed: true,
							bytes: 6_202_000_000,
							entries: 656_149,
						},
						{
							path: "tmp/",
							why: "the hypha's temporary folder",
							needed: false,
						},
						{ path: "s59/snap/", why: "a git checkout", needed: true },
					],
					stayedNeeded: 3,
					stayedNeededBytes: 6_202_000_000,
					stayedNeededUnweighed: 1,
				},
			}),
		});

		expect(said.whole, "something needed stayed").toBe(false);
		expect(said.stayed).toEqual({
			needed: 3,
			bytes: 6_202_000_000,
			unweighed: 1,
			named: [
				{
					path: "handover-in/",
					why: "past 500000 entries in all",
					needed: true,
					bytes: 6_202_000_000,
					entries: 656_149,
				},
				{ path: "s59/snap/", why: "a git checkout", needed: true },
			],
			more: 1,
		});
		expect(said.lacks).toEqual([
			"3 paths of its scratch stayed here and are needed (6202000000 bytes weighed, 1 folder not weighed): handover-in/ (past 500000 entries in all), s59/snap/ (a git checkout), 1 more",
		]);
	});

	it("is not whole where no word of its landing reached this machine", () => {
		const said = record({ landing: undefined });

		expect(said.whole, "a carry with no landing is not whole").toBe(false);
		expect(said.to, "nothing says where it went").toBeUndefined();
		expect(said.lacks).toEqual([
			"No word of its landing has reached this machine.",
		]);
	});

	it("takes a landing's word stamped before the carry for an earlier carry's", () => {
		const said = record({
			landing: landing({ at: new Date(LEFT - 5 * 60_000).toISOString() }),
		});

		expect(said.whole, "an earlier carry's word makes none whole").toBe(false);
		expect(said.arrived, "no arrival of this carry is said").toBeUndefined();
		expect(said.lacks).toEqual([
			"The word of its landing on tern is older than its carry, so it is an earlier carry's.",
		]);
	});

	it("says why an arrival that didn't come whole didn't", () => {
		const said = record({
			landing: landing({
				whole: false,
				why: "The tree ~/src/app was refused.",
			}),
		});

		expect(said.lacks).toEqual([
			"Its arrival on tern didn't come whole: The tree ~/src/app was refused.",
		]);
	});

	it("says an arrival still under way is no landing yet", () => {
		const said = record({
			landing: {
				on: "tern",
				arrival: {
					session: SESSION,
					at: new Date(LEFT + 1000).toISOString(),
					arriving: true,
				},
			},
		});

		expect(said.lacks).toEqual(["Its arrival on tern is still under way"]);
	});

	it("takes a word that names another session for no word of this one", () => {
		const said = record({ landing: landing({ session: "another" }) });

		expect(said.whole, "what stayed and is needed keeps it from whole").toBe(
			false,
		);
		expect(said.lacks).toEqual([
			"The word tern said of a landing names another session.",
		]);
	});

	it("is not whole where a scratch crossed and no sum holds both ends", () => {
		const said = record({
			done: done({
				scratch: {
					file: `${SESSION}.scratch.tar`,
					files: 12,
					bytes: 4096,
					stayed: [],
					stayedNeeded: 0,
				},
			}),
			landing: landing({
				scratch: { laid: true, files: 12, bytes: 4096, stayed: [] },
			}),
		});

		expect(said.went).toEqual({ files: 12, bytes: 4096 });
		expect(said.landed).toEqual({ files: 12, bytes: 4096 });
		expect(said.whole, "equal counts are no sum").toBe(false);
		expect(said.lacks).toEqual([
			"No sum holds what its landing laid against what left (12 files, 4096 bytes there; 12 files, 4096 bytes packed here), so its scratch isn't known whole there.",
		]);
	});

	it("names what its landing didn't lay, and a scratch not laid at all", () => {
		const said = record({
			landing: landing({
				scratch: {
					laid: false,
					files: 0,
					bytes: 0,
					stayed: [
						{ path: "notes.md", why: "newer here", needed: true },
						{ path: "target/", why: "build output", needed: false },
					],
					stayedNeeded: 1,
				},
			}),
		});

		expect(said.unlaid.needed).toBe(1);
		expect(said.lacks).toEqual([
			"Its landing hasn't laid its scratch.",
			"1 path of its scratch wasn't laid where it landed and is needed: notes.md (newer here)",
		]);
	});

	it("says a done file with no word of a scratch says nothing of one", () => {
		const { scratch: _none, ...bare } = done();
		const said = record({ done: bare });

		expect(said.whole, "a done file with no scratch is not whole").toBe(false);
		expect(said.went).toBeUndefined();
		expect(said.lacks).toEqual([
			"Its done file says nothing of its hypha's scratch.",
		]);
	});

	it("names the trees its carry left, a branch that stayed and a tree its settle kept", () => {
		const said = record({
			done: done({
				trees: [
					{
						path: "~/src/app",
						origin: "https://example.com/app.git",
						branch: "topic",
						head: HEAD,
						needs: [],
						others: { branches: [], stayed: "2 of its branches stayed: a, b" },
					},
				],
				treesLeft: {
					trees: [
						{ path: "~/src/big", why: "It is larger than a carry takes." },
					],
					more: 2,
				},
			}),
			settled: [
				{
					kind: "tree",
					path: "~/src/app",
					did: "kept",
					why: "It has commits since the carry, which stood at aaaaaaaaaaaa.",
				},
				{
					kind: "failed",
					why: `1 of session ${SESSION}'s trees hold work the carry lacks; carry it again or record it, then settle.`,
				},
			],
		});

		expect(said.trees).toEqual({
			went: 1,
			left: [{ path: "~/src/big", why: "It is larger than a carry takes." }],
			more: 2,
		});
		expect(said.lacks).toEqual([
			"Its carry left 3 trees here: ~/src/big (It is larger than a carry takes.), 2 more",
			"Branches of ~/src/app stayed here: 2 of its branches stayed: a, b",
			"The tree ~/src/app is kept here: It has commits since the carry, which stood at aaaaaaaaaaaa.",
			`Its carry isn't settled here: 1 of session ${SESSION}'s trees hold work the carry lacks; carry it again or record it, then settle.`,
		]);
	});

	it("names what lies under the scratch's own handover that no carry takes", () => {
		const said = recordOf({
			done: done(),
			landing: landing(),
			settled: SETTLED,
			own: { entries: 338, bytes: 1_510_897, named: ["lane-helpers/"] },
			now: NOW,
		});

		expect(said.own).toEqual({
			entries: 338,
			bytes: 1_510_897,
			named: ["lane-helpers/"],
		});
		expect(said.lacks).toEqual([
			"338 entries (1510897 bytes) lie under its scratch's own handover, which no carry takes: lane-helpers/",
		]);
	});

	it("says in its line whether it is whole, and what it lacks where it isn't", () => {
		expect(recordLine(record())).toEqual({
			kind: "record",
			session: SESSION,
			to: "tern",
			whole: true,
		});
		expect(recordLine(record({ landing: undefined }))).toEqual({
			kind: "record",
			session: SESSION,
			whole: false,
			lacks: ["No word of its landing has reached this machine."],
		});
	});
});

/** The sum a carry's last walk said of its scratch in all. */
const SUM = "c".repeat(64);

/**
 * A done file of a carry that followed its second pass ahead: three
 * files changed since, forty in all, but for what `over` says of all.
 */
const followed = (over: Record<string, unknown> = {}) =>
	done({
		scratch: {
			file: `${SESSION}.scratch.tar`,
			files: 3,
			bytes: 120,
			stayed: [],
			stayedNeeded: 0,
			ahead: {
				after: 2,
				gone: [],
				files: 40,
				bytes: 9000,
				sha256: SUM,
				...over,
			},
		},
	});

/** What tern said of a scratch it placed, having counted `counted` in it. */
const placed = (counted?: Record<string, unknown>) =>
	landing({
		scratch: {
			laid: true,
			files: 40,
			bytes: 9000,
			stayed: [],
			stayedNeeded: 0,
			...(counted === undefined ? {} : { counted }),
		},
	});

describe("the record of a session whose scratch followed a pass sent ahead", () => {
	it("says whole where its landing counted what its done file says left, and keeps the count", () => {
		const counted = { files: 40, bytes: 9000, sha256: SUM };

		const said = record({ done: followed(), landing: placed(counted) });

		expect(said.lacks).toEqual([]);
		expect(said.whole, "one sum holds both ends").toBe(true);
		expect(said.counted).toEqual(counted);
		expect(said.went, "the scratch in all, not what changed").toEqual({
			files: 40,
			bytes: 9000,
		});
	});

	it.each([
		[
			"fewer files",
			{ files: 39, bytes: 9000, sha256: SUM },
			"Its landing counted 39 files, 9000 bytes of its scratch, and 40 files, 9000 bytes left here, so its scratch isn't whole there.",
		],
		[
			"other bytes",
			{ files: 40, bytes: 9001, sha256: SUM },
			"Its landing counted 40 files, 9001 bytes of its scratch, and 40 files, 9000 bytes left here, so its scratch isn't whole there.",
		],
		[
			"as many under another sum",
			{ files: 40, bytes: 9000, sha256: "d".repeat(64) },
			"Its landing counted the 40 files, 9000 bytes that left under another sum, so a path or a size differs there.",
		],
	])("is not whole where its landing counted %s", (_what, counted, lack) => {
		const said = record({ done: followed(), landing: placed(counted) });

		expect(said.whole, "the counts differ").toBe(false);
		expect(said.lacks).toEqual([lack]);
		expect("counted" in said, "no count is kept as holding").toBe(false);
	});

	it.each([
		["no count", undefined],
		["a count with no sum", { files: 40, bytes: 9000 }],
	])("is not whole where its landing says %s", (_what, counted) => {
		const said = record({ done: followed(), landing: placed(counted) });

		expect(said.lacks).toEqual([
			"Its landing says no count of the scratch that was sent ahead of it, so nothing holds what it placed against the 40 files, 9000 bytes that left.",
		]);
	});

	it("is not whole where its done file gives no sum of the scratch in all", () => {
		const said = record({
			done: followed({ sha256: undefined }),
			landing: placed({ files: 40, bytes: 9000, sha256: SUM }),
		});

		expect(said.lacks).toEqual([
			"Its done file says its scratch followed a pass sent ahead and gives no sum of what it held in all, so nothing holds what landed against it.",
		]);
	});

	it("is not whole on a carry that brought nothing new where its landing says no count", () => {
		const said = record({
			done: done({
				scratch: {
					files: 0,
					bytes: 0,
					stayed: [],
					stayedNeeded: 0,
					ahead: { after: 2, gone: [], files: 40, bytes: 9000, sha256: SUM },
				},
			}),
		});

		expect(said.whole, "forty files went ahead of it").toBe(false);
		expect(said.lacks).toHaveLength(1);
		expect(said.lacks[0]).toMatch(/^Its landing says no count of the scratch/);
	});

	it("keeps no count where the landing's word is an earlier carry's", () => {
		const said = record({
			done: followed(),
			landing: landing({
				at: new Date(LEFT - 3_600_000).toISOString(),
				scratch: {
					laid: true,
					counted: { files: 40, bytes: 9000, sha256: SUM },
				},
			}),
		});

		expect(said.whole, "the word is of another carry").toBe(false);
		expect("counted" in said, "no count is kept as holding").toBe(false);
	});
});

describe("the record of a session whose scratch was let go of", () => {
	it("says whole of a scratch that crossed where its landing took this machine's own archive and no entry stays", () => {
		const said = record({
			...CROSSED,
			shed: {
				entries: [
					{ path: "/scratch/notes.md", did: "let go" },
					{ path: "/scratch/runs", did: "listed", why: "named, not taken" },
				],
				taken: TAKEN,
			},
		});

		expect(said.lacks).toEqual([]);
		expect(said.whole, "a sum holds both ends and nothing stays").toBe(true);
		expect(said.taken).toEqual(TAKEN);
	});

	it("says whole of a scratch that crossed in parts where its landing took the parts this machine's own come to", () => {
		const taken = { parts: 3, bytes: 30_720, sha256: "c".repeat(64) };
		const said = record({
			...CROSSED,
			shed: { entries: [{ path: "/scratch/notes.md", did: "let go" }], taken },
		});

		expect(said.lacks).toEqual([]);
		expect(said.whole, "one sum holds both ends and nothing stays").toBe(true);
		expect(said.taken, "the parts, and no archive's name").toEqual(taken);
	});

	it("names each entry that stays here, and one whose removal didn't finish, with why", () => {
		const said = record({
			...CROSSED,
			shed: {
				entries: [
					{ path: "/scratch/notes.md", did: "let go" },
					{
						path: "/scratch/snap",
						did: "stays",
						why: "A repository lies in it.",
					},
					{ path: "/scratch/runs", did: "kept", why: "rm refused it" },
					{ path: "/scratch/odd", did: "stays" },
				],
				taken: TAKEN,
			},
		});

		expect(said.whole, "entries of its scratch stay").toBe(false);
		expect(said.lacks).toEqual([
			"/scratch/snap of its scratch stays here: A repository lies in it.",
			"/scratch/runs of its scratch stays here: rm refused it",
			"/scratch/odd of its scratch stays here: its letting-go said no why",
		]);
		expect(said.taken, "the archive is still the one it took").toEqual(TAKEN);
	});

	it("names sixteen entries that stay and counts the rest", () => {
		const entries = Array.from({ length: 18 }, (_, n) => ({
			path: `/scratch/e${n}`,
			did: "stays",
			why: "written since",
		}));

		const { lacks } = record({ ...CROSSED, shed: { entries, taken: TAKEN } });

		expect(lacks).toHaveLength(17);
		expect(lacks.at(-1)).toBe("2 more entries of its scratch stay here.");
	});

	it("says why of a scratch its letting-go kept whole, and names no archive", () => {
		const said = record({
			...CROSSED,
			shed: {
				stays: "This machine's own copy of the archive is gone.",
				entries: [],
				taken: TAKEN,
			},
		});

		expect(said.lacks).toEqual([
			"Its scratch isn't known whole where it landed: This machine's own copy of the archive is gone.",
		]);
		expect("taken" in said, "no archive is named as held").toBe(false);
	});

	it("takes no letting-go that names no archive for a sum", () => {
		const said = record({ ...CROSSED, shed: { entries: [] } });

		expect(said.lacks).toEqual([
			"Its letting-go names no archive and no parts its landing took, so no sum holds what was laid against what left.",
		]);
	});

	it("names no archive where the landing's word is an earlier carry's", () => {
		const said = record({
			done: CROSSED.done,
			landing: landing({ at: new Date(LEFT - 3_600_000).toISOString() }),
			shed: { entries: [], taken: TAKEN },
		});

		expect(said.whole, "the word is of another carry").toBe(false);
		expect("taken" in said, "no archive is named as held").toBe(false);
	});

	it("says whole of a scratch that held nothing, whatever its letting-go said", () => {
		const said = record({
			shed: {
				stays: "This carry's done file names no one archive.",
				entries: [],
			},
		});

		expect(said.lacks).toEqual([]);
		expect(said.whole, "nothing went, so nothing is to hold").toBe(true);
	});

	it("says its trees aren't known let go where no settle of the whole carry is known of", () => {
		const said = record({ settled: undefined });

		expect(said.whole, "no settle said what became of its trees").toBe(false);
		expect(said.lacks).toEqual([
			"No settle of its whole carry is known of on this machine, so its trees aren't known let go.",
		]);
	});
});

describe("a record read back from a handover", () => {
	/** A handover folder in a scratch of its own. */
	const handover = () =>
		join(folder(made, "scratch"), HYPHA, "handover", "kestrel");

	it("says what the record of that very carry says", () => {
		const into = handover();
		mkdirSync(into, { recursive: true });
		writeLeftRecord(into, record());

		expect(leftRecordSaid(into, SESSION, new Date(LEFT).toISOString())).toEqual(
			{
				whole: true,
				to: "tern",
				arrived: new Date(LEFT + 60_000).toISOString(),
				lacks: [],
			},
		);
	});

	it("says nothing by a record an earlier carry of the session left", () => {
		const into = handover();
		mkdirSync(into, { recursive: true });
		writeLeftRecord(into, record());

		expect(
			leftRecordSaid(into, SESSION, new Date(LEFT + 3_600_000).toISOString()),
			"the done file that stands is a later carry's",
		).toBeUndefined();
		expect(
			leftRecordSaid(into, SESSION, undefined),
			"a done file with no stamp names no carry",
		).toBeUndefined();
	});

	it("reads a record that says whole and names something it lacks as not whole", () => {
		const into = handover();
		mkdirSync(into, { recursive: true });
		writeFileSync(
			leftRecordAt(into, SESSION),
			JSON.stringify({ ...record(), lacks: ["a path stayed"] }),
		);

		expect(leftRecordSaid(into, SESSION, new Date(LEFT).toISOString())).toEqual(
			{
				whole: false,
				to: "tern",
				arrived: new Date(LEFT + 60_000).toISOString(),
				lacks: ["a path stayed"],
			},
		);
	});

	it("reads no record through a link, and writes none through one", () => {
		const scratch = join(folder(made, "scratch"), HYPHA);
		const elsewhere = folder(made, "elsewhere");
		mkdirSync(join(scratch, "handover"), { recursive: true });
		const into = join(scratch, "handover", "kestrel");
		symlinkSync(elsewhere, into);
		writeFileSync(
			join(elsewhere, `${SESSION}.left.json`),
			JSON.stringify(record()),
		);

		expect(() => writeLeftRecord(into, record())).toThrow(/a link/);

		const real = handover();
		mkdirSync(real, { recursive: true });
		symlinkSync(
			join(elsewhere, `${SESSION}.left.json`),
			leftRecordAt(real, SESSION),
		);
		expect(
			leftRecordSaid(real, SESSION, new Date(LEFT).toISOString()),
			"a link where the record lies is no record",
		).toBeUndefined();
	});
});
