/**
 * A session reads its own finished calls for pains: each is a line in
 * the machine's file, the session whose call makes a pain sore is told
 * once, and what it then sends says the pain was put to the network.
 * The seeded case is a pull request's description refused for its
 * shape, which one cloud machine's sessions met 93 times in ten days
 * of December 2026 with nobody told.
 */

import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import ownPainWorkflow from "../../../extensions/own-pain-workflow/index.ts";
import { registerOwnPain } from "../../../extensions/own-pain-workflow/reading.ts";
import { SORE_MESSAGE } from "../../../extensions/own-pain-workflow/telling.ts";
import { painsFolder } from "../../../lib/internal/pain/kept.ts";
import { markKept } from "../../../lib/internal/pain/sore.ts";
import {
	BODY_SIGN,
	BODY_WORDS,
	painsIn,
} from "../../lib/internal/pain/support/seeded.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";

/** The answer the seeded refusal gives. */
const BODY_REFUSED =
	"⊘ This pull request body is not yet in the shape the github-pr-format skill\nsets for a reader who will not open the diff.";

/** pi's event for a call that ran and ended. */
const ended = (toolName: string, text: string, isError = false) => ({
	type: "tool_execution_end",
	toolCallId: "call-1",
	toolName,
	result: { content: [{ type: "text", text }] },
	isError,
	durationMs: 12,
});

/** A guard's refusal that opens with no mark, answered before the tool ran. */
const SLEEP_REFUSED =
	"A sleep of 120 s holds this session and hears nothing meanwhile.";

/** What a session is, where a case wants it other than mid-run with a mesh. */
interface Shape {
	readonly tools?: readonly string[];
	/** Whether its run has ended, as pi says it. */
	readonly idle?: boolean;
	/** Whether its run is being stopped. */
	readonly stopping?: boolean;
	/** Whether pi refuses its messages, as a pi the session replaced does. */
	readonly deaf?: boolean;
}

/** A session with the reading on it. */
function session(id: string, shape: Shape = {}) {
	const tools = shape.tools ?? ["bash", "mesh_send"];
	const pi = fakePi({
		getActiveTools: () => [...tools],
		...(shape.deaf && {
			sendMessage: () => {
				throw new Error("stale");
			},
		}),
	});
	const reading = registerOwnPain(pi);
	const ctx = {
		sessionManager: { getSessionId: () => id },
		isIdle: () => shape.idle === true,
		signal: { aborted: shape.stopping === true },
	};
	/** pi saying `event`, back as soon as its handlers answer. */
	const hears = async (name: string, event: unknown) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get(name) ?? []) {
			answers.push(await handler(event, ctx));
		}
		return answers;
	};
	/** pi saying `event`, back once whatever it started is kept. */
	const says = async (name: string, event: unknown) => {
		const answers = await hears(name, event);
		await reading.counted();
		return answers;
	};
	return {
		pi,
		hears,
		says,
		counted: () => reading.counted(),
		/** The seeded refusal, met by this session. */
		refused: () =>
			says("tool_execution_end", ended("review_offer", BODY_REFUSED)),
		/** This session sending `text` by mesh_send, answered `answer`. */
		sends: (text: string, answer = "Sent as Q7BIQQ: 12:02 [428c19fc]") =>
			says("tool_result", {
				type: "tool_result",
				toolCallId: "call-2",
				toolName: "mesh_send",
				input: { intent: "question", to: "need", text },
				content: [{ type: "text", text: answer }],
				details: answer.startsWith("Sent")
					? { sent: true, reached: ["PPXNM0"] }
					: { sent: false },
				isError: false,
			}),
		/** What this session was told, each as its words. */
		told: () =>
			pi.recorded.sent
				.filter((message) => message.customType === SORE_MESSAGE)
				.map((message) => String(message.content)),
	};
}

const root = scratchFolder("own-pain-reading-");
beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(new Date("2026-12-16T12:00:00.000Z"));
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

describe("the seeded case", () => {
	it("a refusal five calls meet in a day is told to the fifth's session, once", async () => {
		const sessions = ["a", "b", "c", "d", "e", "f"].map((id) => session(id));

		for (const { refused } of sessions) await refused();

		expect(painsIn(painsFolder())).toEqual(
			["a", "b", "c", "d", "e", "f"].map((id) => ({
				kind: "refused",
				tool: "review_offer",
				words: BODY_WORDS,
				sign: BODY_SIGN,
				at: "2026-12-16T12:00:00.000Z",
				session: id,
			})),
		);
		expect(sessions.map(({ told }) => told().length)).toEqual([
			0, 0, 0, 0, 1, 0,
		]);
		expect(sessions[4]?.told()[0]).toBe(
			[
				"Found by this machine's own count, with nobody watching: `review_offer` has now refused a call the same way 5 times in 5 sessions here in the last 24 hours, opening «⊘ This pull request body is». The call of yours that just ended was one of them, and its answer says it whole.",
				"",
				"The newest of them, by when, session and how each opened:",
				"  12:00Z  a  ⊘ This pull request body is",
				"  12:00Z  b  ⊘ This pull request body is",
				"  12:00Z  c  ⊘ This pull request body is",
				"  12:00Z  d  ⊘ This pull request body is",
				"  12:00Z  e  ⊘ This pull request body is",
				"",
				`So that a cell mends the cause rather than each session paying for it again, put it to the network now, once, and then carry on with your own work: mesh_send with \`to\` need, \`intent\` question and \`about\` saying in a few words of the work what refused and what it holds to. In the text say what was asked for, what it answered and how often, as above; ask whether the cell takes it; and keep the line \`${BODY_SIGN}\` in it, by which this count knows the pain was put. If it comes back «Not sent», say it once more with other words in \`about\`. Mend it yourself only where it is your own hypha's work. You are told of this pain once.`,
			].join("\n"),
		);
	});

	it("the told session's send that names the pain is kept as its put", async () => {
		const sessions = ["a", "b", "c", "d", "e"].map((id) => session(id));
		for (const { refused } of sessions) await refused();
		vi.setSystemTime(new Date("2026-12-16T12:02:00.000Z"));

		await sessions[4]?.sends(
			`review_offer refused a description's shape 5 times today. ${BODY_SIGN}`,
		);

		expect((await markKept(painsFolder(), BODY_SIGN))?.put).toEqual({
			at: "2026-12-16T12:02:00.000Z",
			session: "e",
			to: ["PPXNM0"],
		});
	});
});

describe("what is told, and how", () => {
	it("tells within the run, starting no turn of its own", async () => {
		const one = session("a");

		for (let met = 0; met < 5; met++) await one.refused();

		expect(one.pi.recorded.sentWith).toEqual([
			{
				message: expect.objectContaining({
					customType: SORE_MESSAGE,
					display: true,
					details: { sign: BODY_SIGN },
				}),
				options: { deliverAs: "steer" },
			},
		]);
	});

	it("says a tool that failed as failed", async () => {
		const one = session("a");

		for (let met = 0; met < 5; met++) {
			await one.says(
				"tool_execution_end",
				ended("search", "The search index is not reachable: no token.", true),
			);
		}

		expect(one.told()[0]).toContain(
			"`search` has now failed the same way 5 times in 1 session here",
		);
		expect(one.told()[0]).toContain("what failed and what it holds to");
	});

	it("tells no session whose run ended before its call was counted", async () => {
		const sessions = ["a", "b", "c", "d"].map((id) => session(id));
		for (const { refused } of sessions) await refused();
		const ended = session("e", { idle: true });

		await ended.refused();

		expect(ended.told()).toEqual([]);
		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([]);
		const next = session("f");
		await next.refused();
		expect(next.told()).toHaveLength(1);
	});

	it("unmakes a telling pi refused to carry, and tells the next session", async () => {
		const sessions = ["a", "b", "c", "d"].map((id) => session(id));
		for (const { refused } of sessions) await refused();

		await session("e", { deaf: true }).refused();

		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([]);
		const next = session("f");
		await next.refused();
		expect(next.told()).toHaveLength(1);
	});

	it("tells no session that holds no way to put a need", async () => {
		const alone = session("a", { tools: ["bash"] });

		for (let met = 0; met < 6; met++) await alone.refused();

		expect(alone.told()).toEqual([]);
		expect(painsIn(painsFolder())).toHaveLength(6);

		const meshed = session("b");
		await meshed.refused();

		expect(meshed.told()).toHaveLength(1);
	});
});

describe("what a told session does next", () => {
	/** Five sessions met the seeded refusal, and `e` was told. */
	async function eTold() {
		const sessions = ["a", "b", "c", "d", "e"].map((id) => session(id));
		for (const { refused } of sessions) await refused();
		const told = sessions[4];
		if (told === undefined) throw new Error("no fifth session");
		return told;
	}

	it("gives the telling back where its run ends with nothing put", async () => {
		const told = await eTold();

		await told.says("agent_end", { type: "agent_end" });

		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "e", back: true },
		]);
		const next = session("f");
		await next.refused();
		expect(next.told()).toHaveLength(1);
	});

	it("gives nothing back once it put the pain", async () => {
		const told = await eTold();
		await told.sends(`A need. ${BODY_SIGN}`);

		await told.says("agent_end", { type: "agent_end" });

		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "e" },
		]);
	});

	it("takes a send that went to nobody as no put, and reads it as a pain", async () => {
		const told = await eTold();
		const lost = "Not sent: no live cell within three ties works on it.";

		// The mesh answers a send that reached nobody as an error.
		await told.says("tool_result", {
			type: "tool_result",
			toolCallId: "call-2",
			toolName: "mesh_send",
			input: { intent: "question", to: "need", text: `A need. ${BODY_SIGN}` },
			content: [{ type: "text", text: lost }],
			details: { sent: false },
			isError: true,
		});
		await told.says("tool_execution_end", ended("mesh_send", lost, true));

		expect((await markKept(painsFolder(), BODY_SIGN))?.put).toBeUndefined();
		expect(painsIn(painsFolder()).at(-1)).toMatchObject({
			kind: "refused",
			tool: "mesh_send",
			words: "Not sent: no live cell within",
		});
	});

	it("takes a cell that was refused its start as no put", async () => {
		const told = await eTold();

		// A refused start is answered with the mark for no and no error.
		await told.says("tool_result", {
			type: "tool_result",
			toolCallId: "call-3",
			toolName: "mesh_sprout",
			input: { words: `Mend what refuses descriptions. ${BODY_SIGN}` },
			content: [
				{ type: "text", text: "⊘ Nothing was sprouted: no node answers." },
			],
			details: {},
			isError: false,
		});

		expect((await markKept(painsFolder(), BODY_SIGN))?.put).toBeUndefined();
	});

	it("takes a cell started for the pain as its put", async () => {
		const told = await eTold();

		await told.says("tool_result", {
			type: "tool_result",
			toolCallId: "call-3",
			toolName: "mesh_sprout",
			input: { words: `Mend what refuses descriptions. ${BODY_SIGN}` },
			content: [{ type: "text", text: "Sprouted on kestrel." }],
			details: {},
			isError: false,
		});

		expect((await markKept(painsFolder(), BODY_SIGN))?.put).toEqual({
			at: "2026-12-16T12:00:00.000Z",
			session: "e",
			to: [],
		});
	});

	it("gives back at the session's end, which waits for it", async () => {
		const told = await eTold();

		await told.hears("session_shutdown", {
			type: "session_shutdown",
			reason: "quit",
		});

		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "e", back: true },
		]);
	});

	it("holds no reload up for what is still being kept", async () => {
		const told = await eTold();

		await told.hears("session_shutdown", {
			type: "session_shutdown",
			reason: "reload",
		});

		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "e" },
		]);
		await told.counted();
		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "e", back: true },
		]);
	});
});

describe("what it leaves alone", () => {
	it("answers every event with nothing, and keeps no call that went as asked", async () => {
		const one = session("a");

		const answers = [
			...(await one.says("tool_execution_end", ended("bash", "ok"))),
			...(await one.says(
				"tool_execution_end",
				ended("bash", "1 test failed", true),
			)),
			...(await one.refused()),
			...(await one.sends("No pain named here.")),
			...(await one.says("agent_end", { type: "agent_end" })),
		];

		expect(answers).toEqual([
			undefined,
			undefined,
			undefined,
			undefined,
			undefined,
		]);
		expect(painsIn(painsFolder())).toHaveLength(1);
		expect(one.pi.recorded.entries).toEqual([]);
		expect(one.pi.recorded.sent).toEqual([]);
	});

	it("makes no call wait on its file", async () => {
		const one = session("a");

		await one.hears("tool_execution_end", ended("review_offer", BODY_REFUSED));

		// The handler has answered, and nothing is on disk yet.
		expect(painsIn(painsFolder())).toEqual([]);
		await one.counted();
		expect(painsIn(painsFolder())).toHaveLength(1);
	});

	it("reads a call with no duration as one that never ran", async () => {
		const one = session("a");
		const unrun = {
			type: "tool_execution_end",
			toolCallId: "call-1",
			toolName: "bash",
			result: { content: [{ type: "text", text: SLEEP_REFUSED }] },
			isError: true,
		};

		await one.says("tool_execution_end", unrun);
		// The same answer from a bash that ran is the work's own.
		await one.says("tool_execution_end", { ...unrun, durationMs: 12 });

		expect(painsIn(painsFolder())).toEqual([
			expect.objectContaining({ kind: "refused", tool: "bash" }),
		]);
	});

	it("keeps nothing of a call that ended as its run was being stopped", async () => {
		const one = session("a", { stopping: true });

		await one.says(
			"tool_execution_end",
			ended("browser_go", "The browser call was stopped.", true),
		);

		expect(painsIn(painsFolder())).toEqual([]);
	});

	it("breaks no call where its file can't be kept or its session can't say who it is", async () => {
		vi.stubEnv("XDG_STATE_HOME", "/dev/null/nowhere");
		const one = session("a");
		await expect(one.refused()).resolves.toEqual([undefined]);

		const pi = fakePi({ getActiveTools: () => ["mesh_send"] });
		registerOwnPain(pi);
		const stale = {
			sessionManager: {
				getSessionId: () => {
					throw new Error("stale");
				},
			},
			get signal(): never {
				throw new Error("stale");
			},
		};
		for (const handler of pi.recorded.handlers.get("tool_execution_end") ??
			[]) {
			expect(
				await handler(ended("review_offer", BODY_REFUSED), stale),
			).toBeUndefined();
		}
	});

	it("registers no tool and no command", () => {
		const pi = fakePi();

		ownPainWorkflow(pi);

		expect(pi.recorded.tools).toEqual([]);
		expect(pi.recorded.commands.size).toBe(0);
		expect([...pi.recorded.handlers.keys()].sort()).toEqual([
			"agent_end",
			"session_shutdown",
			"tool_execution_end",
			"tool_result",
		]);
	});
});
