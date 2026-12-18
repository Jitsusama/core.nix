/**
 * A session that retracts from a hypha holds its tip no longer: the
 * hypha's list says it detached, its own record names no hypha, so its
 * presence says none on every machine that reads it, the next session
 * is put at the tip, and its own later starts leave the hypha down.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	attachCurrentSession,
	persist,
	resolveStartup,
} from "../../../../extensions/quest-workflow/lifecycle.ts";
import {
	keepRecordTrue,
	recordSession,
} from "../../../../extensions/quest-workflow/session-registry.ts";
import type { PresentCell } from "../../../../extensions/quest-workflow/sessions/at-the-tip.ts";
import {
	extend,
	secondAtTip,
} from "../../../../extensions/quest-workflow/sessions/one-at-the-tip.ts";
import {
	readRecord,
	saveRecord,
	sessionRegistryDir,
} from "../../../../extensions/quest-workflow/sessions/records.ts";
import { removeSignalStamp } from "../../../../extensions/quest-workflow/sessions/signal-stamp.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { localProcessDeps } from "../../../../lib/internal/quest/sessions/process-liveness.ts";
import { closeRecord } from "../../../../lib/internal/quest/sessions/session-registry.ts";
import { workOf } from "../../../../lib/mesh/presence.ts";
import { parseQuestFrontMatter } from "../../../../lib/quest/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, refused, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();
let savedState: string | undefined;
let savedHome: string | undefined;

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "retract-frees-"));
	savedState = process.env.XDG_STATE_HOME;
	process.env.XDG_STATE_HOME = join(tmpRoot, "state");
	savedHome = process.env.HOME;
	process.env.HOME = tmpRoot;
});

afterEach(() => {
	removeSignalStamp();
	if (savedState !== undefined) process.env.XDG_STATE_HOME = savedState;
	else delete process.env.XDG_STATE_HOME;
	if (savedHome !== undefined) process.env.HOME = savedHome;
	else delete process.env.HOME;
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

function buildState() {
	return createQuestState({ questsRoot: join(tmpRoot, "quests") });
}

/**
 * A session in a window standing in `cwd`, which the registry records,
 * whose log keeps what the workflow writes to it, as pi's does.
 */
function tab(sessionId: string, cwd = tmpRoot) {
	const entries: unknown[] = [];
	const pi = fakePi({
		appendEntry: (customType: string, data?: unknown) => {
			entries.push({ type: "custom", customType, data });
		},
	});
	const ctx = {
		cwd,
		hasUI: true,
		sessionManager: {
			getSessionId: () => sessionId,
			isPersisted: () => true,
			getEntries: () => entries,
		},
	} as unknown as Parameters<typeof handle>[2];
	return { pi, ctx };
}

/** A hypha made by a session of its own, which then lets it go whole. */
async function hypha(title: string): Promise<string> {
	const state = buildState();
	const maker = tab("maker");
	const made = succeeded(
		await handle(state, maker.pi, maker.ctx, { action: "create", title }),
	);
	succeeded(
		await handle(state, maker.pi, maker.ctx, { action: "session-detach" }),
	);
	return (made.details as { id: string }).id;
}

/** The hypha `session`'s presence says it extends, as the mesh reads it. */
function presenceSays(session: string): string | undefined {
	return workOf(session, tmpRoot, {
		sessions: sessionRegistryDir(),
		quests: join(tmpRoot, "quests"),
	}).quest;
}

/** How the list of sessions hypha `id` keeps says `session` stands. */
function listed(id: string, session: string): string | undefined {
	const readme = join(tmpRoot, "quests", id, "README.md");
	return parseQuestFrontMatter(
		readFileSync(readme, "utf8"),
	)?.frontMatter.sessions.find((one) => one.id === session)?.status;
}

/** The cells a tip is read from, where `session` alone is present. */
function present(session: string): () => Promise<PresentCell[]> {
	return async () => {
		const quest = presenceSays(session);
		return [{ session, ...(quest ? { quest } : {}) }];
	};
}

/**
 * `session` extending `id` in a window of its own, its hypha's record
 * naming a process that runs and is not this one, as a session in
 * another window is read.
 */
async function extending(session: string, id: string) {
	const state = buildState();
	const { pi, ctx } = tab(session);
	succeeded(await handle(state, pi, ctx, { action: "load", id }));
	const parent = localProcessDeps().inspect(process.ppid);
	if (parent.kind !== "alive") throw new Error("parent not probeable");
	attachCurrentSession(state, {
		id: session,
		cwd: tmpRoot,
		instanceId: `inst-${session}`,
		process: {
			hostId: hostname(),
			pid: process.ppid,
			startToken: parent.startToken,
		},
	});
	return { state, pi, ctx };
}

describe("a session that retracts from a hypha", () => {
	it("is recorded on no hypha, so its presence says none", async () => {
		const id = await hypha("Lead");
		const lead = await extending("sess-lead", id);
		expect(presenceSays("sess-lead"), "while it extends it").toBe(id);

		succeeded(
			await handle(lead.state, lead.pi, lead.ctx, { action: "unload" }),
		);

		expect(presenceSays("sess-lead")).toBe(undefined);
		expect(
			readRecord("sess-lead")?.previousQuests?.[id],
			"its record says when it left",
		).toEqual(expect.any(String));
	});

	it("is said detached in the hypha's list, and says it holds the tip no longer", async () => {
		const id = await hypha("Lead");
		const lead = await extending("sess-lead", id);
		expect(listed(id, "sess-lead"), "while it extends it").toBe("active");

		const said = succeeded(
			await handle(lead.state, lead.pi, lead.ctx, { action: "unload" }),
		);

		expect(listed(id, "sess-lead")).toBe("detached");
		expect(said.message).toBe(
			`Retracted from ${id.slice(-6)}: this session holds its tip no longer, so another may extend it, and its later starts leave it down until it extends the hypha again or is inoculated for it. Nothing else of the hypha changed.`,
		);
	});

	// The counted case: the machine that refused read a session on a
	// cloud machine by its presence alone, and that presence still said
	// the hypha half a minute after the session's retract.
	it("frees the tip on a machine that reads it by its presence alone", async () => {
		const id = await hypha("Lead");
		const lead = await extending("sess-lead", id);
		const readFromAfar = () => {
			const quest = presenceSays("sess-lead");
			return secondAtTip("inoculate", id, [], {
				here: "osprey",
				present: [
					{ session: "sess-lead", machine: "kestrel", ...(quest && { quest }) },
				],
			});
		};
		expect(readFromAfar()).toContain(
			`osprey reads session "sess-lead" live at ${id.slice(-6)}'s tip, `,
		);

		succeeded(
			await handle(lead.state, lead.pi, lead.ctx, { action: "unload" }),
		);

		expect(readFromAfar()).toBe(undefined);
	});

	it("frees the tip where no presence can be read, by the hypha's list alone", async () => {
		const id = await hypha("Lead");
		const lead = await extending("sess-lead", id);
		const next = tab("sess-next");
		succeeded(
			await handle(lead.state, lead.pi, lead.ctx, { action: "unload" }),
		);

		const state = buildState();
		succeeded(
			await extend(
				state,
				next.pi,
				next.ctx,
				{ action: "load", id },
				async () => [],
			),
		);
		expect(state.questId).toBe(id);
	});

	// The seven lanes of 18 December each still extended their lead's
	// hypha: a session that has not retracted holds the tip as before.
	it("holds the tip until it does, and frees it for the next session once it has", async () => {
		const id = await hypha("Lead");
		const lead = await extending("sess-lead", id);
		const next = tab("sess-next");
		const params = { action: "load", id } as const;

		const held = refused(
			await extend(
				buildState(),
				next.pi,
				next.ctx,
				params,
				present("sess-lead"),
			),
		);
		expect(held.guidance).toContain(
			`reads session "sess-lead" live at ${id.slice(-6)}'s tip, `,
		);

		succeeded(
			await handle(lead.state, lead.pi, lead.ctx, { action: "unload" }),
		);
		const state = buildState();
		succeeded(
			await extend(state, next.pi, next.ctx, params, present("sess-lead")),
		);
		expect(state.questId).toBe(id);
	});

	it("is recorded on no hypha where it detaches itself, too", async () => {
		const id = await hypha("Lead");
		const lead = await extending("sess-lead", id);

		succeeded(
			await handle(lead.state, lead.pi, lead.ctx, {
				action: "session-detach",
			}),
		);

		expect(presenceSays("sess-lead")).toBe(undefined);
	});

	// A cloud session parks between turns and every wake is a start: one
	// that took the hypha up again by the folder it stands in would
	// stand at a tip another session now holds.
	it("leaves it down at its later starts, though it stands in the hypha's folder", async () => {
		const id = await hypha("Lead");
		const { pi, ctx } = tab("sess-lead", join(tmpRoot, "quests", id));
		const state = buildState();
		succeeded(await handle(state, pi, ctx, { action: "load", id }));
		persist(state, pi, ctx);
		succeeded(await handle(state, pi, ctx, { action: "unload" }));
		persist(state, pi, ctx);

		const first = buildState();
		const once = resolveStartup(first, pi, ctx);
		persist(first, pi, ctx);
		const twice = resolveStartup(buildState(), pi, ctx);

		expect(once).toEqual({ source: "none", questId: null });
		expect(twice).toEqual({ source: "none", questId: null });
	});

	// A session whose log names a hypha its start couldn't find yet
	// waits to extend it, and the hypha's list still names the session.
	it("lets go of a hypha it still waits to extend, in its record and at its later starts", async () => {
		const id = await hypha("Lead");
		const { pi, ctx } = tab("sess-lead");
		const state = buildState();
		succeeded(await handle(state, pi, ctx, { action: "load", id }));
		persist(state, pi, ctx);
		const waiting = buildState();
		waiting.pendingQuest = { questId: id };

		const said = succeeded(
			await handle(waiting, pi, ctx, { action: "unload" }),
		);
		persist(waiting, pi, ctx);

		expect(said.message).toBe(`Let go of ${id.slice(-6)}, yet to be extended.`);
		expect(presenceSays("sess-lead")).toBe(undefined);
		expect(listed(id, "sess-lead"), "its list was not there to write").toBe(
			"active",
		);
		expect(resolveStartup(buildState(), pi, ctx)).toEqual({
			source: "none",
			questId: null,
		});
	});

	it("holds the tip again once it extends the hypha again", async () => {
		const id = await hypha("Lead");
		const lead = await extending("sess-lead", id);
		succeeded(
			await handle(lead.state, lead.pi, lead.ctx, { action: "unload" }),
		);

		succeeded(
			await handle(lead.state, lead.pi, lead.ctx, { action: "load", id }),
		);

		expect(presenceSays("sess-lead")).toBe(id);
		expect(listed(id, "sess-lead")).toBe("active");
		expect(readRecord("sess-lead")?.previousQuests?.[id]).toBe(undefined);
	});

	// The heartbeat is started as a session takes a hypha up, and puts
	// right a record a reader closed while the session runs: it says who
	// runs the session, never which hypha it extends.
	it("stays off the hypha where its heartbeat puts right a record a reader closed", async () => {
		const id = await hypha("Lead");
		const input = {
			sessionId: "sess-lead",
			cwd: tmpRoot,
			instanceId: "inst-lead",
			questId: id,
		};
		recordSession(input);
		const lead = tab("sess-lead");
		const state = buildState();
		succeeded(await handle(state, lead.pi, lead.ctx, { action: "load", id }));
		succeeded(await handle(state, lead.pi, lead.ctx, { action: "unload" }));
		const record = readRecord("sess-lead");
		if (record === undefined) throw new Error("no record was written");
		saveRecord(closeRecord(record, "died", new Date()));

		keepRecordTrue(input);

		expect(readRecord("sess-lead")?.closedAt, "put right").toBe(undefined);
		expect(readRecord("sess-lead")?.quest).toBe(undefined);
	});
});
