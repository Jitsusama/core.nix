/**
 * A sprout whose seed names the id for its hypha makes it under that
 * id, so whoever started it can say the cell's address before the
 * session is up. An id no start would mint is minted over, and the
 * first words say so; one that stands, or that a cell answers to,
 * makes nothing; and nothing but a seed can name one.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	pendingWords,
	resolveStartup,
} from "../../../../extensions/quest-workflow/lifecycle.ts";
import { startSprouted } from "../../../../extensions/quest-workflow/sessions/sprout-start.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import {
	create,
	load,
} from "../../../../extensions/quest-workflow/verbs/lifecycle.ts";
import { startWordsOf } from "../../../../lib/internal/automated.ts";
import { discoverQuests } from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	clearRefTypes,
	registerBuiltinRefTypes,
} from "../../../../lib/refs/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard } from "../_helpers.ts";

const SEED = "QUEST_WORKFLOW_SPROUT";

/** An id a start of now would mint, ending in `tag`. */
const minted = (tag: string): string =>
	`QEST-${new Date().toISOString().slice(0, 10).replaceAll("-", "")}-${tag}`;

let tmpRoot: string;
let savedHome: string | undefined;
const envGuard = createEnvGuard();

beforeEach(() => {
	vi.spyOn(process.stderr, "write").mockImplementation(() => true);
	registerBuiltinRefTypes();
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "sprout-under-"));
	savedHome = process.env.HOME;
	process.env.HOME = tmpRoot;
});
afterEach(() => {
	if (savedHome !== undefined) process.env.HOME = savedHome;
	else delete process.env.HOME;
	delete process.env[SEED];
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
	clearRefTypes();
	vi.restoreAllMocks();
});

/** A fresh session `session` started with `seed`, each address in `live` answered to. */
async function start(
	seed: Record<string, unknown>,
	session = "sess-1",
	live: readonly string[] = [],
) {
	process.env[SEED] = JSON.stringify({ v: 1, ...seed });
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const pi = fakePi();
	const ctx = {
		cwd: tmpRoot,
		sessionManager: {
			getSessionId: () => session,
			isPersisted: () => true,
			getEntries: () => [],
		},
	} as unknown as Parameters<typeof resolveStartup>[2];
	resolveStartup(state, pi, ctx);
	await startSprouted(state, pi, ctx, {
		create: (params, under) => create(state, pi, ctx, params, undefined, under),
		load: (id) => load(state, pi, ctx, { action: "load", id }),
		answering: () => Promise.resolve(live),
	});
	const words = startWordsOf(pendingWords(ctx).hints?.firstWords ?? "");
	return { state, pi, ctx, words: words ?? "" };
}

/** The hyphae on disk. */
function hyphae(): string[] {
	return [...discoverQuests(join(tmpRoot, "quests")).index.quests.keys()];
}

describe("a sprout whose seed names the id for its hypha", () => {
	it("makes its hypha under that id, and says nothing of it", async () => {
		const id = minted("KESTR1");
		const { state, words } = await start({
			words: "tea",
			id: "S1",
			quest_as: id,
		});
		expect(state.questId).toBe(id);
		expect(hyphae()).toEqual([id]);
		expect(words).toContain(`quest ${id} is made and loaded`);
		expect(words).not.toMatch(/was not used/u);
	});

	it("makes nothing, and says so, where a cell answers to that tag", async () => {
		const id = minted("KESTR1");
		const { state, words } = await start(
			{ words: "tea", id: "S1", quest_as: id, from: "TERN02" },
			"sess-1",
			["OSPRE2", "KESTR1"],
		);
		expect(state.questId).toBeNull();
		expect(hyphae()).toEqual([]);
		expect(words).toContain("a cell already answers to its tag");
		expect(words).toContain("Say so to cell TERN02 with mesh_send");
	});

	it("works under no hypha that stands with that tag, whatever its date", async () => {
		const first = await start({
			words: "tea",
			id: "S1",
			quest_as: minted("KESTR1"),
		});
		const again = await start(
			{ words: "more tea", id: "S2", quest_as: minted("KESTR1") },
			"sess-2",
		);
		expect(again.state.questId).toBeNull();
		expect(hyphae()).toEqual([first.state.questId]);
		expect(again.words).toContain("a hypha of that id or tag stands already");
		expect(again.words).toContain("Say so in your first answer");
	});

	it("mints its own for an id no start would mint, quoting it", async () => {
		const { state, words } = await start({ words: "tea", quest_as: "KESTR1" });
		expect(state.questId).toMatch(/^QEST-\d{8}-[0-9A-Z]{6}$/u);
		expect(words).toContain('"KESTR1"');
		expect(words).toContain("it isn't an id as a start mints one");
	});

	it("joins the hypha it made before on a start of the same seed, saying nothing", async () => {
		const id = minted("KESTR1");
		const seed = { words: "tea", id: "S1", quest_as: id };
		await start(seed);
		const again = await start(seed, "sess-2");
		expect(again.state.questId).toBe(id);
		expect(hyphae()).toEqual([id]);
		expect(again.words).not.toMatch(/was not used/u);
	});

	it("takes no id from the tool's own words, only from a seed", async () => {
		const id = minted("KESTR1");
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const params = { action: "create", title: "Tea", id, quest_as: id };
		const made = await create(
			state,
			fakePi(),
			{ cwd: tmpRoot } as unknown as Parameters<typeof create>[2],
			params as unknown as Parameters<typeof create>[3],
		);
		expect(made.ok ? made.details?.id : made.guidance).not.toBe(id);
		expect(hyphae()).not.toContain(id);
	});
});
