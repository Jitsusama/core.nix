/**
 * A folder no record speaks for, read and set aside by itself: its
 * newest write, by a walk of the whole folder through no link, that
 * is never whole where it was cut short; which folder may be set
 * aside, and what each reading that fails keeps; the move, undone
 * where something came to stand or was written in the folder as it
 * was made, its note saying it is still to be put back until its
 * readings are made, and said as it is where it can't be undone;
 * and what a pass keeps of what it read and said.
 */

import {
	chmodSync,
	mkdirSync,
	renameSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { noteAt, noteRead } from "../../../../lib/internal/room/lane-aside.ts";
import {
	knownRead,
	knownWritten,
	newestWrite,
	UNWRITTEN_FOR_MS,
	unrecordedAside,
	unrecordedRead,
} from "../../../../lib/internal/room/lane-unrecorded.ts";
import type { LaneRow } from "../../../../lib/internal/room/lanes-listed.ts";
import { folder, lies, removeAll } from "../carry/support/machines.ts";
import { type Room, roomIn, UNTOLD, unrecording } from "./support/pass.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const DAY = 24 * 60 * 60 * 1000;

/** The folder at `path` as a pass lists one no record names a session for. */
const row = (path: string, over: Partial<LaneRow> = {}): LaneRow => ({
	folder: path,
	is: "not known",
	why: "no record on this machine names a session that began in it",
	sessions: [],
	unrecorded: true,
	stands: "no process or session on the mesh",
	bytes: 4096,
	...over,
});

describe("the newest write anywhere in a folder", () => {
	/** A folder holding a file three folders down and a link out of it, each made just now. */
	function written() {
		const top = join(folder(made, "written"), "lane");
		mkdirSync(join(top, "a", "b"), { recursive: true });
		writeFileSync(join(top, "a", "b", "deep.txt"), "deep\n");
		const outside = folder(made, "outside");
		writeFileSync(join(outside, "newer.txt"), "never walked\n");
		symlinkSync(outside, join(top, "a", "out"));
		return { top, deep: join(top, "a", "b", "deep.txt") };
	}

	it("is the latest of when each entry was written or changed, however deep, read whole", async () => {
		const { top } = written();
		const before = Date.now();

		const read = await newestWrite(top, { since: before + DAY });

		expect(read).toMatchObject({ whole: true });
		expect("at" in read && read.at).toBeGreaterThanOrEqual(before - 2000);
		// A file's time is kept finer than the clock is read here.
		expect("at" in read && read.at).toBeLessThan(Date.now() + 2000);
	});

	it("counts a file whose own time is old as written when it was moved in", async () => {
		const { top, deep } = written();
		const old = new Date(Date.now() - 30 * DAY);
		utimesSync(deep, old, old);
		const before = Date.now();
		renameSync(deep, join(top, "moved.txt"));

		const read = await newestWrite(top, { since: before + DAY });

		expect("at" in read && read.at).toBeGreaterThanOrEqual(before - 2000);
	});

	it("finds a write to one file deep in it, later than everything else it holds", async () => {
		const { top, deep } = written();
		const ahead = Date.now() + 2 * DAY;
		utimesSync(deep, new Date(ahead), new Date(ahead));

		const read = await newestWrite(top, { since: Date.now() + DAY });

		expect(read).toEqual({ at: ahead, whole: false });
	});

	it("counts an entry as written when it was last changed, though its own time says long ago", async () => {
		const { top, deep } = written();
		const old = new Date(Date.now() - 30 * DAY);
		const before = Date.now();
		for (const entry of [deep, join(top, "a", "b"), join(top, "a"), top]) {
			utimesSync(entry, old, old);
		}

		const read = await newestWrite(top, { since: before - DAY });

		expect(read).toMatchObject({ whole: false });
		expect("at" in read && read.at).toBeGreaterThanOrEqual(before - 2000);
	});

	it("reads a folder the sweep just moved by when it was last written, which the move didn't change", async () => {
		const top = join(folder(made, "moved"), "lane");
		mkdirSync(top);
		const old = Date.now() - 30 * DAY;
		utimesSync(top, new Date(old), new Date(old));
		const since = Date.now() - DAY;

		const asMoved = await newestWrite(top, { since, moved: true });
		const asFound = await newestWrite(top, { since });

		expect(asMoved).toEqual({ at: old, whole: true });
		expect(asFound).toMatchObject({ whole: false });
	});

	it.skipIf(process.getuid?.() === 0)(
		"is not read where a folder in it can't be listed",
		async () => {
			const { top } = written();
			const shut = join(top, "a", "b");
			chmodSync(shut, 0o000);

			const read = await newestWrite(top, { since: Date.now() + DAY });
			chmodSync(shut, 0o755);

			expect("unread" in read && read.unread).toMatch(
				/^its newest write couldn't be read \(.*EACCES/,
			);
		},
	);

	it("follows no link out of the folder", async () => {
		const { top } = written();
		const ahead = new Date(Date.now() + 30 * DAY);
		utimesSync(join(top, "a", "out", "newer.txt"), ahead, ahead);

		const read = await newestWrite(top, { since: Date.now() + DAY });

		expect(read).toMatchObject({ whole: true });
		expect("at" in read && read.at).toBeLessThan(Date.now() + 2000);
	});

	it("stops at the first write after the time asked since, and says the walk wasn't whole", async () => {
		const { top } = written();

		const read = await newestWrite(top, { since: Date.now() - DAY });

		expect(read).toMatchObject({ whole: false });
	});

	it("is not read where the walk runs past its time", async () => {
		const { top } = written();
		let clock = 0;
		const now = () => {
			clock += 1000;
			return clock;
		};

		const read = await newestWrite(top, {
			since: Date.now() + DAY,
			now,
			withinMs: 1500,
		});

		expect(read).toEqual({
			unread:
				"its newest write wasn't read within the 0 minutes a pass walks one folder for",
			slow: true,
		});
	});

	it("is not read where the folder is gone", async () => {
		const read = await newestWrite(join(folder(made, "none"), "gone"), {
			since: Date.now() + DAY,
		});

		expect("unread" in read && read.unread).toMatch(
			/^its newest write couldn't be read \(/,
		);
	});
});

describe("whether a folder no record speaks for may be set aside", () => {
	const NOW = Date.parse("2026-12-18T12:00:00Z");

	it("may be once every reading holds, with why", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW);

		const read = await unrecordedRead(unrecorded, row(at.nobodys));

		expect(read).toEqual({
			due: true,
			newest: NOW - 8 * DAY,
			why: "no record on this machine speaks for it (no record on this machine names a session that began in it), nothing was written in it since 2026-12-10T12:00:00.000Z, over 7 days, and nothing stands in it",
		});
	});

	it.each([
		["a record speaks for", { unrecorded: undefined }],
		["the records say is a living session's", { is: "lives" as const }],
		["the records say is an ended session's", { is: "ended" as const }],
	])("may not where it is one %s", async (_, over) => {
		const at = roomIn(made);
		const { unrecorded, walked } = unrecording(at, NOW);
		const { unrecorded: _mark, ...unmarked } = row(at.nobodys);
		const lane = "unrecorded" in over ? unmarked : row(at.nobodys, over);

		const read = await unrecordedRead(unrecorded, lane);

		expect(read).toEqual({ due: false, why: "a record speaks for it" });
		expect(walked).toEqual([]);
	});

	/** A room with one more thing under its trees, which `lay` makes. */
	function roomWith(lay: (at: Room) => string) {
		const at = roomIn(made);
		return { at, path: lay(at) };
	}

	it.each([
		[
			"a link to a folder",
			(at: Room) => {
				const link = join(at.trees, "abc123-1204223131-00000001");
				symlinkSync(at.nobodys, link);
				return link;
			},
		],
		["a folder of no session's shape", (at: Room) => at.other],
		[
			"a folder under another folder of the trees",
			(at: Room) => {
				const inner = join(at.nobodys, "abc123-1204223131-00000002");
				mkdirSync(inner);
				return inner;
			},
		],
		[
			"a file",
			(at: Room) => {
				const file = join(at.trees, "abc123-1204223131-00000003");
				writeFileSync(file, "no folder\n");
				return file;
			},
		],
	])("may not where it is %s", async (_, lay) => {
		const { at, path } = roomWith(lay);
		const { unrecorded } = unrecording(at, NOW);

		const read = await unrecordedRead(unrecorded, row(path));

		expect(read).toEqual({
			due: false,
			why: "it is no real folder of this account's right under the room's trees at that path",
		});
		expect(
			await unrecordedAside(unrecorded, row(path), {
				due: true,
				newest: NOW - 8 * DAY,
				why: "as a pass read",
			}),
		).toMatchObject({ kind: "stays" });
		expect(lies(path)).toBe("there");
	});

	it("may not where a link leads to the room's trees, since who stands where is read by the disk's own paths", async () => {
		const at = roomIn(made);
		const linked = join(at.state, "trees-by-a-link");
		symlinkSync(at.trees, linked);
		const { unrecorded } = unrecording(at, NOW, { trees: linked });
		const lane = row(join(linked, basename(at.nobodys)));

		expect(await unrecordedRead(unrecorded, lane)).toEqual({
			due: false,
			why: "it is no real folder of this account's right under the room's trees at that path",
		});
		expect(
			await unrecordedAside(unrecorded, lane, {
				due: true,
				newest: NOW - 8 * DAY,
				why: "as a pass read",
			}),
		).toMatchObject({ kind: "stays" });
		expect(lies(at.nobodys)).toBe("there");
	});

	it("may not while its newest write is seven days old to the millisecond, and may the moment after", async () => {
		const at = roomIn(made);
		const on = unrecording(at, NOW, {
			newest: async () => ({ at: NOW - UNWRITTEN_FOR_MS, whole: true }),
		});
		const past = unrecording(at, NOW, {
			newest: async () => ({ at: NOW - UNWRITTEN_FOR_MS - 1, whole: true }),
		});

		expect(await unrecordedRead(on.unrecorded, row(at.nobodys))).toMatchObject({
			due: false,
			newest: NOW - UNWRITTEN_FOR_MS,
		});
		expect(
			await unrecordedRead(past.unrecorded, row(at.nobodys)),
		).toMatchObject({ due: true });
	});

	it("may not where a write is dated after now", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW, {
			newest: async () => ({ at: NOW + 30 * DAY, whole: false }),
		});

		expect(await unrecordedRead(unrecorded, row(at.nobodys))).toMatchObject({
			due: false,
		});
	});

	it("is walked again where a pass before read a write dated after now, which is no reading to rest on", async () => {
		const at = roomIn(made);
		const { unrecorded, walked } = unrecording(at, NOW);

		const read = await unrecordedRead(unrecorded, row(at.nobodys), {
			newest: new Date(NOW + 30 * DAY).toISOString(),
		});

		expect(walked).toEqual([at.nobodys]);
		expect(read).toMatchObject({ due: true });
	});

	it("may not by a walk that stopped before its end, though it found nothing newer", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW, {
			newest: async () => ({ at: NOW - 30 * DAY, whole: false }),
		});

		expect(await unrecordedRead(unrecorded, row(at.nobodys))).toEqual({
			due: false,
			why: "the walk for its newest write stopped before its end",
			newest: NOW - 30 * DAY,
		});
	});

	it("may not by a newest write that reads as no time at all", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW, {
			newest: async () => ({ at: Number.NaN, whole: true }),
		});

		expect(await unrecordedRead(unrecorded, row(at.nobodys))).toMatchObject({
			due: false,
		});
	});

	it("is walked once a day where a walk ran past its time", async () => {
		const at = roomIn(made);
		const slow = unrecording(at, NOW, {
			newest: async () => ({ unread: "it ran past its time", slow: true }),
		});
		const lane = row(at.nobodys);

		const first = await unrecordedRead(slow.unrecorded, lane);
		const again = unrecording(at, NOW + 60_000);
		const sameDay = await unrecordedRead(again.unrecorded, lane, {
			slowOn: "2026-12-18",
		});
		const nextDay = unrecording(at, NOW + DAY);
		const after = await unrecordedRead(nextDay.unrecorded, lane, {
			slowOn: "2026-12-18",
		});

		expect(first).toEqual({
			due: false,
			why: "it ran past its time",
			slow: true,
		});
		expect(sameDay).toMatchObject({ due: false, slow: true });
		expect(again.walked).toEqual([]);
		expect(after).toMatchObject({ due: true });
	});

	it("asks who stands in it, and then the node, only after the walk, which takes a while", async () => {
		const at = roomIn(made);
		const order: string[] = [];
		const { unrecorded } = unrecording(at, NOW, {
			newest: async () => {
				order.push("walked");
				return { at: NOW - 8 * DAY, whole: true };
			},
			standsIn: async () => {
				order.push("asked");
				return undefined;
			},
			nodeSpeaks: async () => {
				order.push("node");
				return undefined;
			},
		});

		await unrecordedRead(unrecorded, row(at.nobodys));

		expect(order).toEqual(["walked", "asked", "node"]);
	});

	it("may not where the node, asked of the folder itself, speaks for a session of it", async () => {
		const at = roomIn(made);
		const asked: string[] = [];
		const { unrecorded } = unrecording(at, NOW, {
			nodeSpeaks: async (path) => {
				asked.push(path);
				return `the node says session ${UNTOLD}, whose id ends as its name does, was carried to another machine`;
			},
		});

		const read = await unrecordedRead(unrecorded, row(at.nobodys));

		expect(asked).toEqual([at.nobodys]);
		expect(read).toEqual({
			due: false,
			why: `the node says session ${UNTOLD}, whose id ends as its name does, was carried to another machine`,
			newest: NOW - 8 * DAY,
		});
	});

	it("may not where the node can't be asked of the sessions that may be its own", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW, {
			nodeSpeaks: async () => {
				throw new Error("no node's socket stands on this machine");
			},
		});

		expect(await unrecordedRead(unrecorded, row(at.nobodys))).toEqual({
			due: false,
			why: "the node wasn't read of the sessions that may be its own (no node's socket stands on this machine)",
			newest: NOW - 8 * DAY,
		});
	});
});

describe("a folder no record speaks for, set aside", () => {
	const NOW = Date.parse("2026-12-18T12:00:00Z");
	const due = { due: true as const, newest: NOW - 8 * DAY, why: "as read" };

	it("names in its note the session its records name, the one it is named for first", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW);
		const other = "01a24551-25de-7528-af05-ab00eba482f1";
		const sessions = [other, UNTOLD].map((id) => ({
			id,
			is: "unknown" as const,
			by: "the node says nothing of it, and no hypha's record here names it",
			unrecorded: true as const,
		}));

		const went = await unrecordedAside(
			unrecorded,
			row(at.unknown, { sessions }),
			due,
		);

		expect(went).toMatchObject({ kind: "aside", said: true, why: "as read" });
		expect(
			noteRead(noteAt(unrecorded.place, basename(at.unknown))),
		).toMatchObject({
			session: UNTOLD,
			whose: `${other} unknown (the node says nothing of it, and no hypha's record here names it); ${UNTOLD} unknown (the node says nothing of it, and no hypha's record here names it)`,
			unrecorded: true,
		});
	});

	it.each([
		["where it stood", (at: Room) => at.nobodys],
		[
			"where it lies",
			(at: Room) =>
				join(at.trees, ".pi-work", ".lanes-aside", basename(at.nobodys)),
		],
	])(
		"is put back whole where something came to stand %s as it was moved",
		async (_, where) => {
			const at = roomIn(made);
			const asked: string[] = [];
			const { unrecorded, journey } = unrecording(at, NOW, {
				standsIn: async (path) => {
					asked.push(path);
					return path === where(at) ? "a session began in it" : undefined;
				},
			});

			const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

			expect(went).toEqual({ kind: "stays", why: "a session began in it" });
			expect(asked).toContain(where(at));
			expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
			expect(lies(noteAt(unrecorded.place, basename(at.nobodys)))).toBe("gone");
			expect(journey).toEqual([]);
		},
	);

	it("is walked again once it is moved, where it lies, and is put back where something was written in it since the first walk", async () => {
		const at = roomIn(made);
		const walks: [string, boolean | undefined][] = [];
		const { unrecorded, journey } = unrecording(at, NOW, {
			newest: async (path, _since, moved) => {
				walks.push([path, moved]);
				return { at: NOW - DAY, whole: false };
			},
		});

		const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

		expect(walks).toEqual([
			[join(unrecorded.place, basename(at.nobodys)), true],
		]);
		expect(went).toEqual({
			kind: "stays",
			why: "something was written in it on 2026-12-17T12:00:00.000Z, as a walk made once it was moved read",
		});
		expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
		expect(lies(noteAt(unrecorded.place, basename(at.nobodys)))).toBe("gone");
		expect(journey).toEqual([]);
	});

	it.each([
		[
			"can't be read",
			async () => ({ unread: "its newest write couldn't be read (EACCES)" }),
			"once it was moved, its newest write couldn't be read (EACCES)",
		],
		[
			"throws",
			async () => {
				throw new Error("EIO");
			},
			"once it was moved, its newest write couldn't be read (EIO)",
		],
		[
			"stops before its end",
			async () => ({ at: NOW - 30 * DAY, whole: false }),
			"something was written in it on 2026-11-18T12:00:00.000Z, as a walk made once it was moved read",
		],
	])(
		"is put back where the walk made once it is moved %s",
		async (_, newest, why) => {
			const at = roomIn(made);
			const { unrecorded } = unrecording(at, NOW, { newest });

			const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

			expect(went).toEqual({ kind: "stays", why });
			expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
		},
	);

	it("says in its note that it is still to be put back until the readings made once it is moved are, and no longer once they are", async () => {
		const at = roomIn(made);
		const note = () => noteRead(noteAt(unrecorded.place, basename(at.nobodys)));
		const owed: (string | undefined)[] = [];
		const { unrecorded } = unrecording(at, NOW, {
			newest: async () => {
				owed.push(note()?.owed);
				return { at: NOW - 8 * DAY, whole: true };
			},
			standsIn: async () => {
				owed.push(note()?.owed);
				return undefined;
			},
		});

		const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

		const unfinished =
			"the readings a pass makes once it is moved, of its writes and of who stands in it, weren't finished";
		expect(went).toMatchObject({ kind: "aside", said: true });
		expect(owed).toEqual([unfinished, unfinished, unfinished]);
		expect(note()).toMatchObject({ stood: at.nobodys, unrecorded: true });
		expect(note()?.owed).toBeUndefined();
	});

	it("lies aside, said as set aside with why it was to be put back, where a folder had come to lie at its name", async () => {
		const at = roomIn(made);
		const { unrecorded, journey } = unrecording(at, NOW, {
			standsIn: async (path) => {
				if (path !== at.nobodys) return undefined;
				mkdirSync(at.nobodys);
				return "a session began in it";
			},
		});
		const set = join(unrecorded.place, basename(at.nobodys));

		const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

		const since = `it couldn't be moved back to ${at.nobodys} (something lies at its name now), so it stays whole at ${set} with its note`;
		expect(went).toEqual({
			kind: "aside",
			at: set,
			note: noteAt(unrecorded.place, basename(at.nobodys)),
			why: "as read",
			said: true,
			unput: { why: "a session began in it", since },
		});
		expect(lies(join(set, "notes.md"))).toBe("there");
		expect(
			noteRead(noteAt(unrecorded.place, basename(at.nobodys))),
		).toMatchObject({
			stood: at.nobodys,
			unrecorded: true,
			owed: "a session began in it",
		});
		expect(journey).toEqual([
			`The folder ${at.nobodys} on kestrel is moved aside whole to ${set}, on the same disk, with a note beside it at ${noteAt(unrecorded.place, basename(at.nobodys))} of where it stood: as read. It was to be put back (a session began in it) and couldn't be (${since}), so it lies there. Nothing of it is captured in this record. Each pass of the sweep tries to put it back, and it never goes while it is to be. A living session asks for ${basename(at.nobodys)}.`,
		]);
	});

	it("is put back where the reading of who stands in it fails once it is moved", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW, {
			standsIn: async () => {
				throw new Error("a roster wouldn't read");
			},
		});

		const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

		expect(went).toMatchObject({ kind: "stays" });
		expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
	});

	it("is put back where its hypha's Journey throws", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW, {
			journal: () => {
				throw new Error("EROFS");
			},
		});

		const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

		expect(went).toEqual({ kind: "stays", why: "EROFS" });
		expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
	});

	it("stays where something lies already where it would be set aside", async () => {
		const at = roomIn(made);
		const { unrecorded } = unrecording(at, NOW);
		mkdirSync(join(unrecorded.place, basename(at.nobodys)), {
			recursive: true,
		});

		const went = await unrecordedAside(unrecorded, row(at.nobodys), due);

		expect(went).toMatchObject({ kind: "stays" });
		expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
	});
});

describe("what a pass keeps of the folders no record speaks for", () => {
	it("reads back what was written, and nothing of an entry that is no time", () => {
		const path = join(folder(made, "known"), "known.json");
		const known = new Map([
			["/room/trees/a", { newest: "2026-12-10T12:00:00.000Z" }],
			["/room/trees/b", { said: "2026-12-18T12:00:00.000Z", slowOn: "x" }],
		]);

		expect(knownWritten(path, known)).toBeUndefined();
		expect(knownRead(path)).toEqual(known);
		writeFileSync(
			path,
			JSON.stringify({ "/room/trees/a": { said: "soon", newest: 7 }, b: 4 }),
		);
		expect(knownRead(path)).toEqual(new Map([["/room/trees/a", {}]]));
	});

	it("reads nothing as said before where no file is there or it doesn't read", () => {
		const path = join(folder(made, "known"), "known.json");

		expect(knownRead(path)).toEqual(new Map());
		writeFileSync(path, "{ half a file");
		expect(knownRead(path)).toEqual(new Map());
		writeFileSync(path, "[]");
		expect(knownRead(path)).toEqual(new Map());
	});

	it("removes the file where it can't be written, so no saying of a pass before stands in it", () => {
		const dir = folder(made, "known");
		const path = join(dir, "known.json");
		writeFileSync(
			path,
			JSON.stringify({ "/room/trees/a": { said: "2026-12-18T12:00:00.000Z" } }),
		);
		expect(knownRead(path).size).toBe(1);
		// Nothing can be staged beside it, and it can still be removed.
		writeFileSync(join(dir, ".writing"), "no folder to stage a write in\n");

		const unkept = knownWritten(path, new Map());

		expect(unkept).toMatch(
			/^what this pass read and said of the folders no record speaks for couldn't be kept in \S+known\.json \(.+\), so a pass after this one says each anew before any is set aside$/,
		);
		expect(lies(path)).toBe("gone");
	});

	it("says so where it can neither be written nor removed", () => {
		const path = join(folder(made, "known"), "known.json");
		mkdirSync(path);

		expect(knownWritten(path, new Map())).toMatch(
			/^what this pass read and said of the folders no record speaks for couldn't be kept in \S+ \(.+\), nor could that file be removed \(.+\), so what a pass before this one said still stands in it, and a folder it said may be set aside without being said anew$/,
		);
	});
});
