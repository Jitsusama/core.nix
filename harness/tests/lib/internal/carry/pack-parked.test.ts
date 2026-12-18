/**
 * A parked session packed where it lies, with no pi started: its log
 * and trees go as a resting session's do, its done file says it lands
 * parked, and a session that isn't parked, or that a pi runs, is
 * refused with nothing written.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	type PackingParked,
	packParked,
} from "../../../../lib/internal/carry/pack-parked.ts";
import type { ParkedFrom } from "../../../../lib/internal/carry/parked-along.ts";
import type { QuestHere } from "../../../../lib/internal/carry/quest-here.ts";
import type { RestLine } from "../../../../lib/internal/carry/rest.ts";
import { stagingOf } from "../../../../lib/internal/carry/stage.ts";
import type { Parked } from "../../../../lib/internal/session/park-marker.ts";
import { exec, folder, removeAll } from "./support/machines.ts";
import { QUEST, questHere, restingHome, written } from "./support/resting.ts";

const PARKED = "01a19111-parked";
const OTHER = "01a19111-resting";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A session's log in a folder of its own, a line long. */
function logOf(id: string): string {
	const file = join(folder(made, "sessions"), `2026-12-18_${id}.jsonl`);
	writeFileSync(file, `${JSON.stringify({ type: "session", id })}\n`);
	return file;
}

/** The marker a parking pi left for {@link PARKED}. */
function marker(file: string, cwd: string): Parked {
	return {
		session: PARKED,
		sessionFile: file,
		cwd,
		addresses: ["PARKD1"],
		quest: QUEST,
		parkedAt: "2026-12-18T14:40:00.000Z",
		afterMs: 120_000,
		pid: 4242,
		wake: "/run/held/abc.wake",
		boot: "boot-1",
	};
}

/**
 * A home where {@link PARKED} rests parked holding the tree `app`,
 * {@link OTHER} rests holding `lib`, and the hypha lists `docs` as its
 * own; `over` changes what the pack is given.
 */
async function parkedHome(over: Partial<PackingParked> = {}) {
	const { home, trees, into } = await restingHome(made, "app", "lib", "docs");
	const [app, lib, docs] = [trees.app ?? "", trees.lib ?? "", trees.docs ?? ""];
	const file = logOf(PARKED);
	const state = folder(made, "state");
	const from: ParkedFrom = {
		warming: join(state, "warming"),
		pending: join(state, "warming-pending"),
		claims: join(state, "warming-claims"),
		flow: join(state, "fallow"),
	};
	const here: QuestHere = questHere({
		resting: [
			{ id: PARKED, cwd: app, file },
			{ id: OTHER, cwd: lib, file: logOf(OTHER) },
		],
		sessions: new Set([PARKED, OTHER]),
		held: [
			{ path: app, sessions: [PARKED] },
			{ path: lib, sessions: [OTHER] },
		],
		trees: [docs],
	});
	const said: RestLine[] = [];
	const packing: PackingParked = {
		exec,
		into,
		home,
		here,
		session: PARKED,
		hypha: false,
		marker: marker(file, app),
		from,
		fence: "fence",
		say: (line) => said.push(line),
		clock: { now: () => 0 },
		timed: () => undefined,
		...over,
	};
	return { packing, into, said, app, lib, docs };
}

/** What `into` holds, or nothing where it was never made. */
const held = (into: string): string[] =>
	existsSync(into) ? readdirSync(into).sort() : [];

/** Why the pack said it failed, or nothing where it said no such line. */
const whyFailed = (said: readonly RestLine[]): string | undefined =>
	said.flatMap((line) => (line.kind === "failed" ? [line.why] : []))[0];

describe("a parked session packed with no pi", () => {
	it("goes with its log and its tree, its done file saying it lands parked", async () => {
		const { packing, into } = await parkedHome();
		mkdirSync(join(into, "..", ".."), { recursive: true });
		writeFileSync(join(into, "..", "..", "notes.md"), "read it\n");

		const whole = await packParked(packing);

		const done = written(doneFileOf(into, PARKED));
		expect(whole, "the pack was whole").toBe(true);
		expect(done.landsParked, "the landing parks it").toBe(true);
		expect(done.parked, "with what its park kept").toEqual({
			addresses: ["PARKD1"],
			parkedAt: "2026-12-18T14:40:00.000Z",
			afterMs: 120_000,
			wake: "/run/held/abc.wake",
		});
		expect(done.sessionFile, "its log is named").toBeTypeOf("string");
		expect(done.fence, "it lands in the fence it ran in").toBe("fence");
		expect(done.scratch, "its hypha's scratch goes with it").toBeDefined();
		expect(
			(done.trees as readonly unknown[]).length,
			"and the tree it holds",
		).toBe(1);
	});

	it("stages in its hypha's own scratch, never beside the scratches, where a fenced run can't write", async () => {
		const { packing, into } = await parkedHome();

		const whole = await packParked(packing);

		expect(whole, "the pack was whole").toBe(true);
		expect(
			existsSync(stagingOf(into)),
			"the folder beside the scratches was never made",
		).toBe(false);
		expect(
			existsSync(join(into, "..", "..", "tmp", ".carrying")),
			"its staging lay under the scratch's tmp",
		).toBe(true);
	});

	it("leaves the hypha's other session and its own trees where the hypha's work isn't asked for", async () => {
		const { packing, into } = await parkedHome({ hypha: false });

		await packParked(packing);

		expect(
			existsSync(doneFileOf(into, OTHER)),
			"the session resting beside it stays",
		).toBe(false);
		expect(
			existsSync(doneFileOf(into, QUEST)),
			"and the hypha's own trees stay with it",
		).toBe(false);
	});

	it("takes the hypha's other session and its own trees where the hypha's work is asked for", async () => {
		const { packing, into } = await parkedHome({ hypha: true });

		const whole = await packParked(packing);

		expect(whole, "the carry was whole").toBe(true);
		expect(
			written(doneFileOf(into, OTHER)).landsParked,
			"the resting session goes, and says nothing of a park",
		).toBeUndefined();
		expect(
			(written(doneFileOf(into, QUEST)).trees as readonly unknown[]).length,
			"the hypha's own tree goes under its own done file",
		).toBe(1);
	});

	it("writes the hypha's own done file before the session's, which its node's wait ends on", async () => {
		const { packing, into } = await parkedHome({ hypha: true });
		const sessionsWasThere: boolean[] = [];
		const files: string[] = [];

		const whole = await packParked({
			...packing,
			say: (line) => {
				// Said once the hypha's own done file is written.
				if (line.kind === "tree" && line.under === QUEST) {
					sessionsWasThere.push(existsSync(doneFileOf(into, PARKED)));
				}
				if (line.kind === "done") files.push(...line.files);
			},
		});

		expect(whole, "all of it went").toBe(true);
		expect(
			sessionsWasThere,
			"the session's done file wasn't there when the hypha's own was written",
		).toEqual([false]);
		expect(files.at(-1), "and the session's is the last written").toBe(
			doneFileOf(into, PARKED),
		);
		expect(
			(written(doneFileOf(into, QUEST)).trees as readonly unknown[]).length,
			"with the hypha's own tree under the hypha's",
		).toBe(1);
	});

	it("leaves the done file as it wrote it when asked again", async () => {
		const { packing, into } = await parkedHome();
		await packParked(packing);
		const first = written(doneFileOf(into, PARKED));

		const again = await packParked(packing);

		expect(again, "the second ask is whole too").toBe(true);
		expect(
			written(doneFileOf(into, PARKED)),
			"and packed nothing a second time",
		).toEqual(first);
	});
});

describe("a session that can't be packed where it lies", () => {
	it("is refused, with nothing written, where no marker of this boot says it is parked", async () => {
		const { packing, into, said } = await parkedHome({ marker: undefined });

		const whole = await packParked(packing);

		expect(whole, "nothing was packed").toBe(false);
		expect(whyFailed(said), "and it says why").toMatch(/isn't parked here/u);
		expect(held(into), "the handover holds nothing").toEqual([]);
	});

	it("is refused, with nothing written, where it doesn't rest: a pi runs it, or it is no session of the hypha's", async () => {
		const home = await parkedHome();
		const awake = questHere({
			...home.packing.here,
			resting: home.packing.here.resting.filter((one) => one.id !== PARKED),
		});

		const whole = await packParked({ ...home.packing, here: awake });

		expect(whole, "nothing was packed").toBe(false);
		expect(whyFailed(home.said), "and it says why").toMatch(
			/doesn't rest here/u,
		);
		expect(held(home.into), "the handover holds nothing").toEqual([]);
	});

	it("is refused, with nothing written, where its hypha's scratch holds more than one archive carries", async () => {
		const home = await parkedHome();
		const scratch = join(home.into, "..", "..");
		mkdirSync(scratch, { recursive: true });
		// Sixty-five mebibytes of nothing: past what one archive takes of a file.
		writeFileSync(join(scratch, "heavy.bin"), "");
		truncateSync(join(scratch, "heavy.bin"), 65 * 1024 * 1024);

		const whole = await packParked(home.packing);

		expect(whole, "nothing was packed").toBe(false);
		expect(home.said.length, "one line of why").toBe(1);
		expect(
			JSON.stringify(home.said[0]),
			"naming what would have stayed behind",
		).toContain("heavy.bin");
		expect(held(home.into), "and nothing lies in the handover").toEqual([]);
	});

	it("is refused where its marker is another session's", async () => {
		const home = await parkedHome();
		const theirs = { ...marker("/store/x.jsonl", "/work"), session: OTHER };

		const whole = await packParked({ ...home.packing, marker: theirs });

		expect(whole, "nothing was packed").toBe(false);
		expect(held(home.into), "the handover holds nothing").toEqual([]);
	});

	it("takes its park's files back where its carry doesn't go", async () => {
		const home = await parkedHome();
		const doubted = questHere({
			...home.packing.here,
			doubt: "a host's roster here couldn't be read",
		});

		const whole = await packParked({ ...home.packing, here: doubted });

		expect(whole, "the session stayed").toBe(false);
		expect(
			held(home.into).filter((name) => name.startsWith(PARKED)),
			"and nothing of its park is left in the handover",
		).toEqual([]);
	});
});
