/**
 * The workflow wired into pi: a line a session reads as the person's
 * is taken down its road without the session waiting on it, with the
 * session's own quest, model and log, and a session's end waits on a
 * road still under way.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Held } from "../../../lib/internal/firings/kept.ts";
import { fakePi } from "../../support/fake-pi.ts";

/** What each model answers, and each request made of one. */
const answers: Record<string, string> = {};
const asked: { model?: string; prompt: string }[] = [];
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

const { default: lineNeedsWorkflow } = await import(
	"../../../extensions/line-needs-workflow/index.ts"
);
const { onLineCounted } = await import(
	"../../../lib/internal/firings/line-need.ts"
);
const { lineNeedIn } = await import("../../../lib/mesh/line-need.ts");
const { announceNeedDoor } = await import("../../../lib/mesh/need-door.ts");
const { sessionAddress } = await import("../../../lib/mesh/address.ts");

const SESSION = "019b2f1e-0000-7000-8000-00000000000a";
const QUEST = "QEST-20261216-SKIFF1";
const AT = Date.parse("2026-12-16T04:25:10.000Z");
const WORDS = "the system has to know when it lacks a need";
const BEYOND = '{"beyond": true, "about": "cells for unmet needs"}';

let root = "";
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "line-needs-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_CONFIG_HOME", join(root, "config"));
	vi.stubEnv("PI_QUESTS_ROOT", join(root, "quests"));
	vi.stubEnv("MYCELIUM_REALM", "tern");
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(root, "worker.sock"));
	vi.stubEnv("SUBAGENT_SUPERVISOR", "");
	vi.stubEnv("SUBAGENT_RUN_ID", "");
	mkdirSync(
		join(
			root,
			"state",
			"pi",
			"agentic-harness.pi",
			"quest-workflow",
			"sessions",
		),
		{
			recursive: true,
		},
	);
	writeFileSync(
		join(
			root,
			"state",
			"pi",
			"agentic-harness.pi",
			"quest-workflow",
			"sessions",
			`${SESSION}.json`,
		),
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

/** A session on the workflow, on the mesh, with what it did. */
function session() {
	const pi = fakePi();
	const counted: Held[] = [];
	const put: { about: string; text: string }[] = [];
	onLineCounted(pi.events, (row) => counted.push(row));
	announceNeedDoor(pi.events, () => async (need) => {
		put.push(need);
		return { sent: true, message: "9c41d2aa", reached: ["T3RN01"], said: "" };
	});
	lineNeedsWorkflow(pi);
	let idle = false;
	const ctx = {
		cwd: "/srv/skiff",
		model: { provider: "osprey", id: "deep-1" },
		modelRegistry: { getAvailable: () => [] },
		isIdle: () => idle,
		sessionManager: {
			getSessionId: () => SESSION,
			getSessionName: () => undefined,
			getBranch: () => [],
		},
	};
	const fire = async (event: string, payload: object) => {
		for (const handler of pi.recorded.handlers.get(event) ?? []) {
			await handler({ type: event, ...payload }, ctx);
		}
	};
	const reads = (content: string, role = "user") =>
		fire("message_start", { message: { role, content, timestamp: AT } });
	const ends = (reason = "quit") => fire("session_shutdown", { reason });
	return {
		pi,
		counted,
		put,
		reads,
		ends,
		rests: () => {
			idle = true;
		},
	};
}

describe("a line typed to a session on the workflow", () => {
	it("is carried with the session's own quest, address and machine", async () => {
		answers["deep-1"] = BEYOND;
		const { pi, put, counted, reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(asked[0]?.prompt).toContain("Title: Mend the Skiff's Rudder");
		expect(lineNeedIn(put[0]?.text ?? "")).toMatchObject({
			at: "2026-12-16T04:25:10.000Z",
			session: SESSION,
			address: sessionAddress(SESSION),
			quest: QUEST,
			how: "typed",
			words: WORDS,
		});
		expect(counted.map(({ mechanism, fired }) => [mechanism, fired])).toEqual([
			["line-judge", 1],
			["line-need", 1],
		]);
		expect(pi.recorded.entries).toMatchObject([
			{ customType: "line-judged", data: { verdict: "beyond", sent: true } },
		]);
	});

	it("tells the session in the run that reads the line", async () => {
		answers["deep-1"] = BEYOND;
		const { pi, reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(pi.recorded.sentWith).toMatchObject([
			{
				message: { customType: "line-need-told", display: true },
				options: { deliverAs: "steer", triggerTurn: true },
			},
		]);
	});

	it("starts no turn to say a line went, once the session rests", async () => {
		answers["deep-1"] = BEYOND;
		const { pi, reads, ends, rests } = session();
		rests();

		await reads(WORDS);
		await ends();

		expect(pi.recorded.sentWith[0]?.options).toEqual({
			deliverAs: "steer",
			triggerTurn: false,
		});
	});

	it("is read by the session without waiting on its road", async () => {
		let release = () => {};
		gate = new Promise((resolve) => {
			release = resolve;
		});
		answers["deep-1"] = BEYOND;
		const { put, reads, ends } = session();

		await reads(WORDS);
		expect(put, "pi was answered before any model was").toEqual([]);

		release();
		await ends();
		expect(put).toHaveLength(1);
	});

	it("leaves alone what is no line of the person's", async () => {
		const { reads, ends } = session();

		await reads("The pin is cut.", "assistant");
		await reads(
			"[Automated message, no human input: the context was compacted.]",
		);
		await ends();

		expect(asked).toEqual([]);
	});

	it("carries nothing in a realm the machine's config leaves out", async () => {
		mkdirSync(join(root, "config", "pi", "agentic-harness.pi"), {
			recursive: true,
		});
		writeFileSync(
			join(root, "config", "pi", "agentic-harness.pi", "config.json"),
			JSON.stringify({
				version: 1,
				sections: { "line-needs": { realms: ["skiff"] } },
			}),
		);
		const { counted, reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(asked).toEqual([]);
		expect(counted).toEqual([]);
	});
});

describe("a pi no person types to", () => {
	it("is left alone where it is a subagent", () => {
		vi.stubEnv("SUBAGENT_RUN_ID", "run-1");
		const pi = fakePi();

		lineNeedsWorkflow(pi);

		expect(pi.recorded.handlers.size).toBe(0);
	});
});
