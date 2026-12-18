/**
 * A folder no record speaks for that lies aside with a note saying
 * it is still to be put back where it stood, as a pass stopped
 * between the move and its readings leaves one and a putting back
 * that failed does: the next pass puts it back before anything
 * else it does, whatever it can read of the machine, a pass that
 * stands down leaves it, and one that can't be put back, or whose
 * note names another place than its own name under the room's
 * trees, never goes. And one whose readings were made, which
 * nothing is owed, never goes while a folder lies at its name.
 */

import { mkdirSync, readFileSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	asidesRead,
	type LaneNote,
	noteAt,
	noteKept,
	noteRead,
	setAside,
} from "../../../../lib/internal/room/lane-aside.ts";
import { owedBack } from "../../../../lib/internal/room/lane-unrecorded.ts";
import { lanesPass } from "../../../../lib/internal/room/lanes-pass.ts";
import { lies, removeAll } from "../carry/support/machines.ts";
import { came, passOver, type Room, roomIn } from "./support/pass.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const NOW = Date.parse("2026-12-18T12:00:00Z");
const DAY = 24 * 60 * 60 * 1000;
const UNFINISHED = "its readings weren't finished";

/** Where the room's folders are set aside. */
const placeOf = (at: Room) => join(at.trees, ".pi-work", ".lanes-aside");

/** The note of the folder nobody's record names, where it is set aside. */
const noteOf = (at: Room) =>
	noteRead(noteAt(placeOf(at), basename(at.nobodys)));

/**
 * Sets the folder nobody's record names aside as a pass stopped
 * right after the move leaves it: its note saying it is still to be
 * put back, or what `over` says in place of that.
 */
function stopped(at: Room, over: Partial<LaneNote> = {}) {
	const stamp = new Date(NOW).toISOString();
	const set = setAside(at.nobodys, placeOf(at), basename(at.nobodys), {
		stood: at.nobodys,
		machine: "kestrel",
		session: "",
		whose: "no record on this machine names a session that began in it",
		why: "as read",
		movedAt: stamp,
		quietSince: stamp,
		back: "A living session asks for it.",
		unrecorded: true,
		owed: UNFINISHED,
		...over,
	});
	if ("why" in set) throw new Error(set.why);
	return set;
}

/** The row a pass at `now` reads of the folder nobody's record names, set aside. */
function rowOf(at: Room, now: number) {
	const row = asidesRead(placeOf(at), now).find(
		(one) => one.name === basename(at.nobodys),
	);
	if (row === undefined) throw new Error("it doesn't lie aside");
	return row;
}

/** What a pass does with the folders set aside, taking none. */
const asides = (at: Room, went: string[] = []) => ({
	place: placeOf(at),
	goes: async (row: { at: string }) => {
		went.push(row.at);
		return { went: false, came: "kept aside: not asked here" };
	},
});

describe("a folder set aside whose note says it is still to be put back", () => {
	it("is put back whole where it stood, its note gone, and said so with why", () => {
		const at = roomIn(made);
		const set = stopped(at);

		const said = owedBack(
			placeOf(at),
			at.trees,
			rowOf(at, NOW + DAY),
			NOW + DAY,
		);

		expect(said).toBe(
			`put back where it stood at ${at.nobodys}: ${UNFINISHED}`,
		);
		expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
		expect(lies(set.at)).toBe("gone");
		expect(lies(set.note)).toBe("gone");
	});

	it("stays aside, its quiet days begun again, where a folder lies at its name", () => {
		const at = roomIn(made);
		const set = stopped(at, { owed: "a session began in it" });
		mkdirSync(at.nobodys);

		const said = owedBack(
			placeOf(at),
			at.trees,
			rowOf(at, NOW + 40 * DAY),
			NOW + 40 * DAY,
		);

		expect(said).toBe(
			`kept aside: it is to be put back where it stood (a session began in it) and it couldn't be moved back to ${at.nobodys} (something lies at its name now), so it stays whole at ${set.at} with its note, so its quiet days begin again`,
		);
		expect(lies(join(set.at, "notes.md"))).toBe("there");
		expect(noteOf(at)).toMatchObject({
			owed: "a session began in it",
			quietSince: "2027-01-27T12:00:00.000Z",
			countedOn: "2027-01-27",
		});
	});

	it("is moved nowhere, its quiet days begun again, where its note says it stood anywhere but at its own name under the room's trees", () => {
		const at = roomIn(made);
		const elsewhere = join(at.state, "elsewhere", basename(at.nobodys));
		const set = stopped(at, { stood: elsewhere });

		const said = owedBack(
			placeOf(at),
			at.trees,
			rowOf(at, NOW + 40 * DAY),
			NOW + 40 * DAY,
		);

		expect(said).toBe(
			`kept aside: it is to be put back where it stood (${UNFINISHED}) and its note says it stood at ${elsewhere}, which is not its own name under ${at.trees}, so its quiet days begin again`,
		);
		expect(lies(join(set.at, "notes.md"))).toBe("there");
		expect(lies(elsewhere)).toBe("gone");
		expect(lies(at.nobodys)).toBe("gone");
		expect(noteOf(at)).toMatchObject({
			quietSince: "2027-01-27T12:00:00.000Z",
		});
	});

	it("is no folder an ended session left, whatever its note says", () => {
		const at = roomIn(made);
		const set = stopped(at);
		const { unrecorded: _, ...ended } = rowOf(at, NOW).note ?? { owed: "" };
		noteKept(placeOf(at), basename(at.nobodys), ended as LaneNote);

		expect(
			owedBack(placeOf(at), at.trees, rowOf(at, NOW + DAY), NOW + DAY),
		).toBeUndefined();
		expect(lies(set.at)).toBe("there");
		expect(lies(at.nobodys)).toBe("gone");
	});

	it("is no folder whose readings were made, its note saying nothing is owed", () => {
		const at = roomIn(made);
		const set = stopped(at);
		const { owed: _, ...whole } = rowOf(at, NOW).note ?? { owed: "" };
		noteKept(placeOf(at), basename(at.nobodys), whole as LaneNote);

		expect(noteOf(at)?.owed).toBeUndefined();
		expect(
			owedBack(placeOf(at), at.trees, rowOf(at, NOW + DAY), NOW + DAY),
		).toBeUndefined();
		expect(lies(set.at)).toBe("there");
	});

	it("is no folder whose removal had begun", () => {
		const at = roomIn(made);
		const set = stopped(at);
		const going = { ...rowOf(at, NOW + DAY), is: "going" as const };

		expect(owedBack(placeOf(at), at.trees, going, NOW + DAY)).toBeUndefined();
		expect(lies(set.at)).toBe("there");
	});
});

describe("a folder set aside that is still to be put back, at the sweep's pass", () => {
	it("is put back where it stood by the pass after one stopped between its move and its readings, and listed so", async () => {
		const at = roomIn(made);
		const set = stopped(at);
		const went: string[] = [];
		const next = passOver(at, NOW + 40 * DAY);

		await lanesPass({ ...next.ask, asides: asides(at, went) });

		expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
		expect(lies(set.at)).toBe("gone");
		expect(went).toEqual([]);
		expect(readFileSync(next.ask.listAt, "utf8")).toContain(
			`put back where it stood at ${at.nobodys}: ${UNFINISHED}`,
		);
	});

	it("is put back by a pass that can't say who stands where, can't write its list, and may take none", async () => {
		const at = roomIn(made);
		const set = stopped(at);
		const blind = {
			busy: async () => {
				throw new Error("no process could be read");
			},
			most: 0,
			withinMs: -1,
		};
		const next = passOver(at, NOW + 40 * DAY, {}, blind);
		mkdirSync(next.ask.listAt);

		const passed = await lanesPass({ ...next.ask, asides: asides(at) });

		expect(passed.unwritten).toBeDefined();
		expect(lies(join(at.nobodys, "notes.md"))).toBe("there");
		expect(lies(set.at)).toBe("gone");
		expect(lies(set.note)).toBe("gone");
	});

	it("is left where it lies by a pass that stands down, which moves nothing", async () => {
		const at = roomIn(made);
		const set = stopped(at);
		const down = { standsDown: async () => "it was asked only to list" };
		const next = passOver(at, NOW + 40 * DAY, {}, down);

		await lanesPass({ ...next.ask, asides: asides(at) });

		expect(lies(join(set.at, "notes.md"))).toBe("there");
		expect(lies(at.nobodys)).toBe("gone");
		expect(noteOf(at)).toMatchObject({ owed: UNFINISHED });
		expect(readFileSync(next.ask.listAt, "utf8")).toContain(
			`kept aside: it is to be put back where it stood (${UNFINISHED}), and this pass moves none (it was asked only to list)`,
		);
	});

	it("never goes at a pass that stood down as it began and no longer does once it comes to the folders set aside", async () => {
		const at = roomIn(made);
		const set = stopped(at);
		const went: string[] = [];
		let asked = 0;
		const lifted = {
			standsDown: async () => {
				asked += 1;
				return asked === 1 ? "the person is on a call" : undefined;
			},
		};
		const next = passOver(at, NOW + 40 * DAY, {}, lifted);

		await lanesPass({ ...next.ask, asides: asides(at, went) });

		expect(asked).toBeGreaterThan(1);
		expect(went).toEqual([]);
		expect(lies(join(set.at, "notes.md"))).toBe("there");
		expect(noteOf(at)).toMatchObject({ owed: UNFINISHED });
	});

	it("is counted and listed as set aside, with why, where it was to be put back and a folder had come to lie at its name, and never goes while it is to be", async () => {
		const at = roomIn(made);
		await lanesPass(passOver(at, NOW).ask);
		// Somebody begins at its name between the move and the asking after it.
		const over = {
			standsIn: async (path: string) => {
				if (path !== at.nobodys || lies(at.nobodys) === "there")
					return undefined;
				mkdirSync(at.nobodys);
				return "a session began in it";
			},
		};
		const moving = passOver(at, NOW + DAY, over);
		const set = join(moving.unrecorded.place, basename(at.nobodys));
		const since = `it couldn't be moved back to ${at.nobodys} (something lies at its name now), so it stays whole at ${set} with its note`;

		const passed = await lanesPass(moving.ask);

		expect(passed).toMatchObject({ unrecordedAsided: 2, unrecordedKept: 0 });
		expect(readFileSync(join(set, "notes.md"), "utf8")).toBe(
			`only in ${basename(at.nobodys)}\n`,
		);
		expect(came(at, at.nobodys)).toBe(
			`set aside whole at ${set}, its note at ${noteAt(moving.unrecorded.place, basename(at.nobodys))}: no record on this machine speaks for it (no record on this machine names a session that began in it), nothing was written in it since 2026-12-11T12:00:00.000Z, over 7 days, and nothing stands in it; it was to be put back (a session began in it) and couldn't be (${since}), so it lies there, each pass tries again, and it never goes while it is to be put back`,
		);
		expect(moving.journey.join("\n")).toContain(
			"It was to be put back (a session began in it) and couldn't be (it couldn't be moved back to",
		);

		const went: string[] = [];
		const later = passOver(at, NOW + 40 * DAY);
		await lanesPass({ ...later.ask, asides: asides(at, went) });

		expect(went).not.toContain(set);
		expect(readFileSync(later.ask.listAt, "utf8")).toContain(
			`kept aside: it is to be put back where it stood (a session began in it) and ${since}, so its quiet days begin again`,
		);
		expect(noteOf(at)).toMatchObject({
			quietSince: "2027-01-27T12:00:00.000Z",
		});

		// Whoever began there is gone, and so is what lay at its name.
		rmSync(at.nobodys, { recursive: true });
		const last = passOver(at, NOW + 41 * DAY);
		await lanesPass({ ...last.ask, asides: asides(at, went) });

		expect(readFileSync(join(at.nobodys, "notes.md"), "utf8")).toBe(
			`only in ${basename(at.nobodys)}\n`,
		);
		expect(lies(set)).toBe("gone");
		expect(went).not.toContain(set);
	});
});

describe("a folder set aside as one no record spoke for, its readings made, at the sweep's pass", () => {
	/** Sets the folder aside with a note that says nothing is owed. */
	function settled(at: Room) {
		const set = stopped(at);
		const { owed: _, ...whole } = rowOf(at, NOW).note ?? { owed: "" };
		noteKept(placeOf(at), basename(at.nobodys), whole as LaneNote);
		return set;
	}

	it("never goes, its quiet days begun again, while a folder lies at its name", async () => {
		const at = roomIn(made);
		const set = settled(at);
		// Somebody began at its name since, and reads that folder as theirs.
		mkdirSync(at.nobodys);
		const went: string[] = [];
		const later = passOver(at, NOW + 40 * DAY);

		await lanesPass({ ...later.ask, asides: asides(at, went) });

		expect(went).toEqual([]);
		expect(lies(set.at)).toBe("there");
		expect(readFileSync(later.ask.listAt, "utf8")).toContain(
			"kept aside: a folder lies where it stood, and whoever made that one may ask for this one back, so its quiet days begin again",
		);
		expect(noteOf(at)).toMatchObject({
			quietSince: "2027-01-27T12:00:00.000Z",
		});
	});

	it("has its quiet days run on, by its note, where no folder lies at its name", async () => {
		const at = roomIn(made);
		settled(at);
		const later = passOver(at, NOW + 40 * DAY);

		await lanesPass({ ...later.ask, asides: asides(at) });

		expect(readFileSync(later.ask.listAt, "utf8")).not.toContain(
			"a folder lies where it stood",
		);
		expect(noteOf(at)).toMatchObject({
			quietSince: new Date(NOW).toISOString(),
		});
	});
});
