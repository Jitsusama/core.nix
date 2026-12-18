/**
 * A lane's folder going once its session's work has ended: only the
 * folder a spawn made for that session, only after a capture of what
 * is only there is written, and never from under a living session or
 * a tree one holds. Whatever keeps it says why in the hypha's Journey,
 * and the line that says it went says where the capture is.
 *
 * And the same going by a caller that has the folder moved aside
 * whole first, as the machine's sweep does: its capture is made from
 * where it was moved to, it is put back whole where anything keeps
 * it, a link swapped in for it among that, and a caller that says a
 * stay itself has nothing written in the Journey.
 *
 * And a folder that holds more than a capture keeps, for a caller
 * that names where such are set aside: moved there whole with a note
 * of where it stood and whose it was, said in the Journey with how it
 * comes back, and put back where anything else keeps it.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	renameSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	laneMadeFor,
	roomLaneFor,
} from "../../../../lib/internal/room/lane.ts";
import { noteAt, noteRead } from "../../../../lib/internal/room/lane-aside.ts";
import { CAPTURE_NOTE } from "../../../../lib/internal/room/lane-capture.ts";
import {
	type LaneGoing,
	laneGoes,
} from "../../../../lib/internal/room/lane-goes.ts";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";
import { exec, folder, lies, removeAll } from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "01a28593-3178-728d-8d7b-8dfb74670931";
const OTHER = "01a28583-3177-7743-834e-8e41d2907047";
const HYPHA = "QEST-20261217-MMPFVF";

/** A room with the lane a spawn made for SESSION, holding a note, its hypha's record, and where lanes are moved aside. */
function room() {
	const layout = { ...ROOM_BEFORE, root: folder(made, "room") };
	const trees = join(layout.root, "trees");
	mkdirSync(trees);
	const lane = roomLaneFor(HYPHA, SESSION, layout);
	mkdirSync(lane);
	writeFileSync(join(lane, "notes.md"), "only here\n");
	const record = join(folder(made, "quests"), HYPHA);
	mkdirSync(record);
	writeFileSync(join(record, "README.md"), "# A hypha\n");
	const aside = join(trees, ".pi-work", ".lanes-ended");
	return { layout, trees, lane, record, aside };
}
type Room = ReturnType<typeof room>;

/** The going of the room's lane at its session's end, and the lines its Journey took. */
function going(at: Room, over: Partial<LaneGoing> = {}) {
	const lines: string[] = [];
	const ask: LaneGoing = {
		exec,
		folder: at.lane,
		session: SESSION,
		trees: at.trees,
		made: (lane) => laneMadeFor(lane, SESSION, at.layout),
		record: at.record,
		ended: "its hypha has ended",
		machine: "kestrel",
		standsIn: async () => undefined,
		held: () => [],
		journal: (_record, line) => {
			lines.push(line);
			return true;
		},
		now: () => new Date("2026-12-17T20:00:00Z"),
		...over,
	};
	return { lines, ask };
}

/** The same going, the lane moved aside whole first, as the machine's sweep has it. */
const goingAside = (at: Room, over: Partial<LaneGoing> = {}) =>
	going(at, { aside: at.aside, ...over });

/** Where the capture of the room's lane is kept. */
const captureOf = (at: Room) =>
	join(at.record, "attachments", "lanes", basename(at.lane));

describe("a lane's folder at its session's end", () => {
	it("goes once what is only in it is captured in its hypha's record, and says where and how it comes back", async () => {
		const at = room();
		const { lines, ask } = going(at);

		const went = await laneGoes(ask);

		expect(went).toEqual({ kind: "went", capture: captureOf(at) });
		expect(lies(at.lane)).toBe("gone");
		const note = JSON.parse(
			readFileSync(join(captureOf(at), CAPTURE_NOTE), "utf8"),
		);
		expect(note.kept.map((one: { file: string }) => one.file)).toEqual([
			"files/notes.md",
		]);
		expect(readFileSync(join(captureOf(at), "0001.txt"), "utf8")).toBe(
			"only here\n",
		);
		expect(lines).toHaveLength(1);
		expect(lines[0]).toContain(
			`A spawn made the folder ${at.lane} on kestrel for session ${SESSION}`,
		);
		expect(lines[0]).toContain("its hypha has ended");
		expect(lines[0]).toContain(
			`attachments/lanes/${basename(at.lane)}/, as ${CAPTURE_NOTE} there names it`,
		);
		expect(lines[0]).toContain("It comes back by");
	});

	it("says it goes before it does, so a removal cut short is still written down", async () => {
		const at = room();
		const { lines, ask } = going(at, {
			remove: () => {
				expect(lines).toHaveLength(1);
				throw new Error("rm: cannot remove");
			},
		});

		const went = await laneGoes(ask);

		expect(went).toMatchObject({ kind: "stays", said: true });
		expect(lines).toHaveLength(2);
		expect(lines[1]).toContain("didn't go whole (rm: cannot remove)");
		expect(lies(captureOf(at)), "its capture is kept").toBe("there");
	});

	it("stays whole where its capture fails, saying why, with nothing kept of it", async () => {
		const at = room();
		writeFileSync(join(at.lane, "more.md"), "also here\n");
		const { lines, ask } = going(at, { bounds: { files: 1 } });

		const went = await laneGoes(ask);

		expect(went).toMatchObject({ kind: "stays", said: true });
		expect(readdirSync(at.lane).sort()).toEqual(["more.md", "notes.md"]);
		expect(lies(captureOf(at))).toBe("gone");
		expect(lines).toHaveLength(1);
		expect(lines[0]).toContain(`The folder ${at.lane} on kestrel`);
		expect(lines[0]).toContain("stays");
		expect(lines[0]).toContain("more than 1 file lies in it");
	});

	it("stays where a living session stands in it, with nothing captured", async () => {
		const at = room();
		const { lines, ask } = going(at, {
			standsIn: async () => `session ${OTHER} stands in it`,
		});

		const went = await laneGoes(ask);

		expect(went).toEqual({
			kind: "stays",
			why: `session ${OTHER} stands in it`,
			said: true,
		});
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
		expect(lies(captureOf(at))).toBe("gone");
		expect(lines[0]).toContain(`session ${OTHER} stands in it`);
	});

	it("stays where a session came to stand in it while it was captured, and keeps no capture", async () => {
		const at = room();
		let asked = 0;
		const { ask } = going(at, {
			standsIn: async () => {
				asked += 1;
				return asked === 1 ? undefined : "a session came to stand in it";
			},
		});

		const went = await laneGoes(ask);

		expect(went).toMatchObject({
			kind: "stays",
			why: "a session came to stand in it",
		});
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
		expect(lies(captureOf(at))).toBe("gone");
	});

	it("stays where the work tool's record says another session holds a tree in it", async () => {
		const at = room();
		const tree = join(at.lane, "w-fix");
		mkdirSync(tree);
		const { ask } = going(at, {
			held: () => [{ path: tree, sessions: [SESSION, OTHER] }],
		});

		const went = await laneGoes(ask);

		expect(went).toMatchObject({ kind: "stays", said: true });
		expect(went.kind === "stays" && went.why).toContain(
			`the work tool's record says session ${OTHER} holds the tree at ${tree}`,
		);
		expect(lies(tree)).toBe("there");
	});

	it("goes with a tree only its own session holds, and past one held elsewhere", async () => {
		const at = room();
		mkdirSync(join(at.lane, "w-fix"));
		const { ask } = going(at, {
			held: () => [
				{ path: join(at.lane, "w-fix"), sessions: [SESSION] },
				{ path: join(at.trees, "w-other"), sessions: [OTHER] },
			],
		});

		expect(await laneGoes(ask)).toMatchObject({ kind: "went" });
		expect(lies(at.lane)).toBe("gone");
	});

	it("stays, with nowhere to say so, where no record of a hypha is kept here to keep its capture", async () => {
		const at = room();
		const { lines, ask } = going(at, { record: undefined });

		const went = await laneGoes(ask);

		expect(went).toMatchObject({ kind: "stays", said: false });
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
		expect(lines).toEqual([]);
	});

	it("stays where its hypha's Journey won't take the line that it goes, and keeps no capture", async () => {
		const at = room();
		const { ask } = going(at, { journal: () => false });

		const went = await laneGoes(ask);

		expect(went).toMatchObject({ kind: "stays", said: false });
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
		expect(lies(captureOf(at))).toBe("gone");
	});

	it("keeps a second capture beside the first where one of its name lies there already", async () => {
		const at = room();
		mkdirSync(captureOf(at), { recursive: true });
		const { ask } = going(at);

		expect(await laneGoes(ask)).toEqual({
			kind: "went",
			capture: `${captureOf(at)}.2`,
		});
	});
});

describe("a folder no spawn made for the session", () => {
	/** What going says of `folder`, and that nothing was asked of the machine for it. */
	async function left(at: Room, folder: string, over: Partial<LaneGoing> = {}) {
		const { lines, ask } = going(at, {
			folder,
			standsIn: async () => {
				throw new Error("nobody is asked after for a folder that is no lane");
			},
			...over,
		});
		expect(await laneGoes(ask)).toEqual({ kind: "none" });
		expect(lines).toEqual([]);
		expect(lies(captureOf(at))).toBe("gone");
	}

	it("is left where it is of another shape, as a tree the work tool cut", async () => {
		const at = room();
		const tree = join(at.trees, "w-fix-the-thing");
		mkdirSync(tree);
		writeFileSync(join(tree, "work.md"), "work\n");

		await left(at, tree);

		expect(lies(join(tree, "work.md"))).toBe("there");
	});

	it("is left where a spawn made it for another session", async () => {
		const at = room();
		const theirs = roomLaneFor(HYPHA, OTHER, at.layout);
		mkdirSync(theirs);

		await left(at, theirs);

		expect(lies(theirs)).toBe("there");
	});

	it("is left where it only lies within the lane", async () => {
		const at = room();
		mkdirSync(join(at.lane, "src"));

		await left(at, join(at.lane, "src"));

		expect(lies(join(at.lane, "notes.md"))).toBe("there");
	});

	it("is left where the name leads by a link to a folder elsewhere", async () => {
		const at = room();
		const elsewhere = folder(made, "elsewhere");
		writeFileSync(join(elsewhere, "theirs.md"), "theirs\n");
		const named = roomLaneFor("QEST-20261217-LINKED", SESSION, at.layout);
		symlinkSync(elsewhere, named);

		await left(at, named);

		expect(lies(join(elsewhere, "theirs.md"))).toBe("there");
	});

	it("is left on a machine that is no cloud room", async () => {
		const at = room();

		await left(at, at.lane, { trees: undefined });

		expect(lies(join(at.lane, "notes.md"))).toBe("there");
	});

	it("is left where it is gone already", async () => {
		const at = room();

		await left(at, roomLaneFor("QEST-20261217-GONE00", SESSION, at.layout));
	});
});

describe("a lane's folder moved aside whole before it is taken", () => {
	it("is captured from where it was moved to and goes from there, the line saying both places", async () => {
		const at = room();
		const moved = join(at.aside, basename(at.lane));
		const asked: string[] = [];
		const { lines, ask } = goingAside(at, {
			standsIn: async (path) => {
				asked.push(`${path} ${lies(at.lane)} ${lies(moved)}`);
				return undefined;
			},
		});

		const went = await laneGoes(ask);

		expect(went.kind).toBe("went");
		expect(asked).toEqual([
			`${at.lane} there gone`,
			`${at.lane} gone there`,
			`${moved} gone there`,
		]);
		expect(lies(at.lane)).toBe("gone");
		expect(readdirSync(at.aside)).toEqual([]);
		expect(lines).toHaveLength(1);
		expect(lines[0]).toContain(`A spawn made the folder ${at.lane} on kestrel`);
		expect(lines[0]).toContain(`moved aside whole to ${moved} first`);
	});

	it("is put back whole where its capture fails, and says why", async () => {
		const at = room();
		writeFileSync(join(at.lane, "more.md"), "also here\n");
		const { lines, ask } = goingAside(at, { bounds: { files: 1 } });

		const went = await laneGoes(ask);

		expect(went).toMatchObject({ kind: "stays", said: true });
		expect(readdirSync(at.lane).sort()).toEqual(["more.md", "notes.md"]);
		expect(readdirSync(at.aside)).toEqual([]);
		expect(lines).toHaveLength(1);
		expect(lines[0]).toContain("Nothing of it was taken.");
	});

	it("is put back whole where something came to stand in it while it was captured", async () => {
		const at = room();
		let asks = 0;
		const { ask } = goingAside(at, {
			standsIn: async () => {
				asks += 1;
				return asks === 3 ? "process 41 works in it" : undefined;
			},
		});

		const went = await laneGoes(ask);

		expect(went).toMatchObject({
			kind: "stays",
			why: "process 41 works in it",
		});
		expect(readdirSync(at.lane)).toEqual(["notes.md"]);
		expect(
			lies(join(at.record, "attachments", "lanes", basename(at.lane))),
			"no capture is kept",
		).toBe("gone");
	});

	it("stays aside, saying where, when something came to lie at its name meanwhile", async () => {
		const at = room();
		const moved = join(at.aside, basename(at.lane));
		let asks = 0;
		const { ask } = goingAside(at, {
			standsIn: async () => {
				asks += 1;
				if (asks < 2) return undefined;
				mkdirSync(at.lane, { recursive: true });
				return "a session came to stand in it";
			},
		});

		const went = await laneGoes(ask);

		expect(went.kind).toBe("stays");
		expect(went).toMatchObject({
			why: expect.stringContaining(`it was moved aside to ${moved}`),
		});
		expect(readdirSync(moved)).toEqual(["notes.md"]);
	});

	it("puts back a link swapped in for the folder as it was moved, and captures nothing through it", async () => {
		const at = room();
		const victim = join(folder(made, "victim"), "kept");
		mkdirSync(victim);
		writeFileSync(join(victim, "theirs.md"), "another's\n");
		let asks = 0;
		const { lines, ask } = goingAside(at, {
			standsIn: async () => {
				asks += 1;
				if (asks === 1) {
					renameSync(at.lane, `${at.lane}.real`);
					symlinkSync(victim, at.lane);
				}
				return undefined;
			},
		});

		const went = await laneGoes(ask);

		expect(went).toMatchObject({
			kind: "stays",
			why: expect.stringContaining("was no real folder, and it was put back"),
		});
		expect(readlinkSync(at.lane)).toBe(victim);
		expect(readdirSync(victim)).toEqual(["theirs.md"]);
		expect(readdirSync(at.aside)).toEqual([]);
		expect(lies(join(at.record, "attachments"))).toBe("gone");
		expect(lines.join("\n")).not.toContain("is taken");
	});

	it("is put back whole where its hypha's Journey doesn't take the line that it goes", async () => {
		const at = room();
		const { ask } = goingAside(at, { journal: () => false });

		const went = await laneGoes(ask);

		expect(went).toEqual({
			kind: "stays",
			why: "its hypha's Journey didn't take the line that it goes",
			said: false,
		});
		expect(readdirSync(at.lane)).toEqual(["notes.md"]);
		expect(readdirSync(at.aside)).toEqual([]);
	});

	it("stays where it stands when something lies already where it is moved aside", async () => {
		const at = room();
		const moved = join(at.aside, basename(at.lane));
		mkdirSync(moved, { recursive: true });

		const went = await laneGoes(goingAside(at).ask);

		expect(went).toMatchObject({
			kind: "stays",
			why: expect.stringContaining(`something lies already at ${moved}`),
		});
		expect(readdirSync(at.lane)).toEqual(["notes.md"]);
	});

	it("says where what is left lies when its removal fails after the line that it goes", async () => {
		const at = room();
		const moved = join(at.aside, basename(at.lane));
		const { lines, ask } = goingAside(at, {
			remove: () => {
				throw new Error("EBUSY: resource busy");
			},
		});

		const went = await laneGoes(ask);

		expect(went).toMatchObject({
			kind: "stays",
			why: "it didn't go whole (EBUSY: resource busy)",
		});
		expect(readdirSync(moved)).toEqual(["notes.md"]);
		expect(lines.at(-1)).toContain(`what is left of it stays at ${moved}`);
	});
});

describe("a lane's folder that stays, for a caller that says so itself", () => {
	it("has nothing written in its hypha's Journey", async () => {
		const at = room();
		const { lines, ask } = goingAside(at, {
			staysUnsaid: true,
			standsIn: async () => "session X stands in it",
		});

		const went = await laneGoes(ask);

		expect(went).toEqual({
			kind: "stays",
			why: "session X stands in it",
			said: false,
		});
		expect(lines).toEqual([]);
	});
});

describe("a lane's folder that holds more than a capture keeps, for a caller that names where such are set aside", () => {
	/** The going of a lane holding two files where a capture keeps one, with a place for such. */
	function goingOver(at: Room, over: Partial<LaneGoing> = {}) {
		writeFileSync(join(at.lane, "more.md"), "also here\n");
		const place = join(at.trees, ".pi-work", ".lanes-aside");
		const going = goingAside(at, {
			bounds: { files: 1 },
			overAside: {
				place,
				goes: "once seven quiet days have passed",
				back: (name) => `A living session asks for ${name}.`,
				bytes: 20,
			},
			...over,
		});
		return { ...going, place, set: join(place, basename(at.lane)) };
	}

	it("is set aside whole with a note of where it stood and whose it was, said in the Journey with how it comes back", async () => {
		const at = room();
		const { lines, ask, place, set } = goingOver(at);

		const went = await laneGoes(ask);

		const note = noteAt(place, basename(at.lane));
		expect(went).toMatchObject({ kind: "aside", at: set, note });
		expect(lies(at.lane)).toBe("gone");
		expect(readdirSync(at.aside)).toEqual([]);
		expect(readdirSync(set).sort()).toEqual(["more.md", "notes.md"]);
		expect(noteRead(note)).toEqual({
			stood: at.lane,
			machine: "kestrel",
			session: SESSION,
			whose: "its hypha has ended",
			record: at.record,
			why: "more than 1 file lies in it outside .tmp and outside any repository, which is as many as a capture keeps",
			movedAt: "2026-12-17T20:00:00.000Z",
			quietSince: "2026-12-17T20:00:00.000Z",
			bytes: 20,
			back: `A living session asks for ${basename(at.lane)}.`,
		});
		expect(lines).toHaveLength(1);
		expect(lines[0]).toContain(
			`it is moved aside whole to ${set}, on the same disk, with a note beside it at ${note} of where it stood and whose it was. It goes whole once seven quiet days have passed. A living session asks for ${basename(at.lane)}.`,
		);
		expect(lies(captureOf(at))).toBe("gone");
	});

	it("stays under its name where no place for such is named", async () => {
		const at = room();
		const { ask, set } = goingOver(at, { overAside: undefined });

		const went = await laneGoes(ask);

		expect(went.kind).toBe("stays");
		expect(lies(at.lane)).toBe("there");
		expect(lies(set)).toBe("gone");
	});

	it("is put back whole, not set aside, where its capture fails another way", async () => {
		const at = room();
		// A repository with no commit: git can't tell its changes, whatever it holds.
		mkdirSync(join(at.lane, ".git"));
		const { ask, set } = goingOver(at, { bounds: {} });

		const went = await laneGoes(ask);

		expect(went.kind).toBe("stays");
		expect(lies(at.lane)).toBe("there");
		expect(lies(set)).toBe("gone");
	});

	it("is put back whole where something came to stand in it while it was looked through", async () => {
		const at = room();
		let asked = 0;
		const { ask, place, set } = goingOver(at, {
			standsIn: async () => {
				asked += 1;
				return asked > 1 ? "session X stands in it" : undefined;
			},
		});

		const went = await laneGoes(ask);

		expect(went).toMatchObject({
			kind: "stays",
			why: "session X stands in it",
		});
		expect(readdirSync(at.lane).sort()).toEqual(["more.md", "notes.md"]);
		expect(lies(set)).toBe("gone");
		expect(lies(noteAt(place, basename(at.lane)))).toBe("gone");
	});

	it("is put back whole, its note gone, where its hypha's Journey doesn't take the line", async () => {
		const at = room();
		const { ask, place, set } = goingOver(at, { journal: () => false });

		const went = await laneGoes(ask);

		expect(went).toEqual({
			kind: "stays",
			why: "its hypha's Journey didn't take the line that it is moved aside",
			said: false,
		});
		expect(readdirSync(at.lane).sort()).toEqual(["more.md", "notes.md"]);
		expect(lies(set)).toBe("gone");
		expect(lies(noteAt(place, basename(at.lane)))).toBe("gone");
	});
});
