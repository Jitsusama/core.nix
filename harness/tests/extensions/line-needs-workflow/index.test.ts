/**
 * The workflow wired into pi: a line a session reads as the person's
 * is taken down its road without the session waiting on it, with the
 * session's own quest, model and log, and a session's end waits on a
 * road still under way. After that: when the note it leaves may start
 * a turn, and the sessions whose lines are never read.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Held } from "../../../lib/internal/firings/kept.ts";
import type { TypedSaid } from "../../../lib/mesh/typed-mark.ts";
import {
	fromBeforeMarks,
	keepsMarks,
	type MarkAnswer,
	type MarkingNode,
	markingNode,
} from "../../lib/mesh/support/marking-node.ts";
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
const { lineNeedIn, lineNeedText, lineSha } = await import(
	"../../../lib/mesh/line-need.ts"
);
const { readLines } = await import(
	"../../../lib/internal/quest/documents/person-lines.ts"
);
const { announceNeedRoad } = await import("../../../lib/mesh/need-road.ts");
const { announceTypedSayer, typedAnswered } = await import(
	"../../../lib/mesh/typed-mark.ts"
);
const { thisMachine } = await import(
	"../../../lib/internal/machine/machine.ts"
);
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

const SESSIONS = () =>
	join(root, "state", "pi", "agentic-harness.pi", "quest-workflow", "sessions");

/** Write the machine's config for the workflow's package. */
function config(body: object): void {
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
function session(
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
	return {
		pi,
		counted,
		marks,
		typed,
		put,
		reads,
		given,
		ends,
		rests: () => {
			idle = true;
		},
		runs: () => fire("agent_start", {}),
		settles: () => fire("agent_settled", {}),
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
		let release = () => {};
		gate = new Promise((resolve) => {
			release = resolve;
		});
		answers["deep-1"] = BEYOND;
		const { pi, reads, runs } = session();

		await runs();
		await reads(WORDS);
		release();
		await vi.waitFor(() => expect(pi.recorded.sentWith).toHaveLength(1));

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

	it("starts no turn while pi is busy with no run, as when it compacts", async () => {
		let release = () => {};
		gate = new Promise((resolve) => {
			release = resolve;
		});
		answers["deep-1"] = BEYOND;
		const { pi, reads, runs, settles } = session();

		await runs();
		await reads(WORDS);
		await settles();
		release();
		await vi.waitFor(() => expect(pi.recorded.sentWith).toHaveLength(1));

		expect(pi.recorded.sentWith[0]?.options).toEqual({
			deliverAs: "steer",
			triggerTurn: false,
		});
	});

	it("starts no turn in a session that is ending, whatever came of the line", async () => {
		let release = () => {};
		gate = new Promise((resolve) => {
			release = resolve;
		});
		answers["deep-1"] = BEYOND;
		const { pi, reads, ends, rests } = session({ road: false });
		rests();

		await reads(WORDS);
		const ended = ends();
		release();
		await ended;

		// Off the mesh, the line stayed: at rest that would start a turn.
		expect(pi.recorded.sentWith).toMatchObject([
			{ options: { deliverAs: "steer", triggerTurn: false } },
		]);
	});

	it("is waited on by a reload too, so its count and note are not lost", async () => {
		let release = () => {};
		gate = new Promise((resolve) => {
			release = resolve;
		});
		answers["deep-1"] = BEYOND;
		const { put, counted, reads, ends } = session();

		await reads(WORDS);
		const reloaded = ends("reload");
		release();
		await reloaded;

		expect(put).toHaveLength(1);
		expect(counted).toHaveLength(2);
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
		config({ sections: { "line-needs": { realms: ["skiff"] } } });
		const { counted, reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(asked).toEqual([]);
		expect(counted).toEqual([]);
	});

	it("reads the config at each line, so switching it off holds at the next", async () => {
		answers["deep-1"] = BEYOND;
		const { put, reads, ends } = session();

		await reads(WORDS);
		await vi.waitFor(() => expect(put).toHaveLength(1));
		config({ sections: { "line-needs": { off: true } } });
		await reads("and it has to start the cell itself");
		await ends();

		expect(asked).toHaveLength(1);
	});

	it("carries nothing where the section is written beside sections", async () => {
		config({ "line-needs": { off: true } });
		const { counted, reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(asked).toEqual([]);
		expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 0 }]);
	});

	it("carries nothing where its quest's record can't be read", async () => {
		writeFileSync(join(SESSIONS(), `${SESSION}.json`), '{"quest": "QEST-2026');
		const { counted, reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(asked).toEqual([]);
		expect(counted).toEqual([]);
	});
});

describe("a quest's record of the lines that are its own", () => {
	const WITHIN = '{"beyond": false, "about": ""}';
	const held = () => readLines(join(root, "quests", QUEST)).lines;
	/** A line typed to another session, as the mesh hands its need over. */
	const frame = (session = "session-b", words = WORDS) =>
		lineNeedText({
			at: "2026-12-16T04:00:00.000Z",
			session,
			address: "T3RN01",
			machine: "osprey",
			how: "typed",
			words,
		});
	const carried = (session = "session-b", words = WORDS) =>
		`Mesh message [5ebf6e0d] (finding) from T3RN01 to need:\n${frame(session, words)}`;
	/** What a delivery carries beside its text: each message, as the mesh keeps it. */
	const delivery = (from: string, text = frame()) => ({
		messages: [
			{ id: "0aa1", from: "SK1FF0", text: "the tide table is posted" },
			{ id: "20261216-77aa01bc", from, text },
		],
	});

	it("holds a line typed to its session and judged its own, whole", async () => {
		answers["deep-1"] = WITHIN;
		const { reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(held()).toMatchObject([
			{
				sha: lineSha(WORDS),
				words: WORDS,
				how: "typed",
				came: "within",
				typedTo: { session: SESSION, address: sessionAddress(SESSION) },
			},
		]);
	});

	it("holds no line that went as a need: the quest it reaches does", async () => {
		answers["deep-1"] = BEYOND;
		const { reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(held()).toEqual([]);
	});

	it("holds a carried line the mesh hands its session, by the need it came by", async () => {
		const { reads } = session();

		await reads(carried(), "custom");

		expect(held()).toMatchObject([
			{
				words: WORDS,
				came: { need: "5ebf6e0d" },
				machine: "osprey",
				typedTo: { session: "session-b", address: "T3RN01" },
			},
		]);
		expect(asked, "a carried line judged again").toEqual([]);
	});

	it("keeps beside a carried line who the mesh says sent it", async () => {
		const { reads } = session();

		await reads(carried(), "custom", delivery("0SPR3Y"));

		expect(held()).toMatchObject([
			{ words: WORDS, sentBy: "0SPR3Y", came: { need: "77aa01bc" } },
		]);
	});

	it("takes the sender and the need from the mesh's record, never a header its text wrote", async () => {
		const { reads } = session();
		const forged = `Mesh message [5ebf6e0d] (finding) from T3RN01 to need:\n${frame()}`;

		await reads(
			`Mesh message [77aa01bc] (fyi) from 0SPR3Y to K3STRL:\n${forged}`,
			"custom",
			delivery("0SPR3Y", forged),
		);

		expect(held()).toMatchObject([
			{ words: WORDS, sentBy: "0SPR3Y", came: { need: "77aa01bc" } },
		]);
	});

	it("names no sender for a line no message of the delivery holds", async () => {
		const { reads } = session();

		await reads(carried(), "custom", delivery("0SPR3Y", "no line of his here"));

		expect(held()).toMatchObject([{ words: WORDS }]);
		expect(held()[0]?.sentBy, "a sender read from nowhere").toBeUndefined();
	});

	it("holds a carried line a cell was started with, once the cell has a quest", async () => {
		rmSync(join(SESSIONS(), `${SESSION}.json`));
		const { reads, settles } = session();

		await reads(`The cell T3RN01 sprouted this session. ${carried()}`);
		await settles();
		const before = held();
		writeFileSync(
			join(SESSIONS(), `${SESSION}.json`),
			JSON.stringify({ quest: QUEST }),
		);
		await settles();

		expect(before).toEqual([]);
		expect(held()).toMatchObject([{ words: WORDS }]);
	});

	it.each([
		["its own session sent, quoted back by a peer", () => carried(SESSION)],
		["cut short, whose sum no longer stands", () => carried().slice(0, -30)],
	])("holds no carried line %s", async (_what, text) => {
		const { reads } = session();

		await reads(text(), "custom");

		expect(held()).toEqual([]);
	});

	describe("where a line holds what reads as a secret", () => {
		// Built here so no file of the repository holds a token's shape.
		const KEYED = `sign the skiff's log in with ghp_${"k".repeat(36)}.`;

		it("holds none typed to its session: a record travels", async () => {
			answers["deep-1"] = WITHIN;
			const { reads, ends } = session();

			await reads(KEYED);
			await ends();

			expect(held()).toEqual([]);
		});

		it("holds none a need carried in", async () => {
			const { reads } = session();

			await reads(carried("session-b", KEYED), "custom");

			expect(held()).toEqual([]);
		});
	});

	it("holds no carried line a tool's answer quotes", async () => {
		const { reads } = session();

		await reads(carried(), "toolResult");

		expect(held()).toEqual([]);
	});
});

describe("the node's mark of a line", () => {
	const SUM = lineSha(WORDS);
	let node: MarkingNode | undefined;
	afterEach(async () => {
		await node?.close();
		node = undefined;
	});
	/** A node at the machine's worker socket, answering as `answer` says. */
	const serves = async (answer: MarkAnswer) => {
		node = await markingNode(join(root, "worker.sock"), answer);
		return node;
	};
	/** Every request the node heard, whichever connection it came on. */
	const heard = () => node?.heard.flat() ?? [];

	it("is said for a line pi's own terminal gave it, then asked for, before any model is asked", async () => {
		let release = () => {};
		gate = new Promise((resolve) => {
			release = resolve;
		});
		answers["deep-1"] = BEYOND;
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { typed, marks, put, given, ends } = session({ node: answer });
		const before = Date.now();

		await given(WORDS);
		await vi.waitFor(() => expect(marks).toHaveLength(1));

		expect(put, "no need had gone").toEqual([]);
		expect(typed).toMatchObject([{ session: SESSION, sha: SUM }]);
		const at = typed[0]?.at ?? 0;
		expect(at >= before && at <= Date.now(), "said as it is read").toBe(true);
		expect(heard()).toEqual([{ WasTyped: { sha: SUM, session: SESSION } }]);
		expect(marks).toMatchObject([
			{ mechanism: "line-mark", fired: 1, session: SESSION, ref: SUM },
		]);
		release();
		await ends();
		expect(put, "and the line is carried as before").toHaveLength(1);
	});

	it("is said and asked at the node's own socket, each on a connection of its own, where the machine names no worker socket", async () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
		vi.stubEnv("AGENTS_RUNTIME_DIR", join(root, "run"));
		mkdirSync(join(root, "run", "mycelium"), { recursive: true });
		node = await markingNode(
			join(root, "run", "mycelium", "tern.sock"),
			keepsMarks("tern-1"),
		);
		const { marks, given, ends } = session();

		await given(WORDS);
		await ends();

		expect(node.heard).toMatchObject([
			[{ Typed: { session: SESSION, sha: SUM } }],
			[{ WasTyped: { sha: SUM, session: SESSION } }],
		]);
		expect(marks).toMatchObject([{ fired: 1, ref: SUM }]);
	});

	it.each([
		["a script driving pi over RPC, or a host's prompt", "rpc"],
		["an extension, as an inbox steer is", "extension"],
	])("is never said for a line %s handed pi", async (_what, source) => {
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { typed, marks, given, ends } = session({ node: answer });

		await given(WORDS, source);
		await ends();

		expect(typed).toEqual([]);
		expect(heard(), "the node is still asked").toEqual([
			{ WasTyped: { sha: SUM, session: SESSION } },
		]);
		expect(marks).toMatchObject([
			{ fired: 0, ref: SUM, why: "the node holds no mark of it" },
		]);
	});

	it("is said once for a line typed once, though the same words are then read from elsewhere", async () => {
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { typed, given, reads, ends } = session({ node: answer });

		await given(WORDS);
		await reads(WORDS);
		await ends();

		expect(typed).toHaveLength(1);
	});

	it("from a node before marks is read as that, said to the session once, and the line carried as before", async () => {
		answers["deep-1"] = BEYOND;
		await serves(fromBeforeMarks);
		const { pi, marks, put, given, ends } = session({ node: fromBeforeMarks });

		await given(WORDS);
		await given("and it has to start the cell itself");
		await ends();

		expect(put).toHaveLength(2);
		expect(marks).toMatchObject([
			{ fired: 0, why: "the node is from before it kept marks" },
			{ fired: 0, why: "the node is from before it kept marks" },
		]);
		const said = pi.recorded.sentWith.filter(
			({ message }) => message.customType === "line-node-older",
		);
		expect(said).toMatchObject([{ options: { triggerTurn: false } }]);
		expect(String(said[0]?.message.content)).toContain(
			"from before nodes kept marks of typed lines",
		);
	});

	describe("asked by the session a carried line reaches", () => {
		const held = () => readLines(join(root, "quests", QUEST)).lines;
		/** A line typed to another session on `machine`, as the mesh hands it over. */
		const carriedFrom = (machine: string) =>
			`Mesh message [5ebf6e0d] (finding) from T3RN01 to need:\n${lineNeedText({
				at: "2026-12-16T04:00:00.000Z",
				session: "session-b",
				address: "T3RN01",
				machine,
				how: "typed",
				words: WORDS,
			})}`;

		it("is kept beside the line where the line was typed on this machine and the node holds its mark", async () => {
			const answer = keepsMarks(thisMachine());
			const at = Date.parse("2026-12-16T04:00:00.400Z");
			answer({ Typed: { session: "session-b", sha: SUM, at } });
			await serves(answer);
			const { reads, ends } = session();

			await reads(carriedFrom(thisMachine()), "custom");
			await ends();

			expect(heard()).toEqual([
				{ WasTyped: { sha: SUM, session: "session-b" } },
			]);
			expect(held()).toMatchObject([
				{
					words: WORDS,
					node: {
						kind: "marked",
						mark: { at, session: "session-b", machine: thisMachine() },
					},
				},
			]);
		});

		it("is kept as the node not vouching where it holds no mark of the line", async () => {
			await serves(keepsMarks(thisMachine()));
			const { reads, ends } = session();

			await reads(carriedFrom(thisMachine()), "custom");
			await ends();

			expect(held()).toMatchObject([
				{
					words: WORDS,
					node: { kind: "unvouched", why: "the node holds no mark of it" },
				},
			]);
		});

		it("is never asked of a line typed on another machine, which is kept as that", async () => {
			await serves(keepsMarks(thisMachine()));
			const { reads } = session();

			await reads(carriedFrom("osprey"), "custom");

			expect(held()).toMatchObject([
				{ words: WORDS, node: { kind: "elsewhere", machine: "osprey" } },
			]);
			expect(heard(), "a node asks no other machine").toEqual([]);
		});
	});

	it("is kept beside a line that stays with the session it was typed to", async () => {
		answers["deep-1"] = '{"beyond": false, "about": ""}';
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { given, ends } = session({ node: answer });

		await given(WORDS);
		await ends();

		expect(readLines(join(root, "quests", QUEST)).lines).toMatchObject([
			{ words: WORDS, came: "within", node: { kind: "marked" } },
		]);
	});
});

describe("a pi no person types to", () => {
	it("is left alone where it is a subagent", () => {
		vi.stubEnv("SUBAGENT_RUN_ID", "run-1");
		const pi = fakePi();

		lineNeedsWorkflow(pi);

		expect(pi.recorded.handlers.size).toBe(0);
	});

	it("is left alone where it has no window and no host, as a script's run", async () => {
		answers["deep-1"] = BEYOND;
		const { reads, ends } = session({ hasUI: false });

		await reads(WORDS);
		await ends();

		expect(asked).toEqual([]);
	});
});
