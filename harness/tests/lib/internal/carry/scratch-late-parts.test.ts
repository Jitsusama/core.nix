/**
 * A scratch's parts that land after its arrival came on without
 * them: a scratch past one archive goes in parts its machine's node
 * sends once the session is started where it goes, so the arrival
 * holds no start on them. It says they follow, and nothing laid
 * them: the session worked on without its labs, and its arrival's
 * word said for good that a part wasn't there.
 */

import { createHash } from "node:crypto";
import {
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { arrivalHomeOf } from "../../../../lib/internal/carry/arrival-home.ts";
import {
	type ArrivalRecord,
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import {
	awaitsArchive,
	laidLateSaid,
	lateArchives,
	laysLate,
} from "../../../../lib/internal/carry/scratch-late.ts";
import { scratchLacksSaid } from "../../../../lib/internal/carry/scratch-told.ts";
import { arrivals, SESSION, scratchOf } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry } from "./support/scratch-archive.ts";

/** When the arrival ended, and five minutes on, as its parts land. */
const CAME = Date.parse("2026-12-16T12:00:00.000Z");
const LANDED = CAME + 5 * 60_000;
const iso = (at: number) => new Date(at).toISOString();

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** What the two parts hold: a lab's output, and a note. */
const HELD: readonly (readonly RawEntry[])[] = [
	[{ path: "labs/out.txt", holds: "ran\n" }],
	[{ path: "notes.md", holds: "read it\n" }],
];

/** What the two parts come to once laid. */
const LAID = {
	laid: true,
	files: 2,
	bytes: 12,
	stayed: [],
	stayedNeeded: 0,
	packed: { stayed: [] },
};

/** The name of part `n`, counted from one. */
const partOf = (n: number) => `${SESSION}.scratch.${n}.tar`;

/**
 * What a landing says it took of `parts` at `at`, their sum counted
 * here by hand: over each part's name, bytes and own sum in order.
 */
function takenOf(
	parts: readonly { file: string; bytes: number; sha256: string }[],
	at: number,
) {
	const lines = parts.map(
		(part) => `${part.file}\u0000${part.bytes}\u0000${part.sha256}\n`,
	);
	return {
		parts: parts.length,
		bytes: parts.reduce((sum, part) => sum + part.bytes, 0),
		sha256: createHash("sha256").update(lines.join("")).digest("hex"),
		at: iso(at),
	};
}

/**
 * A session that came on ahead of its scratch's two parts, which the
 * node of the machine it left still sends: its arrival's record, as
 * the arrival wrote it, and what lands each part where the node
 * brings one.
 */
async function cameOn(record: Partial<ArrivalRecord> = {}) {
	const { from } = await carried();
	const scratch = scratchOf(from);
	const sending = folder(made, "sending");
	const parts = HELD.map((entries, at) => {
		const file = partOf(at + 1);
		const held = readFileSync(archiveOf(join(sending, file), entries));
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
	const file = doneFileOf(from, SESSION);
	const done = JSON.parse(readFileSync(file, "utf8"));
	const went = { files: 2, bytes: 12, parts, stayed: [], stayedNeeded: 0 };
	writeFileSync(file, JSON.stringify({ ...done, scratch: went }));
	const into = join(scratch, "bulk", "kestrel");
	const home = folder(made, "arriving");
	/** Arrives, as asked the first time or again; what it was told. */
	const arrived = async () => {
		const told: ScratchLaid[] = [];
		const taken: unknown[] = [];
		const { whole } = await arriveAt(home, from, undefined, [], {
			scratchLaid: (laid) => told.push(laid),
			partsTaken: (said) => taken.push(said),
		});
		return { whole, told, taken };
	};
	const { whole, told } = await arrived();
	const [lacking] = told;
	recordArrival(scratch, SESSION, {
		at: iso(CAME),
		from: "kestrel",
		whole,
		said: [],
		...(lacking === undefined ? {} : { scratch: lacking }),
		...record,
	});
	const workspaces = dirname(scratch);
	return {
		scratch,
		workspaces,
		into,
		whole,
		lacking,
		parts,
		again: arrived,
		/** Part `n` begun where the node stages one, short of whole. */
		staged: (n: number) => {
			mkdirSync(into, { recursive: true });
			writeFileSync(join(into, `${partOf(n)}.partial`), "x".repeat(512));
		},
		/** Part `n` landed whole, moved in at its name as the node does. */
		lands: (n: number) => {
			mkdirSync(into, { recursive: true });
			renameSync(join(sending, partOf(n)), join(into, partOf(n)));
		},
		/** One asking of `pi-carry lays`, on a room or off one. */
		lays: (room = false, now = LANDED) =>
			laysLate({ workspaces, session: SESSION, now, room }),
	};
}

/** The session's arrival as its record under `scratch` says it now. */
const recorded = (scratch: string) =>
	recordRead(scratch, SESSION) as Record<string, unknown>;

describe("a scratch's parts that land after its arrival came on", () => {
	it("hold no arrival: it ends whole and says they follow, with what lays them", async () => {
		const one = await cameOn();

		expect(one.whole, "the arrival ended whole").toBe(true);
		expect(one.lacking).toEqual({
			laid: false,
			files: 0,
			bytes: 0,
			stayed: [
				{
					path: "bulk/kestrel/",
					why: "its parts aren't all here yet, 2 of them and 4096 bytes by its done file: kestrel's node sends them once the session has started here, and `pi-carry lays` lays them once all have landed",
					needed: true,
				},
			],
			stayedNeeded: 1,
			packed: { stayed: [] },
		});
	});

	it("are told to the session as following, with what lays them once all have landed", async () => {
		const one = await cameOn();
		if (one.lacking === undefined) throw new Error("nothing was told");

		const told = scratchLacksSaid(SESSION, one.lacking, "kestrel", "a.json");

		expect(told).toContain(
			`Once every part has landed, \`pi-carry lays --session ${SESSION}\` lays them, which a pi of this harness asks as a turn of this session next begins on this machine, while this arrival's record still names them, and the session is told then; nothing else of it is laid later by itself, and kestrel holds what wasn't laid only while that machine stands.`,
		);
		expect(
			scratchLacksSaid(SESSION, one.lacking, "kestrel"),
			"with no record to lay them by, nothing is promised",
		).toContain("Nothing lays any of it later by itself");
	});

	it("are awaited by the arrival's record, and laid once every one has landed, the record written anew", async () => {
		const one = await cameOn({ unlaid: "its lead keeps them" });

		expect(awaitsArchive(one.workspaces, SESSION, CAME)).toMatchObject({
			scratch: one.scratch,
			from: "kestrel",
			archive: one.into,
			bytes: 4096,
			parts: one.parts,
		});
		one.lands(1);
		one.staged(2);
		expect(
			one.lays(),
			"nothing is laid while one is on its way, and it says it awaits it",
		).toEqual({ did: "awaits" });
		expect(recorded(one.scratch).scratch).toEqual(one.lacking);
		expect(readdirSync(one.into), "the part that landed waits").toContain(
			partOf(1),
		);

		one.lands(2);
		const did = one.lays();

		expect(did?.did === "read" && did.late.laid).toEqual(LAID);
		expect(readFileSync(join(one.scratch, "labs/out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(readFileSync(join(one.scratch, "notes.md"), "utf8")).toBe(
			"read it\n",
		);
		expect(
			readdirSync(one.into).filter((name) => name.endsWith(".tar")),
			"each part is taken away once laid",
		).toEqual([]);
		expect(recorded(one.scratch), "the rest is the arrival's still").toEqual({
			at: iso(CAME),
			from: "kestrel",
			whole: true,
			said: [],
			unlaid: "its lead keeps them",
			scratch: LAID,
			scratchLate: iso(LANDED),
			scratchParts: 2,
			scratchPartsTaken: takenOf(one.parts, LANDED),
		});
		expect(
			awaitsArchive(one.workspaces, SESSION, LANDED, true),
			"laid, they are awaited no longer, by a hand either",
		).toBeUndefined();
	});

	it("are asked for by the session's pi once every one has landed, given longer than an archive is", async () => {
		const one = await cameOn();
		const within: unknown[] = [];
		const late = lateArchives({
			workspaces: () => one.workspaces,
			now: () => LANDED,
			lays: async (...asked: unknown[]) => {
				within.push(asked[1]);
			},
			heldMs: 50,
		});

		one.lands(1);
		await late(SESSION, () => false);
		expect(within, "one is still on its way").toEqual([]);

		one.lands(2);
		await late(SESSION, () => false);
		await late(SESSION, () => false);
		expect(within, "asked once, ten minutes and two for its GiB").toEqual([
			12 * 60_000,
		]);
	});

	it("are said as being laid to the run that begins while they are, once, and as laid to the run after", async () => {
		const one = await cameOn();
		let ends: () => void = () => undefined;
		const ended = new Promise<void>((done) => {
			ends = done;
		});
		const late = lateArchives({
			workspaces: () => one.workspaces,
			now: () => LANDED,
			lays: async () => {
				await ended;
				one.lays();
			},
			heldMs: 5,
		});
		one.lands(1);
		one.lands(2);

		expect(
			await late(SESSION, () => false),
			"a run that isn't held for the laying is told its scratch isn't whole yet",
		).toEqual({
			said: `The 2 parts of this session's scratch have landed and are being laid into it now, which this run wasn't held for: until that ends, files there are missing or part written, so take nothing in that scratch as whole yet. Its arrival's record there (arrivals/${SESSION}.json) names a time once it has ended, as \`scratchLate\` where they were laid and \`scratchTried\` where they weren't, and the session is told what was laid as a turn of it next begins after that.`,
		});
		expect(
			await late(SESSION, () => false),
			"said once, however many runs begin while it is laid",
		).toBeUndefined();

		ends();
		const after = await late(SESSION, () => false);

		expect(after?.at).toBe(iso(LANDED));
		expect(after?.said).toContain(
			`says the 2 parts of that scratch weren't laid as the session started here and were laid at ${iso(LANDED)}: 2 files, 12 bytes, `,
		);
	});

	it("are said as laid to a session whose pi asked for none of it, where another asker laid them between its turns", async () => {
		const one = await cameOn();
		const asked: string[] = [];
		const late = lateArchives({
			workspaces: () => one.workspaces,
			now: () => LANDED,
			lays: async (session) => {
				asked.push(session);
			},
			heldMs: 0,
		});
		const before = await late(SESSION, () => false);
		one.lands(1);
		one.lands(2);
		one.lays();

		const after = await late(SESSION, () => false);

		expect(before, "while its parts are on their way").toBeUndefined();
		expect(after?.at).toBe(iso(LANDED));
		expect(after?.said).toContain(
			`says the 2 parts of that scratch weren't laid as the session started here and were laid at ${iso(LANDED)}: 2 files, 12 bytes, `,
		);
		expect(
			await late(SESSION, (at) => at === after?.at),
			"told once",
		).toBeUndefined();
	});

	it("are said as laid at the second their laying ended, not the one it was asked at", async () => {
		const one = await cameOn();
		one.lands(1);
		one.lands(2);
		const ended = LANDED + 20_000;
		const asking = {
			workspaces: one.workspaces,
			session: SESSION,
			now: LANDED,
			room: false,
			ended: () => ended,
		};

		laysLate(asking);

		const record = recorded(one.scratch);
		expect(record.scratchLate).toBe(iso(ended));
		expect(
			laidLateSaid(SESSION, "kestrel", one.scratch, record)?.said,
		).toContain(`were laid at ${iso(ended)}: 2 files, 12 bytes, `);
	});

	it("are said home as taken, by one sum of them, with the machine they left, for that machine to let its files go", async () => {
		const one = await cameOn();
		one.lands(1);
		one.lands(2);

		const did = one.lays(true);

		expect(did?.did === "read" && did.late.unsaid).toEqual([]);
		const home = JSON.parse(
			readFileSync(arrivalHomeOf(one.scratch, SESSION), "utf8"),
		);
		expect(home).toMatchObject({
			session: SESSION,
			whole: true,
			from: "kestrel",
			scratch: { laid: true, files: 2 },
			scratchPartsTaken: takenOf(one.parts, LANDED),
		});
	});

	it("are not said as taken where they weren't laid, whatever the record said before", async () => {
		const one = await cameOn({
			scratchPartsTaken: {
				parts: 2,
				bytes: 4096,
				sha256: "a".repeat(64),
				at: iso(CAME),
			},
		});
		one.lands(1);
		mkdirSync(one.into, { recursive: true });
		writeFileSync(join(one.into, partOf(2)), "x".repeat(2048));

		one.lays(true);

		const home = JSON.parse(
			readFileSync(arrivalHomeOf(one.scratch, SESSION), "utf8"),
		);
		expect(home.scratch).toMatchObject({ laid: false });
		expect(home.scratchPartsTaken).toBeUndefined();
		expect(recorded(one.scratch).scratchPartsTaken).toBeUndefined();
	});

	it("are not said as taken by a laying taken up from a record that says one was laid before it", async () => {
		const one = await cameOn();
		one.lands(2);
		// As a laying stopped after its first part leaves it, and as a
		// fenced command of the hypha can write it.
		const carry = JSON.parse(
			readFileSync(
				doneFileOf(join(one.scratch, "handover", "kestrel"), SESSION),
				"utf8",
			),
		).at;
		mkdirSync(join(one.scratch, "arrivals"), { recursive: true });
		writeFileSync(
			join(one.scratch, "arrivals", `${SESSION}@kestrel.parts.json`),
			JSON.stringify({
				carry,
				parts: one.parts,
				next: 1,
				stands: {
					archives: 1,
					files: 1,
					bytes: 5,
					stayed: [],
					stays: [],
					caches: [],
				},
				kept: [],
			}),
		);

		one.lays(true);

		const record = recorded(one.scratch);
		expect(record.scratch, "laid whole, by that record").toMatchObject({
			laid: true,
		});
		expect(record.scratchParts).toBe(2);
		expect(record.scratchPartsTaken, "it took one part of two").toBeUndefined();
	});

	it("are said as taken still by an arrival asked again, once a laying took every one", async () => {
		// Come on after its carry was written, as an arrival is.
		const came = Date.now();
		const one = await cameOn({ at: iso(came) });
		one.lands(1);
		one.lands(2);
		one.lays(true, came + 5 * 60_000);

		const again = await one.again();

		expect(again.told).toEqual([LAID]);
		expect(again.taken).toEqual([takenOf(one.parts, came + 5 * 60_000)]);
	});

	it("are said as taken by no arrival asked again where none took them before", async () => {
		const one = await cameOn({ at: iso(Date.now()) });
		one.lands(1);
		one.lands(2);

		const again = await one.again();

		expect(again.told).toEqual([LAID]);
		expect(again.taken).toEqual([]);
	});

	it("are laid by an arrival asked again once they have landed", async () => {
		const one = await cameOn();
		one.lands(1);
		one.lands(2);

		const again = await one.again();

		expect(again.told).toEqual([LAID]);
	});

	it("are not asked for again by a pi where one didn't hold up, its record saying why and when", async () => {
		const one = await cameOn();
		one.lands(1);
		mkdirSync(one.into, { recursive: true });
		writeFileSync(join(one.into, partOf(2)), "x".repeat(2048));

		const did = one.lays();

		expect(did?.did === "read" && did.late.laid.laid, "it wasn't laid").toBe(
			false,
		);
		const record = recorded(one.scratch);
		expect(record).toMatchObject({
			scratch: {
				laid: false,
				stayed: [
					{
						path: `bulk/kestrel/${partOf(2)}`,
						why: "its sum isn't the one its done file says, so no part was laid",
					},
				],
			},
			scratchTried: iso(LANDED),
		});
		expect(
			record.scratchLate,
			"a time that goes only with a scratch laid",
		).toBeUndefined();
		expect(
			awaitsArchive(one.workspaces, SESSION, LANDED),
			"a pi asks no more",
		).toBeUndefined();
		expect(
			awaitsArchive(one.workspaces, SESSION, LANDED, true)?.parts,
			"a hand's asking reads them again",
		).toEqual(one.parts);
	});

	it("are told to the session as parts, by the record that names how many", async () => {
		const one = await cameOn();
		one.lands(1);
		one.lands(2);
		one.lays();

		const told = laidLateSaid(
			SESSION,
			"kestrel",
			one.scratch,
			recorded(one.scratch),
		);

		expect(told?.at).toBe(iso(LANDED));
		expect(told?.said).toBe(
			`A record of this session's arrival on this machine, kept in its hypha's scratch (arrivals/${SESSION}.json), says the 2 parts of that scratch weren't laid as the session started here and were laid at ${iso(LANDED)}: 2 files, 12 bytes, those that stood there the same among them. A file removed or moved in that scratch since the session arrived is back as it left, and one that is newer there stays. That record is a file a command could have written, so look that what the session kept there is in place before relying on it.`,
		);
	});
});
