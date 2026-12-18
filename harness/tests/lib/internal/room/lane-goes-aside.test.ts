/**
 * A lane's folder taken by a caller that has it moved aside whole
 * first, as the machine's sweep does: its capture is made from where
 * it was moved to, it is put back whole where anything keeps it, and
 * a caller that says a stay itself has nothing written in the Journey.
 */

import {
	mkdirSync,
	readdirSync,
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
import {
	type LaneGoing,
	laneGoes,
} from "../../../../lib/internal/room/lane-goes.ts";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";
import { exec, folder, lies, removeAll } from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "01a28593-3178-728d-8d7b-8dfb74670931";
const HYPHA = "QEST-20261217-MMPFVF";

/** A room with SESSION's lane holding a note, its hypha's record, and where lanes are moved aside. */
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

/** The going of the room's lane, moved aside first, and the lines its Journey took. */
function going(at: ReturnType<typeof room>, over: Partial<LaneGoing> = {}) {
	const lines: string[] = [];
	const ask: LaneGoing = {
		exec,
		folder: at.lane,
		session: SESSION,
		trees: at.trees,
		aside: at.aside,
		made: (lane) => laneMadeFor(lane, SESSION, at.layout),
		record: at.record,
		ended: "the machine's sweep found its session ended",
		machine: "kestrel",
		standsIn: async () => undefined,
		held: () => [],
		journal: (_record, line) => {
			lines.push(line);
			return true;
		},
		now: () => new Date("2026-12-18T09:00:00Z"),
		...over,
	};
	return { lines, ask };
}

describe("a lane's folder moved aside whole before it is taken", () => {
	it("is captured from where it was moved to and goes from there, the line saying both places", async () => {
		const at = room();
		const moved = join(at.aside, basename(at.lane));
		const asked: string[] = [];
		const { lines, ask } = going(at, {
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
		const { lines, ask } = going(at, { bounds: { files: 1 } });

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
		const { ask } = going(at, {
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
		const { ask } = going(at, {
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
		const { lines, ask } = going(at, {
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
		const { ask } = going(at, { journal: () => false });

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

		const went = await laneGoes(going(at).ask);

		expect(went).toMatchObject({
			kind: "stays",
			why: expect.stringContaining(`something lies already at ${moved}`),
		});
		expect(readdirSync(at.lane)).toEqual(["notes.md"]);
	});

	it("says where what is left lies when its removal fails after the line that it goes", async () => {
		const at = room();
		const moved = join(at.aside, basename(at.lane));
		const { lines, ask } = going(at, {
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
		const { lines, ask } = going(at, {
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
