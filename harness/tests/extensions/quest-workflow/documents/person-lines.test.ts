/**
 * Reading the lines the person typed that a quest holds whole, setting
 * what stands against one, and the quest's page counting them.
 */

import { createHash } from "node:crypto";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	keepLine,
	readLines,
} from "../../../../lib/internal/quest/documents/person-lines.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, journeyOf, refused, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();

const WORDS = "the rudder still sticks at full lock.\nwhere did this get lost?";
const SUM = createHash("sha256").update(WORDS, "utf8").digest("hex");

function fakeCtx() {
	return {
		cwd: tmpRoot,
		sessionManager: {
			getSessionId: () => undefined,
			isPersisted: () => false,
			getEntries: () => [],
		},
	} as unknown as Parameters<typeof handle>[2];
}

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "lines-"));
});
afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

/** A session with a quest loaded that holds one line of the person's. */
async function questWithLine() {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(), params);
	succeeded(await run({ action: "create", title: "Mend the Skiff's Rudder" }));
	const dir = state.questDir ?? "";
	keepLine(
		dir,
		{
			sha: SUM,
			at: "2026-12-16T04:25:10.000Z",
			how: "typed",
			typedTo: { address: "K3STRL", session: "session-a" },
			machine: "kestrel",
			came: { need: "9c41d2aa" },
			kept: "2026-12-16T04:25:14.000Z",
			words: WORDS,
		},
		{ machine: "tern" },
	);
	return { run, dir, id: state.questId ?? "" };
}

const LIVE = {
	action: "lines",
	query: SUM.slice(0, 10),
	status: "live",
	machine: "kestrel",
	since: "2026-12-17T10:00:00Z",
	note: "rudder-check --full-lock",
} as const;

describe("reading a hypha's lines", () => {
	it("says each as he typed it, how it came and what stands against it", async () => {
		const { run, id } = await questWithLine();

		const { message } = succeeded(await run({ action: "lines" }));

		expect(message).toContain(
			`${id}. Lines of the person's: 1 held whole, 1 with nothing live against them, 0 live.`,
		);
		expect(message).toContain(
			`${SUM.slice(0, 12)} · 2026-12-16T04:25:10.000Z · typed to K3STRL on kestrel, carried here by need 9c41d2aa · nothing live`,
		);
		expect(message).toContain(
			"    the rudder still sticks at full lock.\n    where did this get lost?",
		);
	});

	it("says a hypha that holds none holds none", async () => {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, fakePi(), fakeCtx(), params);
		succeeded(await run({ action: "create", title: "An Empty Hypha" }));

		const { message } = succeeded(await run({ action: "lines" }));

		expect(message).toBe(`${state.questId} holds no line of the person's.`);
	});

	it("is counted on the hypha's own page", async () => {
		const { run } = await questWithLine();

		const { message } = succeeded(await run({ action: "show" }));

		expect(message).toContain(
			"Lines of the person's: 1 held whole, 1 with nothing live against them, 0 live. `hypha lines` reads them.",
		);
	});
});

describe("setting what stands against a line", () => {
	it("sets it live where a machine, a time and a check are named, and journals it", async () => {
		const { run, dir } = await questWithLine();

		const { message } = succeeded(await run(LIVE));

		expect(readLines(dir).states.get(SUM)).toMatchObject({
			state: "live",
			machine: "kestrel",
			read: "2026-12-17T10:00:00Z",
			check: "rudder-check --full-lock",
		});
		expect(message).toContain("0 with nothing live against them, 1 live");
		expect(journeyOf(dir)).toContain(
			`Line ${SUM.slice(0, 12)} of the person's, typed 2026-12-16T04:25:10.000Z, set live on kestrel, read 2026-12-17T10:00:00Z by: rudder-check --full-lock.`,
		);
		expect(journeyOf(dir)).not.toContain("the rudder still sticks");
	});

	it.each([
		["the machine", { machine: undefined }],
		["when it was read", { since: undefined }],
		["the check that read it", { note: " " }],
	])("refuses live that leaves out %s", async (_what, left) => {
		const { run, dir } = await questWithLine();

		const { guidance } = refused(await run({ ...LIVE, ...left }));

		expect(guidance).toContain("A merge is not live");
		expect(readLines(dir).states.size).toBe(0);
	});

	it("sets it dropped with why and whose word, and refuses it with neither", async () => {
		const { run, dir } = await questWithLine();
		const drop = { action: "lines", query: SUM, status: "dropped" } as const;

		const { guidance } = refused(await run(drop));
		succeeded(
			await run({ ...drop, reason: "the skiff is sold", name: "Joel" }),
		);

		expect(guidance).toContain("why (`reason`) and by whose word (`name`)");
		expect(readLines(dir).states.get(SUM)).toMatchObject({
			state: "dropped",
			why: "the skiff is sold",
			by: "Joel",
		});
	});

	it.each([
		["merged, which is no state", { status: "merged" }, "live or dropped"],
		["a line the hypha doesn't hold", { query: "0123456789" }, "holds no line"],
		["no line named", { query: undefined }, "Name the line by `query`"],
	])("refuses %s", async (_what, over, why) => {
		const { run, dir } = await questWithLine();

		const { guidance } = refused(await run({ ...LIVE, ...over }));

		expect(guidance).toContain(why);
		expect(readLines(dir).states.size).toBe(0);
	});
});
