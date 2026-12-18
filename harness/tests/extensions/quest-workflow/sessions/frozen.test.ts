/**
 * A session frozen at a park in place of quitting: before the freeze
 * its record says it parked and its hypha's tip is let go, as that
 * quit writes them, since its node may end it where it stands; at the
 * thaw it is at the tip and recorded running again, as after a start.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { BudgetKeeper } from "../../../../extensions/quest-workflow/budget.ts";
import { stopHeartbeat } from "../../../../extensions/quest-workflow/session-registry.ts";
import { readRecord } from "../../../../extensions/quest-workflow/sessions/records.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	followSessionLife,
	recordHere,
} from "../../../../extensions/quest-workflow/wiring/session.ts";
import {
	doingFolder,
	readDoing,
} from "../../../../lib/internal/quest/sessions/doing.ts";
import {
	SESSION_FREEZING,
	SESSION_THAWED,
} from "../../../../lib/internal/session/freeze.ts";
import { PARKING } from "../../../../lib/internal/session/park.ts";
import { parseQuestFrontMatter } from "../../../../lib/quest/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { succeeded } from "../_helpers.ts";
import { buildState, createQuest, fixture } from "../support/verbs.ts";

const KESTREL = "01a27d63-0000-7000-8000-00000kestrel";

beforeEach(() => {
	vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
});
afterEach(() => {
	stopHeartbeat();
	vi.unstubAllEnvs();
});

/** KESTREL in a window, its log kept. */
const ctx = () =>
	({
		cwd: fixture.root,
		hasUI: true,
		ui: { notify: () => undefined, setStatus: () => undefined },
		isIdle: () => true,
		sessionManager: {
			getSessionId: () => KESTREL,
			getSessionFile: () => undefined,
			isPersisted: () => true,
			getEntries: () => [],
			getBranch: () => [],
		},
	}) as unknown as Parameters<typeof handle>[2];

/** KESTREL at the tip of a hypha, its life followed, and how it reads. */
async function atTheTip() {
	const pi = fakePi();
	const state = buildState();
	const budgets = { keep: async () => undefined, forget: () => undefined };
	followSessionLife(pi, state, budgets as unknown as BudgetKeeper, undefined);
	const { id, path } = await createQuest(state, "Lead");
	succeeded(await handle(state, pi, ctx(), { action: "load", id }));
	// Recorded as its start records it.
	recordHere(state, pi, ctx());
	const at = () => {
		const doc = parseQuestFrontMatter(readFileSync(path, "utf8"));
		return doc?.frontMatter.sessions.find((s) => s.id === KESTREL)?.status;
	};
	return { pi, at };
}

const freezes = async (pi: ReturnType<typeof fakePi>) => {
	pi.events.emit(PARKING, { session: KESTREL, addresses: [] });
	const before: Promise<unknown>[] = [];
	pi.events.emit(SESSION_FREEZING, { session: KESTREL, ctx: ctx(), before });
	await Promise.all(before);
};

it("is recorded parked and off its hypha's tip before its node is asked", async () => {
	const { pi, at } = await atTheTip();
	expect(at(), "at the tip while it runs").toBe("active");
	expect(readRecord(KESTREL)?.process?.pid).toBe(process.pid);
	expect(readRecord(KESTREL)?.endReason).toBeUndefined();

	await freezes(pi);

	expect(readRecord(KESTREL)?.endReason).toBe("parked");
	expect(at(), "its tip let go, for whoever takes the hypha up").toBe(
		"detached",
	);
	expect(readDoing(doingFolder(), KESTREL)).toBeUndefined();
});

it("is at the tip and recorded running again at the thaw", async () => {
	const { pi, at } = await atTheTip();
	await freezes(pi);

	const after: Promise<unknown>[] = [];
	pi.events.emit(SESSION_THAWED, {
		session: KESTREL,
		ctx: ctx(),
		frozenMs: 9_000,
		after,
	});
	await Promise.all(after);

	expect(at()).toBe("active");
	const record = readRecord(KESTREL);
	expect(record?.endReason, "no end stands").toBeUndefined();
	expect(record?.closedAt).toBeUndefined();
	expect(record?.process?.pid).toBe(process.pid);
});

it("writes nothing for a freeze once its runtime has shut down", async () => {
	const { pi, at } = await atTheTip();
	for (const end of pi.recorded.handlers.get("session_shutdown") ?? []) {
		await end({ type: "session_shutdown", reason: "reload" }, ctx());
	}

	await freezes(pi);

	expect(at(), "a reload ends nothing").toBe("active");
});
