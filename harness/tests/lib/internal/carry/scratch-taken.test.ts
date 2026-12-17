/**
 * The archive a carried scratch came in, once the scratch is laid
 * from it: it stayed beside its done file for good, so the scratch
 * stood twice on the machine it landed on. It is taken away only
 * once each file it holds is found standing in the scratch, its
 * record written first, and kept, said why, at any doubt.
 */

import {
	appendFileSync,
	copyFileSync,
	existsSync,
	linkSync,
	mkdirSync,
	readFileSync,
	realpathSync,
	renameSync,
	rmSync,
	statSync,
	symlinkSync,
	truncateSync,
	unlinkSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { recordArrival } from "../../../../lib/internal/carry/arrival-record.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { BOUNDS, WHY } from "../../../../lib/internal/carry/scratch-goes.ts";
import {
	takeLaid,
	takenBefore,
} from "../../../../lib/internal/carry/scratch-taken.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	AFTER,
	ARCHIVE,
	CAME,
	doneAnew,
	EARLIER,
	iso,
	LATER,
	laidWith,
	recorded,
	recordedAnew,
	WRITTEN,
} from "./support/laid-from.ts";
import { folder, removeAll } from "./support/machines.ts";
import { writtenAt, wrote } from "./support/scratch-archive.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A session whose scratch was laid from its archive, in this file's folders. */
const laidFrom = laidWith(made);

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

	it("is held again and taken where it stands again after it went, as one a share brought anew does", async () => {
		const one = await laidFrom();
		const aside = join(folder(made, "aside"), ARCHIVE);
		copyFileSync(one.archive, aside);
		one.take();

		renameSync(aside, one.archive);
		const stands = one.standing();
		const again = one.takes(AFTER + 60_000);

		expect(stands?.archive, "to a pi").toBe(one.archive);
		expect(again?.taken, "taken again").toBe(true);
		expect(existsSync(one.archive), "the archive").toBe(false);
		expect(recorded(one.scratch).scratchTaken).toMatchObject({
			sha256: one.sha256,
			at: iso(AFTER + 60_000),
		});
	});

	it("keeps what its record says of an earlier taking where one that stands again is kept", async () => {
		const one = await laidFrom();
		const aside = join(folder(made, "aside"), ARCHIVE);
		copyFileSync(one.archive, aside);
		one.take();
		unlinkSync(join(one.scratch, "labs/out.txt"));

		renameSync(aside, one.archive);
		const again = one.takes(AFTER + 60_000);

		expect(again?.taken, "taken again").toBe(false);
		expect(existsSync(one.archive), "the archive").toBe(true);
		expect(recorded(one.scratch)).toMatchObject({
			scratchTaken: { sha256: one.sha256, at: iso(AFTER) },
			scratchKept: { at: iso(AFTER + 60_000) },
		});
	});

	it("is taken where a file stood newer in the scratch than the one that came, the record naming it", async () => {
		const one = await laidFrom({ "notes/plan.md": "as it left\n" }, (scratch) =>
			writtenAt(wrote(scratch, "notes/plan.md", "written here since\n"), LATER),
		);

		const took = one.take();

		expect(took?.taken, "taken").toBe(true);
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

		expect(one.take()?.taken, "taken").toBe(true);
		expect(recorded(one.scratch)).toMatchObject({
			scratchArchive: { newer: ["labs/out.txt"] },
		});
	});

	// The laying calls a file newer that was written later, to the
	// millisecond, than the second its entry names: the taking judges
	// by the same, or a file the record names newer would keep it.
	it("is taken where a file that differs was written half a second after the one that came, and stays where it was written in that very second", async () => {
		const later = await laidFrom({ "notes/plan.md": "first\n" });
		const plan = join(later.scratch, "notes/plan.md");
		writtenAt(wrote(later.scratch, "notes/plan.md", "second\n"), WRITTEN + 0.5);
		const same = await laidFrom({ "notes/plan.md": "first\n" });
		writtenAt(wrote(same.scratch, "notes/plan.md", "second\n"), WRITTEN);

		const took = later.take();
		const kept = same.take();

		expect(statSync(plan).mtimeMs, "half a second on").toBe(
			WRITTEN * 1000 + 500,
		);
		expect(took?.taken, "written later").toBe(true);
		expect(recorded(later.scratch)).toMatchObject({
			scratchArchive: { newer: ["notes/plan.md"] },
		});
		expect(kept).toMatchObject({
			taken: false,
			why: `1 file it holds stands there changed and no newer than it came, "notes/plan.md" the first`,
		});
		expect(existsSync(same.archive), "the archive kept").toBe(true);
	});

	it("flushes each file that stands, each folder from it up to the scratch's top, and the record, before it goes", async () => {
		const one = await laidFrom({ "notes/deep/plan.md": "first\n" });
		const top = realpathSync(one.scratch);
		const files: number[] = [];
		const folders: string[] = [];
		const durable: unknown[] = [];
		const stood: boolean[] = [];

		const took = one.take({
			flush: {
				file: (fd) => files.push(fd),
				folder: (path) => folders.push(path),
			},
			write: (...written) => {
				durable.push(written[3]);
				stood.push(existsSync(one.archive));
				recordArrival(...written);
			},
		});

		expect(took?.taken, "taken").toBe(true);
		expect(files, "a flush for each file").toHaveLength(2);
		expect([...folders].sort()).toEqual(
			[top, `${top}/labs`, `${top}/notes`, `${top}/notes/deep`].sort(),
		);
		expect(durable, "the record of the taking, flushed").toEqual([true]);
		expect(stood, "the archive while its record is written").toEqual([true]);
	});

	// Two pis of one session may each ask `pi-carry lays`: the second
	// finds the archive gone under it, by a record of the same sum.
	it("reads as taken where another asking took it once this one's record was written, and the record keeps the taking", async () => {
		const one = await laidFrom();

		const took = one.take({
			write: (...written) => {
				recordArrival(...written);
				unlinkSync(one.archive);
			},
		});

		expect(took).toMatchObject({ taken: true, unsaid: [] });
		expect(recorded(one.scratch)).toMatchObject({
			scratchTaken: { sha256: one.sha256 },
		});
		expect(recorded(one.scratch).scratchKept).toBeUndefined();
	});

	it("is nothing to take, the record left as it is, where it went between the look and the holding", async () => {
		const one = await laidFrom();
		const stands = one.standing();
		if (stands === undefined) throw new Error("no archive stands");
		const before = recorded(one.scratch);
		unlinkSync(one.archive);

		const took = takeLaid(stands, SESSION, { now: AFTER });

		expect(took).toBeUndefined();
		expect(recorded(one.scratch)).toEqual(before);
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

	it("stays where a folder it holds is gone with the file in it, both counted", async () => {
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

	// Names that differ only in case are one file on a disk that folds
	// it: the second would read as standing newer, and the archive go
	// with the only copy of it. Two names of one file stand in for it.
	it("stays where two files it holds stand as one file, though that one is newer than both", async () => {
		const one = await laidFrom({ "notes/plan.md": "first\n" });
		const plan = join(one.scratch, "notes/plan.md");
		unlinkSync(plan);
		linkSync(join(one.scratch, "labs/out.txt"), plan);
		writtenAt(plan, LATER);

		const took = one.take();

		expect(took).toMatchObject({
			taken: false,
			why: `1 file it holds stands there as one file with another it holds, "notes/plan.md" the first`,
		});
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("stays where it holds other bytes than its done file gives it, or bytes after its end that aren't nothing", async () => {
		const sized = await laidFrom();
		appendFileSync(sized.archive, Buffer.alloc(512, 1));
		const unsized = await laidFrom();
		doneAnew(unsized.archive, ({ sizes: _, ...done }) => done);
		appendFileSync(unsized.archive, Buffer.alloc(512, 1));

		const bySize = sized.take();
		const byEnd = unsized.take();

		expect(bySize).toMatchObject({
			taken: false,
			why: `it holds ${sized.bytes + 512} bytes where its done file says ${sized.bytes}`,
		});
		expect(byEnd).toMatchObject({
			taken: false,
			why: "bytes follow its end that are no archive's",
		});
		expect(existsSync(sized.archive), "the one of another size").toBe(true);
		expect(existsSync(unsized.archive), "the one that goes on").toBe(true);
	});

	it("stays where it is cut short inside a file, or holds more entries than a carry packs", async () => {
		const cut = await laidFrom({ "notes/plan.md": "first\n" });
		doneAnew(cut.archive, ({ sizes: _, ...done }) => done);
		truncateSync(cut.archive, cut.bytes - 3 * 512);
		const many = await laidFrom({ "notes/plan.md": "first\n" });

		const short = cut.take();
		const past = many.take({ bounds: { ...BOUNDS, entries: 1 } });

		expect(short).toMatchObject({ taken: false, why: "it ends inside a file" });
		expect(past).toMatchObject({
			taken: false,
			why: "entry 2 of it can't be read as one a carry packs",
		});
		expect(existsSync(cut.archive), "the one cut short").toBe(true);
		expect(existsSync(many.archive), "the one past the bound").toBe(true);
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

		expect(one.take()?.taken, "taken").toBe(false);
		expect(existsSync(one.archive), "the archive").toBe(true);
	});

	it("stays where its record can't be written first, and says what the record then lacks", async () => {
		const one = await laidFrom();

		const took = one.take({
			write: () => {
				throw new Error("no room");
			},
		});

		expect(took?.taken, "taken").toBe(false);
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

		const bounds = { archiveBytes: 512, fileBytes: 512, entries: 8 };

		const took = one.take({ bounds });

		expect(took).toMatchObject({
			taken: false,
			why: `it is ${WHY.pastBytes(bounds)}`,
		});
		expect(existsSync(one.archive), "the archive").toBe(true);
	});
});

// The record, the done file and the archive lie where a fenced
// command of the hypha can write, and its handover folder is a name
// it can swap for a link to another hypha's.
describe("an archive reached through a link", () => {
	/** The handover folder of `one` moved aside, a link to it left in its place. */
	function linked(one: { archive: string }) {
		const dir = dirname(one.archive);
		const aside = join(folder(made, "aside"), "kestrel");
		renameSync(dir, aside);
		symlinkSync(aside, dir);
		return join(aside, ARCHIVE);
	}

	it("doesn't stand to a pi, and is left by a taking begun before its folder became a link", async () => {
		const one = await laidFrom();
		const stands = one.standing();
		if (stands === undefined) throw new Error("no archive stands");
		const before = recorded(one.scratch);

		const elsewhere = linked(one);
		const took = takeLaid(stands, SESSION, { now: AFTER });

		expect(one.standing(true), "to a pi").toBeUndefined();
		expect(took, "a taking begun before").toBeUndefined();
		expect(existsSync(elsewhere), "what the link leads to").toBe(true);
		expect(recorded(one.scratch)).toEqual(before);
	});

	it("is left where its folder becomes a link once it was held and its record written, the archive it leads to untouched", async () => {
		const one = await laidFrom();
		let elsewhere: string | undefined;

		const took = one.take({
			write: (...written) => {
				recordArrival(...written);
				elsewhere ??= linked(one);
			},
		});

		expect(took).toMatchObject({
			taken: false,
			why: expect.stringMatching(/^it couldn't be taken away \(.* is a link/),
		});
		expect(
			elsewhere !== undefined && existsSync(elsewhere),
			"the file the link led to stands",
		).toBe(true);
		expect(recorded(one.scratch).scratchTaken).toBeUndefined();
	});
});

describe("an arrival of the same carry asked again once its archive was taken", () => {
	/** The done file beside `archive`, and the folder it lies in. */
	function carried(archive: string) {
		const from = dirname(archive);
		const handover = readHandover(doneFileOf(from, SESSION));
		if (handover === undefined) throw new Error("no done file reads");
		return { handover, from };
	}

	it("reads from its record that the scratch was laid whole and the archive then taken, to say again and carry on", async () => {
		const one = await laidFrom({ "notes/plan.md": "first\n" });
		const { handover, from } = carried(one.archive);
		const standing = takenBefore(handover, from);
		one.take();

		const before = takenBefore(handover, from);

		const archive = { file: ARCHIVE, bytes: one.bytes, sha256: one.sha256 };
		expect(standing, "while the archive stands").toBeUndefined();
		expect(before).toEqual({
			laid: expect.objectContaining({ laid: true, files: 2, stayed: [] }),
			taken: {
				scratchArchive: { ...archive, at: iso(AFTER), newer: [] },
				scratchTaken: { ...archive, at: iso(AFTER) },
			},
		});
	});

	it("awaits the archive of a carry that left after that arrival came, of another size, or from another machine", async () => {
		const one = await laidFrom();
		const { handover, from } = carried(one.archive);
		one.take();

		const later = { ...handover, at: iso(CAME + 120_000) };
		const larger = { ...handover, sizes: { [ARCHIVE]: one.bytes + 512 } };
		const elsewhere = join(dirname(from), "osprey");

		expect(takenBefore(handover, from), "the same carry").toBeDefined();
		expect(takenBefore(later, from), "a later carry's").toBeUndefined();
		expect(takenBefore(larger, from), "another size").toBeUndefined();
		expect(takenBefore(handover, elsewhere), "another machine").toBeUndefined();
	});

	it("awaits it where the record names no archive held of the sum it names taken, as one something else wrote", async () => {
		const one = await laidFrom();
		const { handover, from } = carried(one.archive);
		one.take();

		recordedAnew(one.scratch, ({ scratchArchive: _, ...record }) => record);
		const unheld = takenBefore(handover, from);
		recordedAnew(one.scratch, (record) => ({
			...record,
			scratchArchive: {
				...(record.scratchTaken as object),
				sha256: "0".repeat(64),
				newer: [],
			},
		}));
		const another = takenBefore(handover, from);

		expect(unheld, "none held").toBeUndefined();
		expect(another, "one of another sum held").toBeUndefined();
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
