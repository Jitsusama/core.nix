/**
 * A rehearsal holds no hypha that stood before it: its sprout joins
 * none by its seed's link, a hypha its start loaded by its folder,
 * its log or its record is put down unless the session's own log
 * says the session germinated it, and one loaded before its node
 * said so is put down as its next run starts, which tells it why.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BudgetKeeper } from "../../../../extensions/quest-workflow/budget.ts";
import {
	pendingWords,
	persist,
	resolveStartup,
} from "../../../../extensions/quest-workflow/lifecycle.ts";
import { startSprouted } from "../../../../extensions/quest-workflow/sessions/sprout-start.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	followSessionLife,
	putDownStanding,
} from "../../../../extensions/quest-workflow/wiring/session.ts";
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
import { createEnvGuard, journeyOf, succeeded } from "../_helpers.ts";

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
	const entries = () =>
		pi.recorded.entries.map((entry) => ({ type: "custom", ...entry }));
	return {
		cwd,
		hasUI: false,
		isIdle: () => true,
		ui: new Proxy({}, { get: () => () => undefined }),
		sessionManager: {
			getSessionId: () => sessionId,
			getSessionFile: () => undefined,
			isPersisted: () => true,
			getEntries: entries,
			getBranch: entries,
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
	const words = pendingWords(ctx).hints?.firstWords ?? "";
	return { state, pi, ctx, words };
}

/** The text of the README of the hypha in `dir`. */
const readmeOf = (dir: string) => readFileSync(join(dir, "README.md"), "utf8");

/**
 * A session that took up the hypha `id` while no node had said it was
 * a rehearsal: its pi, whose log names the hypha, and its context.
 */
async function tookUp(id: string, sessionId: string) {
	const pi = fakePi();
	const ctx = ctxOf(pi, sessionId);
	const state = stateOf();
	succeeded(await handle(state, pi, ctx, { action: "load", id }));
	// As the tool does once a call has answered.
	persist(state, pi, ctx);
	return { pi, ctx };
}

/**
 * The session's life as the workflow follows it over a fresh state:
 * its start, and what the start of a run says to it.
 */
function life(pi: FakePi, ctx: Parameters<typeof handle>[2]) {
	const state = createQuestState({
		questsRoot: join(tmpRoot, "quests"),
		autoloadFromCwd: false,
	});
	const budgets = { keep: async () => undefined, forget: () => undefined };
	followSessionLife(pi, state, budgets as unknown as BudgetKeeper, undefined);
	const [start] = pi.recorded.handlers.get("session_start") ?? [];
	const [run] = pi.recorded.handlers.get("before_agent_start") ?? [];
	if (!start || !run) throw new Error("the workflow follows no start or run");
	const told = async (): Promise<string | undefined> => {
		const said = (await run({ type: "before_agent_start" }, ctx)) as
			| { message?: { content?: string } }
			| undefined;
		return said?.message?.content;
	};
	const starts = () => start({ type: "session_start", reason: "startup" }, ctx);
	/** The run begins, every handler before it having answered. */
	const runs = async (): Promise<void> => {
		const [begun] = pi.recorded.handlers.get("agent_start") ?? [];
		if (!begun) throw new Error("the workflow follows no run's beginning");
		await begun({ type: "agent_start" }, ctx);
	};
	return { state, starts, told, runs };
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

describe("the word learnt after a start that joined a hypha by its seed's link", () => {
	it("puts the hypha down, its record changed only in that the session left it", async () => {
		const live = await standing("The Pull's Own Work");
		const ref = parseRef(LINK);
		if (!ref) throw new Error(`no ref type reads ${LINK}`);
		aliasAdd(stateOf(), {
			action: "alias-add",
			id: live.id,
			ref: `${ref.type}:${ref.value}`,
		});
		const { state, pi, ctx } = await sprout({
			words: "review it",
			link: LINK,
			id: "L1",
		});
		expect(state.questId, "the start joined the link's hypha").toBe(live.id);
		const was = readmeOf(live.dir);
		const journey = journeyOf(live.dir);
		await rehearsing();

		const left = putDownStanding(state, pi, ctx);

		expect(left).toBe(live.id);
		expect(state.questId).toBeNull();
		expect(readmeOf(live.dir)).toBe(
			was.replace(
				/(- id: sess-sprout\n(?:.*\n)*?\s+status: )active/u,
				"$1detached",
			),
		);
		expect(journeyOf(live.dir)).toBe(journey);
	});
});

describe("a hypha a rehearsal's start loaded", () => {
	it("is put down where it stood before the session and its folder found it", async () => {
		const live = await standing("The Standing Work");
		await rehearsing();
		const pi = fakePi();
		const state = stateOf();
		const ctx = ctxOf(pi, "sess-folder", live.dir);

		const { source } = resolveStartup(state, pi, ctx);
		const left = putDownStanding(state, pi, ctx);

		expect(source).toBe("cwd");
		expect(left).toBe(live.id);
		expect(state.questId).toBeNull();
	});

	it("is put down where it stood before the session and its log names it", async () => {
		const live = await standing("The Standing Work");
		const { pi, ctx } = await tookUp(live.id, "sess-log");
		await rehearsing();
		const state = stateOf();

		const { source } = resolveStartup(state, pi, ctx);
		const left = putDownStanding(state, pi, ctx);

		expect(source).toBe("persisted");
		expect(left).toBe(live.id);
		expect(state.questId).toBeNull();
	});

	it("is put down where it stood before the session and its record names it", async () => {
		const live = await standing("The Standing Work");
		await tookUp(live.id, "sess-record");
		await rehearsing();
		// A log that names no hypha: only the hypha's record lists the session.
		const pi = fakePi();
		const ctx = ctxOf(pi, "sess-record");
		const state = stateOf();

		const { source } = resolveStartup(state, pi, ctx);
		const left = putDownStanding(state, pi, ctx);

		expect(source).toBe("record");
		expect(left).toBe(live.id);
		expect(state.questId).toBeNull();
	});

	it("stays down at the session's later starts", async () => {
		const live = await standing("The Standing Work");
		const { pi, ctx } = await tookUp(live.id, "sess-again");
		await rehearsing();
		const first = stateOf();
		resolveStartup(first, pi, ctx);
		putDownStanding(first, pi, ctx);
		const state = stateOf();

		resolveStartup(state, pi, ctx);

		expect(state.questId).toBeNull();
	});

	it("is kept where its own log says it germinated it", async () => {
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

		resolveStartup(state, pi, ctx);
		const left = putDownStanding(state, pi, ctx);

		expect(left).toBeUndefined();
		expect(state.questId).toBe(id);
	});

	it("is kept, whoever germinated it, where the session is no rehearsal", async () => {
		const live = await standing("The Standing Work");
		const pi = fakePi();
		const state = stateOf();
		const ctx = ctxOf(pi, "sess-folder", live.dir);

		resolveStartup(state, pi, ctx);
		const left = putDownStanding(state, pi, ctx);

		expect(left).toBeUndefined();
		expect(state.questId).toBe(live.id);
	});
});

describe("a rehearsal's session, as the workflow follows its life", () => {
	it("starts on no hypha where its log names one it did not germinate, and its first run is told why, once", async () => {
		const live = await standing("The Standing Work");
		const { pi, ctx } = await tookUp(live.id, "sess-life");
		await rehearsing();
		const { state, starts, told } = life(pi, ctx);

		await starts();

		expect(state.questId).toBeNull();
		const said = await told();
		expect(said).toContain("started as a rehearsal");
		expect(said).toContain(`${live.id.split("-").at(-1)} is put down`);
		expect(said).toContain("`hypha germinate`");
		expect(await told(), "it was told a second time").toBeUndefined();
	});

	it("is put down from a hypha its start took up before its node said so, as its next run starts", async () => {
		const live = await standing("The Standing Work");
		const { pi, ctx } = await tookUp(live.id, "sess-late");
		const { state, starts, told } = life(pi, ctx);
		await starts();
		expect(state.questId, "the start took the hypha up").toBe(live.id);
		expect(await told(), "a run was told with no rehearsal").toBeUndefined();
		const journey = journeyOf(live.dir);
		await rehearsing();

		const said = await told();

		expect(state.questId).toBeNull();
		expect(said).toContain(`${live.id.split("-").at(-1)} is put down`);
		expect(journeyOf(live.dir)).toBe(journey);
		expect(readmeOf(live.dir)).toMatch(
			/id: sess-late\n(?:.*\n)*?\s+status: detached/u,
		);
	});

	// pi runs the learner's handler before this workflow's by the order
	// it loads extensions in, which nothing here rules: turned, the word
	// is learnt after the workflow has answered the run's start.
	it("is put down in the run its node's word reaches, though the word came after the workflow answered that run's start", async () => {
		const live = await standing("The Standing Work");
		const { pi, ctx } = await tookUp(live.id, "sess-order");
		const { state, starts, told, runs } = life(pi, ctx);
		await starts();
		expect(await told(), "a run was told with no rehearsal").toBeUndefined();
		await rehearsing();

		await runs();

		expect(state.questId).toBeNull();
		expect(pi.recorded.sent.map((message) => message.content)).toEqual([
			expect.stringContaining(`${live.id.split("-").at(-1)} is put down`),
		]);
		expect(await told(), "it was told a second time").toBeUndefined();
	});

	it("is told nothing, and keeps its hypha, where it is no rehearsal", async () => {
		const live = await standing("The Standing Work");
		const { pi, ctx } = await tookUp(live.id, "sess-plain");
		const { state, starts, told, runs } = life(pi, ctx);

		await starts();

		expect(await told()).toBeUndefined();
		await runs();
		expect(pi.recorded.sent, "a run was told with no rehearsal").toEqual([]);
		expect(state.questId).toBe(live.id);
	});
});
