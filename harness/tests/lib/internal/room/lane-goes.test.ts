/**
 * A lane's folder going once its session's work has ended: only the
 * folder a spawn made for that session, only after a capture of what
 * is only there is written, and never from under a living session or
 * a tree one holds. Whatever keeps it says why in the hypha's Journey,
 * and the line that says it went says where the capture is.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	laneMadeFor,
	roomLaneFor,
} from "../../../../lib/internal/room/lane.ts";
import { CAPTURE_NOTE } from "../../../../lib/internal/room/lane-capture.ts";
import {
	type LaneGoing,
	laneGoes,
} from "../../../../lib/internal/room/lane-goes.ts";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";
import { exec, folder, removeAll } from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** Whether anything lies at `path`, said so a failed expect names which. */
const lies = (path: string) => (existsSync(path) ? "there" : "gone");

const SESSION = "01a28593-3178-728d-8d7b-8dfb74670931";
const OTHER = "01a28583-3177-7743-834e-8e41d2907047";
const HYPHA = "QEST-20261217-MMPFVF";

/** A room with the lane a spawn made for SESSION, holding a note, and its hypha's record. */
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
	return { layout, trees, lane, record };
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
		expect(
			Buffer.from(
				readFileSync(join(captureOf(at), "0001-001.b64"), "utf8"),
				"base64",
			).toString(),
		).toBe("only here\n");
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
