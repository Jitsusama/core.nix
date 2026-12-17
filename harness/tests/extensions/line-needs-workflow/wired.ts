/**
 * The workflow wired into a stand-in pi, on a machine laid in a folder
 * of its own.
 *
 * Importing this stands in for the model call, so what each model is
 * asked and answers is a case's to say, and lays before each case a
 * state folder holding one session's quest. The stand-in holds because
 * the workflow is imported here only after it is in place.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import type { Held } from "../../../lib/internal/firings/kept.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import type { TypedSaid } from "../../../lib/mesh/typed-mark.ts";
import type { MarkAnswer } from "../../lib/mesh/support/marking-node.ts";
import { fakePi } from "../../support/fake-pi.ts";

/** What each model answers, and each request made of one. */
export const answers: Record<string, string> = {};
export const asked: { model?: string; prompt: string }[] = [];
/** Held until released, where a test wants a road still under way. */
let gate: Promise<void> = Promise.resolve();
vi.mock("../../../lib/completion/index.ts", async (original) => ({
	...(await original<object>()),
	runSideCompletion: async (
		_registry: unknown,
		request: { provider?: string; model?: string; prompt: string },
	) => {
		asked.push({ model: request.model, prompt: request.prompt });
		await gate;
		return {
			ok: true,
			text: answers[request.model ?? ""] ?? "",
			provider: request.provider,
			model: request.model,
		};
	},
}));

/** Hold every model's answer back until what this answers is called. */
export function judgeHeld(): () => void {
	let release = () => {};
	gate = new Promise((resolve) => {
		release = resolve;
	});
	return () => release();
}

export const { default: lineNeedsWorkflow } = await import(
	"../../../extensions/line-needs-workflow/index.ts"
);
const { onLineCounted } = await import(
	"../../../lib/internal/firings/line-need.ts"
);
const { lineRef, lineRefKey } = await import(
	"../../../lib/internal/firings/line-ref.ts"
);
const { sayHanded } = await import("../../../lib/mesh/handed.ts");
const { announceNeedRoad } = await import("../../../lib/mesh/need-road.ts");
const { announceTypedSayer, typedAnswered } = await import(
	"../../../lib/mesh/typed-mark.ts"
);

export const SESSION = "019b2f1e-0000-7000-8000-00000000000a";
export const QUEST = "QEST-20261216-SKIFF1";
const AT = Date.parse("2026-12-16T04:25:10.000Z");
export const WORDS = "the system has to know when it lacks a need";
export const BEYOND = '{"beyond": true, "about": "cells for unmet needs"}';

let root = "";
/** A path under the folder the case's machine is laid in. */
export const laid = (...parts: string[]): string => join(root, ...parts);

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "line-needs-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_CONFIG_HOME", join(root, "config"));
	vi.stubEnv("PI_QUESTS_ROOT", join(root, "quests"));
	vi.stubEnv("MYCELIUM_REALM", "tern");
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(root, "worker.sock"));
	vi.stubEnv("SUBAGENT_SUPERVISOR", "");
	vi.stubEnv("SUBAGENT_RUN_ID", "");
	mkdirSync(SESSIONS(), { recursive: true });
	writeFileSync(
		join(SESSIONS(), `${SESSION}.json`),
		JSON.stringify({ quest: QUEST }),
	);
	mkdirSync(join(root, "quests", QUEST), { recursive: true });
	writeFileSync(
		join(root, "quests", QUEST, "README.md"),
		`---\nid: ${QUEST}\nkind: quest\nstatus: active\npriority: active\n---\n\n# Mend the Skiff's Rudder\n\n## 📋 Summary\n\nThe rudder sticks.\n`,
	);
	for (const model of Object.keys(answers)) delete answers[model];
	asked.length = 0;
	gate = Promise.resolve();
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/**
 * The name `words` go by in the case's machine's count: their sum
 * under the machine's key, which this makes where no session has.
 */
export async function refHere(words: string): Promise<string> {
	const folder = laid(
		"state",
		"pi",
		"agentic-harness.pi",
		"line-needs-workflow",
	);
	return lineRef(await lineRefKey(folder, Buffer.alloc(32)), words);
}

/** Where each session's quest is recorded. */
export const SESSIONS = (): string =>
	join(root, "state", "pi", "agentic-harness.pi", "quest-workflow", "sessions");

/** Write the machine's config for the workflow's package. */
export function config(body: object): void {
	mkdirSync(join(root, "config", "pi", "agentic-harness.pi"), {
		recursive: true,
	});
	writeFileSync(
		join(root, "config", "pi", "agentic-harness.pi", "config.json"),
		JSON.stringify({ version: 1, ...body }),
	);
}

/**
 * A session on the workflow, on the mesh unless `road` is false, with
 * what it did. Where `node` is given, its worker link says a line typed
 * to that node, as a link's presence connection would.
 */
export function session(
	over: { hasUI?: boolean; road?: boolean; node?: MarkAnswer } = {},
) {
	const pi = fakePi();
	/** The judge's and the need's rows, and the node's word's apart. */
	const counted: Held[] = [];
	const marks: Held[] = [];
	const put: { about: string; text: string }[] = [];
	/** Each line said typed on the session's link. */
	const typed: TypedSaid[] = [];
	onLineCounted(pi.events, async (row) => {
		(row.mechanism === "line-mark" ? marks : counted).push(row);
	});
	const { node } = over;
	if (node !== undefined) {
		announceTypedSayer(pi.events, () => async (said) => {
			typed.push(said);
			return typedAnswered(node({ Typed: said }));
		});
	}
	if (over.road !== false) {
		announceNeedRoad(pi.events, () => async (need) => {
			put.push(need);
			return { sent: true, message: "9c41d2aa", reached: ["T3RN01"], said: "" };
		});
	}
	lineNeedsWorkflow(pi);
	let idle = false;
	const ctx = {
		cwd: "/srv/skiff",
		hasUI: over.hasUI ?? true,
		model: { provider: "osprey", id: "deep-1" },
		modelRegistry: { getAvailable: () => [] },
		isIdle: () => idle,
		sessionManager: {
			getSessionId: () => SESSION,
			getSessionName: () => undefined,
			getBranch: () => [],
			getEntries: () => [],
		},
	};
	const fire = async (event: string, payload: object) => {
		for (const handler of pi.recorded.handlers.get(event) ?? []) {
			await handler({ type: event, ...payload }, ctx);
		}
	};
	const reads = (content: string, role = "user", details?: unknown) =>
		fire("message_start", {
			message: {
				role,
				content,
				timestamp: AT,
				...(details ? { details } : {}),
			},
		});
	const ends = (reason = "quit") => fire("session_shutdown", { reason });
	/** pi is given `text` as input from `source`, then reads it as a message. */
	const given = async (text: string, source = "interactive") => {
		await fire("input", { text, source });
		await reads(text);
	};
	/** The mesh hands the session `messages`, telling pi's extensions nothing. */
	const hands = (messages: readonly Message[]) =>
		sayHanded(pi.events, messages);
	return {
		pi,
		counted,
		marks,
		typed,
		put,
		reads,
		hands,
		given,
		starts: () => fire("session_start", { reason: "startup" }),
		ends,
		rests: () => {
			idle = true;
		},
		runs: () => fire("agent_start", {}),
		settles: () => fire("agent_settled", {}),
	};
}
