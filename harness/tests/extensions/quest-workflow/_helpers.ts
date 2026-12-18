/**
 * Shared helpers for quest-workflow tests: a defensive
 * env-isolation guard, two that narrow a result, one that
 * reads a quest's Journey, the contexts a verb runs in, one
 * that frees a quest's tip of the session that made it, and a
 * folder made anew for each case with the stand-in nodes it
 * starts, which a suite may have stand as the account's home.
 *
 * The workflow no longer reads `QUEST_WORKFLOW_ROOT` (the
 * quests root comes from the package config, and tests pass
 * an explicit root to `createQuestState`), so that guard now
 * only scrubs a deprecated variable a developer might still
 * have in their shell, keeping the environment clean across
 * runs.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import type { Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import type { handle } from "../../../extensions/quest-workflow/transitions.ts";
import type { QuestResult } from "../../../extensions/quest-workflow/verbs/shared.ts";
import { detachSessionInQuestDir } from "../../../lib/core/quest/sessions.ts";
import { questJourneyLines } from "../../../lib/internal/quest/documents/journey.ts";

/** The context a verb runs in: a session at `cwd`. */
export function fakeCtx(cwd: string, sessionId = "sess-1") {
	return {
		cwd,
		sessionManager: { getSessionId: () => sessionId },
	} as unknown as Parameters<typeof handle>[2];
}

/** The context a verb runs in: a session at `cwd` whose log is kept. */
export function recordedCtx(cwd: string, sessionId = "sess-1") {
	return {
		cwd,
		sessionManager: {
			getSessionId: () => sessionId,
			isPersisted: () => true,
			getEntries: () => [],
		},
	} as unknown as Parameters<typeof handle>[2];
}

/**
 * Detach `session`'s record from the quest in `questDir`, which its
 * state keeps loaded: the session that made a quest reads live at its
 * tip, where a spawn is refused a second, so a case about a spawn's
 * roads frees the tip first, as a ramus just germinated has it.
 */
export function freeTip(questDir: string | null, session: string): void {
	if (questDir) detachSessionInQuestDir(questDir, session);
}

/**
 * A quest's whole Journey as text, newest first: whatever its
 * README's section still holds, then its Journey file.
 */
export function journeyOf(questDir: string): string {
	const readme = readFileSync(`${questDir}/README.md`, "utf8");
	return questJourneyLines(questDir, readme).join("\n");
}

/**
 * A machine's folder made anew for each case of the suite this is
 * called in, named from `prefix`: where it is, the stand-in nodes a
 * case adds to `servers`, each closed after it with the folder removed
 * and every stubbed variable put back, and the context of a session
 * there that no file records.
 */
export function caseFolder(prefix: string) {
	const envGuard = createEnvGuard();
	const servers: Server[] = [];
	let root = "";
	beforeEach(() => {
		envGuard.enter();
		root = mkdtempSync(join(tmpdir(), prefix));
	});
	afterEach(async () => {
		vi.unstubAllEnvs();
		for (const server of servers.splice(0)) {
			await new Promise((closed) => server.close(closed));
		}
		rmSync(root, { recursive: true, force: true });
		envGuard.leave();
	});
	return {
		servers,
		get root() {
			return root;
		},
		ctx: () =>
			({
				cwd: root,
				sessionManager: {
					getSessionId: () => undefined,
					isPersisted: () => false,
					getEntries: () => [],
				},
			}) as unknown as Parameters<typeof handle>[2],
	};
}

/**
 * A folder made anew for each case of the suite this is called in, as
 * `caseFolder` makes one, standing as the account's home while the case
 * runs, so a case reads the sessions and settings it wrote there and
 * none of the account's that runs it.
 */
export function homeFolder(prefix: string) {
	const folder = caseFolder(prefix);
	beforeEach(() => {
		vi.stubEnv("HOME", folder.root);
	});
	return folder;
}

const VAR = "QUEST_WORKFLOW_ROOT";

interface EnvGuard {
	enter(): void;
	leave(): void;
}

/**
 * The success half of a result, or a failure naming the
 * refusal.
 *
 * `QuestResult` is a union on `ok`, so reading `details` off
 * one that has not been narrowed does not typecheck. Tests
 * were asserting that `result.ok` held and then reaching
 * for `details` anyway, which reads as though the assertion
 * narrowed it and does not.
 *
 * Worth a helper rather than an `if` at each site for what it
 * says when it fails. A refusal reached through a cast gives
 * `undefined`, then a property access on undefined several
 * lines later, and the guidance explaining the refusal is
 * never printed. This prints it.
 */
export function succeeded(
	result: QuestResult,
): Extract<QuestResult, { ok: true }> {
	if (!result.ok)
		throw new Error(`expected success, refused: ${result.guidance}`);
	return result;
}

/** The refusal half, or a failure naming what happened instead. */
export function refused(
	result: QuestResult,
): Extract<QuestResult, { ok: false }> {
	if (result.ok) throw new Error(`expected a refusal, got: ${result.message}`);
	return result;
}

export function createEnvGuard(): EnvGuard {
	let saved: string | undefined;
	return {
		enter() {
			saved = process.env[VAR];
			delete process.env[VAR];
		},
		leave() {
			if (saved !== undefined) process.env[VAR] = saved;
			else delete process.env[VAR];
		},
	};
}
