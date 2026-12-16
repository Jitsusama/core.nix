/**
 * Naming the quest whose Context a quest works to, set on the quest
 * through the tool: a pull its own cell chose, which the quest it
 * names is told nothing of.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { standingRulesFor } from "../../../../extensions/quest-workflow/orchestration/standing-rules.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard } from "../_helpers.ts";

let tmpRoot: string;

function fakeCtx() {
	return {
		cwd: tmpRoot,
		sessionManager: { getSessionId: () => "sess-1" },
	} as unknown as Parameters<typeof handle>[2];
}

function questsRoot() {
	return join(tmpRoot, "quests");
}

async function run(params: Parameters<typeof handle>[3]) {
	return handle(
		createQuestState({ questsRoot: questsRoot() }),
		fakePi(),
		fakeCtx(),
		params,
	);
}

async function made(title: string): Promise<string> {
	const result = await run({ action: "create", title });
	if (!result.ok) throw new Error(result.guidance);
	return (result.details as { id: string }).id;
}

function readmePath(id: string): string {
	return join(questsRoot(), id, "README.md");
}

function readmeOf(id: string): string {
	return readFileSync(readmePath(id), "utf8");
}

/** A quest whose Context holds one line, to be read by another. */
async function withContext(title: string, line: string): Promise<string> {
	const id = await made(title);
	writeFileSync(readmePath(id), `${readmeOf(id)}\n## 🏰 Context\n\n${line}\n`);
	return id;
}

/** What a session on `id` reads as its standing rules. */
function rulesOf(id: string): string | null {
	return standingRulesFor(id, (quest) => {
		try {
			return readmeOf(quest);
		} catch {
			// No README of it: nothing to read.
			return undefined;
		}
	});
}

function said(result: Awaited<ReturnType<typeof run>>): string {
	return result.ok ? result.message : result.guidance;
}

const envGuard = createEnvGuard();
let savedHome: string | undefined;
beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "works-to-"));
	savedHome = process.env.HOME;
	process.env.HOME = tmpRoot;
});
afterEach(() => {
	if (savedHome !== undefined) process.env.HOME = savedHome;
	else delete process.env.HOME;
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

describe("naming the quest whose Context a quest works to", () => {
	it("puts that Context in its sessions' rules, is said, and is cleared again", async () => {
		const lodestar = await withContext("The Lodestar", "Deliver small.");
		const id = await made("The Follower");
		const before = rulesOf(id);
		const set = await run({
			action: "config",
			id,
			ref: `works-to=${lodestar}`,
		});
		const reading = rulesOf(id);
		const report = await run({ action: "config", id });
		const back = await run({ action: "config", id, ref: "works-to=" });
		expect(
			[before, set.ok, reading, said(report), back.ok, rulesOf(id)],
			"none, set, read, reported, cleared, none",
		).toEqual([
			null,
			true,
			expect.stringContaining("Deliver small."),
			expect.stringContaining(`It works to ${lodestar}'s Context.`),
			true,
			null,
		]);
	});

	it("writes nothing in the quest it names, which orders nothing by it", async () => {
		const lodestar = await withContext("The Lodestar", "Deliver small.");
		const id = await made("The Follower");
		const untouched = readmeOf(lodestar);

		const set = await run({
			action: "config",
			id,
			ref: `works-to=${lodestar}`,
		});

		expect(
			[readmeOf(lodestar) === untouched, said(set)],
			"its README as it was, and the answer saying it is told nothing",
		).toEqual([true, expect.stringContaining("is told nothing")]);
	});

	it("says so when it already names that quest, writing nothing twice", async () => {
		const lodestar = await withContext("The Lodestar", "Deliver small.");
		const id = await made("The Follower");
		await run({ action: "config", id, ref: `works-to=${lodestar}` });
		const readme = readmeOf(id);

		const again = await run({
			action: "config",
			id,
			ref: `works-to=${lodestar}`,
		});

		expect(
			[said(again), readmeOf(id) === readme],
			"already, and unchanged",
		).toEqual([
			expect.stringContaining(`already works to ${lodestar}'s Context`),
			true,
		]);
	});

	it("names another in its place when asked again", async () => {
		const lodestar = await withContext("The Lodestar", "Deliver small.");
		const beacon = await withContext("The Beacon", "Prove it live.");
		const id = await made("The Follower");
		await run({ action: "config", id, ref: `works-to=${lodestar}` });

		await run({ action: "config", id, ref: `works-to=${beacon}` });

		const rules = rulesOf(id) ?? "";
		expect(
			[rules.includes("Prove it live."), rules.includes("Deliver small.")],
			"the second's Context, and none of the first's",
		).toEqual([true, false]);
	});

	it("refuses what is no quest's id, changing nothing", async () => {
		const id = await made("The Follower");
		const readme = readmeOf(id);

		const result = await run({ action: "config", id, ref: "works-to=../etc" });

		expect(
			[result.ok, said(result), readmeOf(id) === readme],
			"refused, naming the setting, and unchanged",
		).toEqual([false, expect.stringContaining("works-to=QEST-"), true]);
	});

	it("refuses a quest this machine holds no README of, changing nothing", async () => {
		const id = await made("The Follower");
		const readme = readmeOf(id);

		const result = await run({
			action: "config",
			id,
			ref: "works-to=QEST-20260101-NOWHER",
		});

		expect(
			[result.ok, said(result), readmeOf(id) === readme],
			"refused, saying none is here, and unchanged",
		).toEqual([false, expect.stringContaining("holds no README"), true]);
	});

	it("refuses the quest itself, whose own Context stands another way", async () => {
		const id = await made("The Follower");

		const result = await run({ action: "config", id, ref: `works-to=${id}` });

		expect(
			[result.ok, said(result)],
			"refused, naming how its own stands",
		).toEqual([false, expect.stringContaining("context-stands: true")]);
	});
});
