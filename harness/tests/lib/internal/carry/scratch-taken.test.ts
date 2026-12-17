/**
 * The archive a carried scratch came in, once the scratch is laid
 * from it: it stayed beside its done file for good, so the scratch
 * stood twice on the machine it landed on. It is taken away only
 * once each file it holds is found standing in the scratch, its
 * record written first, and kept, said why, at any doubt.
 */

import { createHash } from "node:crypto";
import {
	copyFileSync,
	existsSync,
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	statSync,
	symlinkSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { newestArrival } from "../../../../lib/internal/carry/arrival-from.ts";
import {
	type ArrivalRecord,
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	lateArchives,
	laysLate,
} from "../../../../lib/internal/carry/scratch-late.ts";
import {
	keptSaid,
	standsLaid,
	takeLaid,
	takesLaid,
} from "../../../../lib/internal/carry/scratch-taken.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import { cameWithout } from "./support/came-without.ts";
import { folder, removeAll } from "./support/machines.ts";
import { writtenAt, wrote } from "./support/scratch-archive.ts";

const ARCHIVE = `${SESSION}.scratch.tar`;

/** When the arrival ended, when its archive was laid, and a look after. */
const CAME = Date.parse("2026-12-16T12:00:00.000Z");
const LAID = CAME + 5 * 60_000;
const AFTER = LAID + 60_000;
const iso = (at: number) => new Date(at).toISOString();

/** A time a file was written that is later than any a carry packed here. */
const LATER = Math.floor(Date.now() / 1000) + 3600;
/** One earlier than any. */
const EARLIER = 1_000_000_000;
/** When the files a case names were written where they left: before it came. */
const WRITTEN = CAME / 1000 - 3600;

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A session whose scratch was laid from its archive after it came:
 * the scratch it left held `files` beside `labs/out.txt`, and
 * `before` is done to the scratch here before the archive is laid.
 */
async function laidFrom(
	files: Readonly<Record<string, string>> = {},
	before: (scratch: string) => void = () => {},
) {
	const left = folder(made, "left");
	for (const [path, holds] of Object.entries(files)) {
		writtenAt(wrote(left, path, holds), WRITTEN);
	}
	const one = await cameWithout({
		workspaces: folder(made, "workspaces"),
		left,
		held: folder(made, "held"),
		session: SESSION,
		quest: QUEST,
		came: CAME,
	});
	before(one.scratch);
	one.lands();
	const { workspaces } = one;
	laysLate({ workspaces, session: SESSION, now: LAID, room: false });
	const standing = (again = false) => {
		const newest = newestArrival(SESSION, workspaces, AFTER);
		if (newest === undefined) throw new Error("no arrival is recorded");
		return standsLaid(newest, workspaces, SESSION, again);
	};
	return {
		...one,
		bytes: statSync(one.archive).size,
		sha256: createHash("sha256")
			.update(readFileSync(one.archive))
			.digest("hex"),
		standing,
		/** Takes what stands, which a case that takes is owed. */
		take: (at: Partial<Parameters<typeof takeLaid>[2]> = {}) => {
			const stands = standing(true);
			if (stands === undefined) throw new Error("no archive stands");
			return takeLaid(stands, SESSION, { now: AFTER, ...at });
		},
		takes: (now = AFTER) => takesLaid({ workspaces, session: SESSION, now }),
	};
}

/** The session's arrival as its record under `scratch` says it now. */
const recorded = (scratch: string) =>
	recordRead(scratch, SESSION) as Record<string, unknown>;

/** The record under `scratch` written anew as `change` makes it. */
function recordedAnew(
	scratch: string,
	change: (record: Record<string, unknown>) => Record<string, unknown>,
): void {
	const anew = change(recorded(scratch)) as unknown as ArrivalRecord;
	recordArrival(scratch, SESSION, anew);
}

/** The done file beside `archive`, written anew as `change` makes it. */
function doneAnew(
	archive: string,
	change: (done: Record<string, unknown>) => Record<string, unknown>,
): void {
	const file = doneFileOf(dirname(archive), SESSION);
	const done = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(file, JSON.stringify(change(done)));
}

describe("the archive a scratch was laid from", () => {
	it("is taken away once each file it holds stands in the scratch, its record saying first which archive was held and that it went", async () => {
		const one = await laidFrom({ "notes/plan.md": "first\n" });
		const archive = { file: ARCHIVE, bytes: one.bytes, sha256: one.sha256 };

		const took = one.take();

		expect(took).toEqual({ taken: true, archive, unsaid: [] });
		expect(existsSync(one.archive), "the archive").toBe(false);
		expect(recorded(one.scratch)).toMatchObject({
			scratch: { laid: true, files: 2 },
			scratchArchive: { ...archive, at: iso(AFTER), newer: [] },
			scratchTaken: { ...archive, at: iso(AFTER) },
		});
		expect(recorded(one.scratch).scratchKept).toBeUndefined();
		expect(readFileSync(join(one.scratch, "notes/plan.md"), "utf8")).toBe(
			"first\n",
		);
	});

	it("leaves the folder it lay in and the done file beside it, which the share that brought them reads", async () => {
		const one = await laidFrom();

		one.take();

		expect(
			existsSync(doneFileOf(dirname(one.archive), SESSION)),
			"the done file",
		).toBe(true);
		expect(one.standing(true), "nothing stands to take twice").toBeUndefined();
		expect(one.takes(), "asked again").toBeUndefined();
	});

	it("is taken where a file stood newer in the scratch than the one that came, the record naming it", async () => {
		const one = await laidFrom({ "notes/plan.md": "as it left\n" }, (scratch) =>
			writtenAt(wrote(scratch, "notes/plan.md", "written here since\n"), LATER),
		);

		const took = one.take();

		expect(took.taken, "taken").toBe(true);
		expect(recorded(one.scratch)).toMatchObject({
			scratch: { stayed: [{ path: "notes/plan.md", why: "newer here" }] },
			scratchArchive: { newer: ["notes/plan.md"] },
		});
		expect(readFileSync(join(one.scratch, "notes/plan.md"), "utf8")).toBe(
			"written here since\n",
		);
	});

	it("is taken where the session wrote a file anew since it was laid", async () => {
		const one = await laidFrom();
		writtenAt(wrote(one.scratch, "labs/out.txt", "ran again\n"), LATER);

		expect(one.take().taken, "taken").toBe(true);
		expect(recorded(one.scratch)).toMatchObject({
			scratchArchive: { newer: ["labs/out.txt"] },
		});
	});

	it("stays where a file it holds stands in the scratch no longer, the record saying why and since when", async () => {
		const one = await laidFrom({ "notes/plan.md": "first\n" });
		unlinkSync(join(one.scratch, "notes/plan.md"));

		const took = one.take();

		const why = `1 file or folder it holds doesn't stand in the scratch, "notes/plan.md" the first`;
		expect(took).toEqual({ taken: false, why, unsaid: [] });
		expect(existsSync(one.archive), "the archive").toBe(true);
		expect(recorded(one.scratch).scratchKept).toEqual({ at: iso(AFTER), why });
		expect(recorded(one.scratch).scratchTaken).toBeUndefined();
		expect(recorded(one.scratch).scratchArchive).toBeUndefined();
	});

	it("stays where a folder it holds is gone, though it held no file", async () => {
		const one = await laidFrom({}, () => {});
		rmSync(join(one.scratch, "labs"), { recursive: true });

		const took = one.take();

		expect(took).toMatchObject({
			taken: false,
			why: expect.stringMatching(
				/^2 files or folders it holds don't stand in the scratch, "labs" the first$/,
			),
		});
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("stays where a file stands changed and no newer than the one that came, which a damaged one is", async () => {
		const one = await laidFrom();
		writtenAt(wrote(one.scratch, "labs/out.txt", "RAN\n"), EARLIER);

		const took = one.take();

		expect(took).toMatchObject({
			taken: false,
			why: `1 file it holds stands there changed and no newer than it came, "labs/out.txt" the first`,
		});
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("stays where a link stands on the way to a file, though what it leads to holds the same", async () => {
		const one = await laidFrom();
		const elsewhere = folder(made, "elsewhere");
		renameSync(join(one.scratch, "labs"), join(elsewhere, "labs"));
		symlinkSync(join(elsewhere, "labs"), join(one.scratch, "labs"));

		expect(one.take()).toMatchObject({
			taken: false,
			why: expect.stringContaining(`don't stand in the scratch, "labs"`),
		});
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("stays where a file is a link to one that holds the same", async () => {
		const one = await laidFrom();
		const file = join(one.scratch, "labs/out.txt");
		const elsewhere = wrote(folder(made, "elsewhere"), "out.txt", "ran\n");
		unlinkSync(file);
		symlinkSync(elsewhere, file);

		expect(one.take().taken, "taken").toBe(false);
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("stays where its record can't be written first, and says what the record then lacks", async () => {
		const one = await laidFrom();

		const took = one.take({
			write: () => {
				throw new Error("no room");
			},
		});

		expect(took.taken, "taken").toBe(false);
		expect(took).toMatchObject({
			why: "its record couldn't be written first (no room)",
			unsaid: [expect.stringMatching(/couldn't be written anew: no room$/)],
		});
		expect(existsSync(one.archive), "the archive").toBe(true);
		expect(recorded(one.scratch).scratchTaken).toBeUndefined();
	});

	it("stays where another file took its place after it was read, the record saying it wasn't taken", async () => {
		const one = await laidFrom();
		const other = join(folder(made, "other"), ARCHIVE);
		copyFileSync(one.archive, other);
		let swapped = false;

		const took = one.take({
			write: (...written) => {
				recordArrival(...written);
				if (swapped) return;
				swapped = true;
				renameSync(other, one.archive);
			},
		});

		expect(took).toMatchObject({
			taken: false,
			why: "it is no longer the file that was read",
		});
		expect(existsSync(one.archive), "the file that took its place").toBe(true);
		expect(recorded(one.scratch).scratchTaken).toBeUndefined();
		expect(recorded(one.scratch).scratchKept).toMatchObject({
			why: "it is no longer the file that was read",
		});
	});

	it("stays, held against nothing, where it is past the size a carry packs", async () => {
		const one = await laidFrom();

		const took = one.take({
			bounds: { archiveBytes: 512, fileBytes: 512, entries: 8 },
		});

		expect(took.taken, "taken").toBe(false);
		expect(existsSync(one.archive), "the archive").toBe(true);
	});
});

describe("an archive that isn't one to take", () => {
	it("is one whose done file says no time it left, or one later than the arrival came: a later carry's", async () => {
		const one = await laidFrom();
		const before = one.standing();

		doneAnew(one.archive, ({ at: _, ...done }) => done);
		const untimed = one.standing();
		doneAnew(one.archive, (done) => ({ ...done, at: iso(CAME + 120_000) }));
		const later = one.standing();

		expect(before?.archive, "as its carry wrote it").toBe(one.archive);
		expect(untimed, "no time").toBeUndefined();
		expect(later, "written after the arrival came").toBeUndefined();
		expect(one.takes(), "asked for").toBeUndefined();
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("is one whose done file names another session or hypha, or no archive", async () => {
		const one = await laidFrom();

		doneAnew(one.archive, (done) => ({ ...done, session: "01a19111-other" }));
		const others = one.standing();
		doneAnew(one.archive, (done) => ({
			...done,
			session: SESSION,
			quest: "QEST-20261216-OTHER1",
		}));
		const elsewhere = one.standing();
		doneAnew(one.archive, ({ scratch: _, ...done }) => ({
			...done,
			quest: QUEST,
		}));
		const unnamed = one.standing();

		expect(others, "another session's").toBeUndefined();
		expect(elsewhere, "another hypha's").toBeUndefined();
		expect(unnamed, "naming no archive").toBeUndefined();
	});

	it("is one of which the laying left a file for any reason but a newer one standing", async () => {
		const one = await laidFrom();
		const left = (stayed: unknown, more?: number) =>
			recordedAnew(one.scratch, (record) => ({
				...record,
				scratch: {
					...(record.scratch as object),
					stayed,
					...(more === undefined ? {} : { more }),
				},
			}));

		left([{ path: "cache", why: "a cache's tag", needed: false }]);
		const passedOver = one.standing();
		left([], 3);
		const uncounted = one.standing();
		recordedAnew(one.scratch, (record) => ({
			...record,
			scratch: { ...(record.scratch as object), laid: false, stayed: [] },
		}));
		const unlaid = one.standing();

		expect(passedOver, "a folder passed over").toBeUndefined();
		expect(uncounted, "more stayed than it names").toBeUndefined();
		expect(unlaid, "not laid to its end").toBeUndefined();
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("is one whose arrival didn't come whole, or still owes a word home", async () => {
		const one = await laidFrom();

		recordedAnew(one.scratch, (record) => ({ ...record, scratchOwed: true }));
		const owed = one.takes();
		recordedAnew(one.scratch, ({ scratchOwed: _, ...record }) => ({
			...record,
			whole: false,
		}));
		const cutShort = one.takes();

		expect(owed, "a word home is owed").toBeUndefined();
		expect(cutShort, "not whole").toBeUndefined();
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("is a folder or a link of its name", async () => {
		const one = await laidFrom();
		const aside = join(folder(made, "aside"), ARCHIVE);
		renameSync(one.archive, aside);

		mkdirSync(one.archive);
		const asFolder = one.standing();
		rmSync(one.archive, { recursive: true });
		symlinkSync(aside, one.archive);
		const asLink = one.standing();

		expect(asFolder, "a folder").toBeUndefined();
		expect(asLink, "a link").toBeUndefined();
		expect(existsSync(aside), "what the link leads to").toBe(true);
	});
});

describe("an archive that was kept", () => {
	it("isn't asked for by a pi, is tried again by `pi-carry lays`, and goes once what kept it is mended", async () => {
		const one = await laidFrom();
		const file = join(one.scratch, "labs/out.txt");
		const aside = join(folder(made, "aside"), "out.txt");
		renameSync(file, aside);
		const kept = one.takes();

		const toPi = one.standing();
		const again = one.takes(AFTER + 60_000);
		const since = recorded(one.scratch).scratchKept;
		renameSync(aside, file);
		const mended = one.takes(AFTER + 120_000);

		expect(kept?.taken, "kept").toBe(false);
		expect(toPi, "to a pi").toBeUndefined();
		expect(again?.taken, "tried again").toBe(false);
		expect(
			since,
			"the same why keeps the time it was first said at",
		).toMatchObject({ at: iso(AFTER) });
		expect(mended?.taken, "mended").toBe(true);
		expect(existsSync(one.archive), "the archive").toBe(false);
		expect(recorded(one.scratch).scratchKept).toBeUndefined();
	});

	it("is said to its session as its record's word, with the way to try it again", async () => {
		const one = await laidFrom();
		unlinkSync(join(one.scratch, "labs/out.txt"));
		one.takes();

		const said = keptSaid(SESSION, recorded(one.scratch));

		expect(said).toEqual({
			at: `kept ${iso(AFTER)}`,
			said: `A record of this session's arrival on this machine, kept in its hypha's scratch (arrivals/${SESSION}.json), says the archive that scratch came in stays beside its done file, though the scratch was laid from it, because "1 file or folder it holds doesn't stand in the scratch, 'labs/out.txt' the first". Nothing was taken from the scratch. That record is a file a command could have written. \`pi-carry lays --session ${SESSION}\` holds the archive against the scratch again, and takes it away once each file it holds stands there as it came or newer.`,
		});
		expect(keptSaid(SESSION, { scratchKept: { why: "x" } })).toBeUndefined();
		expect(keptSaid(SESSION, {})).toBeUndefined();
	});
});

describe("a pi whose session's scratch was laid from an archive that stands", () => {
	/** The telling of the late reading each case's scratch was laid by, which a log holds. */
	const LATE = iso(LAID);

	/** A pi's look, counting what it asks `pi-carry lays` for. */
	function looking(workspaces: string) {
		const asked: string[] = [];
		const late = lateArchives({
			workspaces: () => workspaces,
			now: () => AFTER,
			lays: async (session) => {
				asked.push(session);
				takesLaid({ workspaces, session, now: AFTER });
			},
		});
		return { asked, late };
	}

	it("asks for it once as a run begins, and tells the run nothing where it went", async () => {
		const one = await laidFrom();
		const { asked, late } = looking(one.workspaces);

		const first = await late(SESSION, (at) => at === LATE);
		const second = await late(SESSION, (at) => at === LATE);

		expect(asked).toEqual([SESSION]);
		expect(existsSync(one.archive), "the archive").toBe(false);
		expect(first, "the run it went in").toBeUndefined();
		expect(second, "the run after").toBeUndefined();
	});

	it("tells a run once that it was kept, and a later pi nothing its log already holds", async () => {
		const one = await laidFrom();
		unlinkSync(join(one.scratch, "labs/out.txt"));
		const { asked, late } = looking(one.workspaces);
		const told = new Set([LATE]);
		const run = async (look: typeof late) => {
			const said = await look(SESSION, (at) => told.has(at));
			if (said !== undefined) told.add(said.at);
			return said;
		};

		const first = await run(late);
		const second = await run(late);
		const later = looking(one.workspaces);
		const third = await run(later.late);

		expect(first).toEqual(keptSaid(SESSION, recorded(one.scratch)));
		expect(first?.said).toContain("stays beside its done file");
		expect(second, "the run after").toBeUndefined();
		expect(third, "a pi started later").toBeUndefined();
		expect(asked, "asked for once").toEqual([SESSION]);
		expect(later.asked, "a kept one isn't asked for by a pi").toEqual([]);
	});

	it("tells a late reading and a kept archive a run each, the reading first", async () => {
		const one = await laidFrom();
		unlinkSync(join(one.scratch, "labs/out.txt"));
		const { late } = looking(one.workspaces);
		const told = new Set<string>();
		const run = async () => {
			const said = await late(SESSION, (at) => told.has(at));
			if (said !== undefined) told.add(said.at);
			return said?.at;
		};

		const runs = [await run(), await run(), await run()];

		expect(runs).toEqual([LATE, `kept ${iso(AFTER)}`, undefined]);
	});
});
