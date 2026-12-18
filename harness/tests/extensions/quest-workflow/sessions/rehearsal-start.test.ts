/**
 * A rehearsal's start takes up no hypha that stood before it: its
 * sprout joins none by its seed's link, and a start that finds a
 * hypha by its folder loads it only where the session's own log says
 * the session germinated it.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	pendingWords,
	resolveStartup,
} from "../../../../extensions/quest-workflow/lifecycle.ts";
import { startSprouted } from "../../../../extensions/quest-workflow/sessions/sprout-start.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { leftStandingAtStart } from "../../../../extensions/quest-workflow/wiring/session.ts";
import { aliasAdd } from "../../../../lib/core/quest/verbs/alias.ts";
import {
	forgetRehearsal,
	learnRehearsal,
} from "../../../../lib/internal/session/rehearsal.ts";
import {
	clearRefTypes,
	parseRef,
	registerBuiltinRefTypes,
} from "../../../../lib/refs/index.ts";
import { type FakePi, fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, succeeded } from "../_helpers.ts";

const SEED = "QUEST_WORKFLOW_SPROUT";
const PROSE = "QUEST_WORKFLOW_FIRST_TEXT";
const LINK = "https://github.com/o/r/pull/41";

let tmpRoot: string;
let savedHome: string | undefined;
const envGuard = createEnvGuard();

/** A fresh state over the case's store. */
const stateOf = () => createQuestState({ questsRoot: join(tmpRoot, "quests") });

/** A session's context at `cwd`, reading back what `pi` logged. */
function ctxOf(pi: FakePi, sessionId: string, cwd = tmpRoot) {
	return {
		cwd,
		sessionManager: {
			getSessionId: () => sessionId,
			isPersisted: () => true,
			getEntries: () =>
				pi.recorded.entries.map((entry) => ({ type: "custom", ...entry })),
		},
	} as unknown as Parameters<typeof handle>[2];
}

/** A hypha titled `title` that a session of its own germinated: id and folder. */
async function standing(title: string) {
	const pi = fakePi();
	const created = succeeded(
		await handle(stateOf(), pi, ctxOf(pi, "sess-standing"), {
			action: "create",
			title,
		}),
	);
	const { id, path } = created.details as { id: string; path: string };
	return { id, dir: dirname(path) };
}

/** Have the node say the session under test was started as a rehearsal. */
async function rehearsing(): Promise<void> {
	await learnRehearsal(
		{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
		async () => true,
	);
}

/** A sprout's start, as session_start runs it: resolve, then sprout. */
async function sprout(seed: Record<string, unknown>) {
	process.env[SEED] = JSON.stringify({ v: 1, ...seed });
	process.env[PROSE] = "the node's prose";
	const state = stateOf();
	const pi = fakePi();
	const ctx = ctxOf(pi, "sess-sprout");
	resolveStartup(state, pi, ctx);
	await startSprouted(state, pi, ctx);
	return { state, words: pendingWords(ctx).hints?.firstWords ?? "" };
}

beforeEach(() => {
	envGuard.enter();
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	forgetRehearsal();
	registerBuiltinRefTypes();
	tmpRoot = mkdtempSync(join(tmpdir(), "rehearsal-start-"));
	savedHome = process.env.HOME;
	process.env.HOME = tmpRoot;
});
afterEach(() => {
	if (savedHome !== undefined) process.env.HOME = savedHome;
	else delete process.env.HOME;
	delete process.env[SEED];
	delete process.env[PROSE];
	forgetRehearsal();
	vi.unstubAllEnvs();
	clearRefTypes();
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

describe("a sprout's start whose seed carries a link a live hypha holds", () => {
	/** A live hypha holding the link's alias, as the work's own does. */
	async function holder() {
		const live = await standing("The Pull's Own Work");
		const ref = parseRef(LINK);
		if (!ref) throw new Error(`no ref type reads ${LINK}`);
		aliasAdd(stateOf(), {
			action: "alias-add",
			id: live.id,
			ref: `${ref.type}:${ref.value}`,
		});
		return { ...live, was: readFileSync(join(live.dir, "README.md"), "utf8") };
	}

	it("joins that hypha where the session is no rehearsal", async () => {
		const live = await holder();

		const { state } = await sprout({
			words: "review it",
			link: LINK,
			id: "J1",
		});

		expect(state.questId).toBe(live.id);
	});

	it("stands on a hypha of its own in a rehearsal, the live one untouched", async () => {
		const live = await holder();
		await rehearsing();

		const { state, words } = await sprout({
			words: "review it",
			link: LINK,
			id: "R1",
		});

		expect(state.questId, "the start made no hypha of its own").toBeTruthy();
		expect(state.questId).not.toBe(live.id);
		expect(readFileSync(join(live.dir, "README.md"), "utf8")).toBe(live.was);
		// The link is still said, as the words the work was asked with.
		expect(words).toContain(LINK);
		// Its own hypha holds no mark of the link, so no later start joins it.
		const made = readFileSync(join(state.questDir ?? "", "README.md"), "utf8");
		expect(made).not.toContain("github-pr");
		expect(made).not.toContain("sprout-link");
	});
});

describe("a start that finds a hypha by the folder it stands in", () => {
	it("leaves one that stood before it down in a rehearsal", async () => {
		const live = await standing("The Standing Work");
		await rehearsing();
		const pi = fakePi();
		const state = stateOf();
		const ctx = ctxOf(pi, "sess-folder", live.dir);

		const { source } = resolveStartup(state, pi, ctx);
		const left = leftStandingAtStart(state, ctx, source);

		expect(left).toBe(live.id);
		expect(state.questId).toBeNull();
	});

	it("loads one its own log says it germinated", async () => {
		const pi = fakePi();
		const first = stateOf();
		// Under another session's name, so no record lists the one that
		// starts and only its folder finds the hypha; the log is the same.
		const created = succeeded(
			await handle(first, pi, ctxOf(pi, "sess-made"), {
				action: "create",
				title: "The Try",
			}),
		);
		const { id, path } = created.details as { id: string; path: string };
		await rehearsing();
		const state = stateOf();
		const ctx = ctxOf(pi, "sess-folder", dirname(path));

		const { source } = resolveStartup(state, pi, ctx);
		const left = leftStandingAtStart(state, ctx, source);

		expect(left).toBeUndefined();
		expect(state.questId).toBe(id);
	});

	it("loads any hypha where the session is no rehearsal", async () => {
		const live = await standing("The Standing Work");
		const pi = fakePi();
		const state = stateOf();
		const ctx = ctxOf(pi, "sess-folder", live.dir);

		const { source } = resolveStartup(state, pi, ctx);
		const left = leftStandingAtStart(state, ctx, source);

		expect(left).toBeUndefined();
		expect(state.questId).toBe(live.id);
	});
});
