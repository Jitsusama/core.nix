/**
 * A session that lands resting on an ask to its person reads, in the
 * one message laid for it, what ended with the session it was.
 *
 * The record a cut leaves names the jobs that died with a session and
 * the approvals its calls stood waiting on, and the job workflow said
 * them as a job's result, which begins a run. So a session carried
 * while it rested on an ask was laid its arrival line to begin no
 * run, and then began one all the same on the notice of its cut.
 *
 * Both workflows run here on one session, as they do in pi: what the
 * job workflow sends as a prompt is read back as pi reads a line.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import awayWorkflow from "../../../../extensions/away-workflow/index.ts";
import {
	endedRestingText,
	LANDED_RESTING_MESSAGE,
	landedRestingText,
} from "../../../../extensions/away-workflow/lands-resting.ts";
import jobWorkflow from "../../../../extensions/job-workflow/index.ts";
import { withSession } from "../../../../lib/core/session/index.ts";
import { machineAwayPath } from "../../../../lib/internal/away/machine.ts";
import { resetAway } from "../../../../lib/internal/away/state.ts";
import {
	CUT_OFF_ENTRY,
	type CutOff,
} from "../../../../lib/internal/session/cut-off-record.ts";
import {
	type KeptWant,
	keptWantsDir,
	writeKept,
} from "../../../../lib/internal/session/kept-wants.ts";
import { forgetWants } from "../../../../lib/internal/session/wants.ts";
import { fakePi } from "../../../support/fake-pi.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000c";
const ASK = "merge it now, or hold it for the release?";
const QUESTION: KeptWant = {
	kind: "question",
	said: ASK,
	asked: `The head is ready.\n\nNeeds you: ${ASK}`,
	since: new Date(Date.now() - 27 * 60_000).toISOString(),
};
/** What a node starts a session it carried with. */
const CARRIED =
	"[Automated message, no human input: pi-carry carried this session " +
	"here from kestrel.] Carry on from where you left off: " +
	"your plan's next open item.";
/** When the session ended, and when its call's panel first stood. */
const AT = Date.parse("2026-10-24T17:54:34.617Z");
const SINCE = AT - 83 * 60_000;
/** A cut while it rested, a job running. */
const JOBS: CutOff = {
	at: AT,
	running: false,
	jobs: [
		{ id: "j3", label: "build the image" },
		{ id: "j4", label: "pnpm test" },
	],
};
/** A cut mid-run, a call standing at an approval panel. */
const WAITED: CutOff = {
	at: AT,
	running: true,
	jobs: [],
	waited: [
		{ guard: "slack-send", title: "Send message to #ops", since: SINCE },
	],
};
/** A cut mid-run that names neither a job nor a wait. */
const RUN: CutOff = { at: AT, running: true, jobs: [] };

/** A message entry of `role`, as a log holds one. */
const message = (role: string, extra: Record<string, unknown> = {}) => ({
	type: "message",
	timestamp: new Date(AT).toISOString(),
	message: { role, content: [{ type: "text", text: "x" }], ...extra },
});

/** A log that rests on an answer, then the record `cut` its end left. */
const log = (cut: CutOff): unknown[] => [
	message("user"),
	message("assistant", { stopReason: "stop" }),
	{ type: "custom", customType: CUT_OFF_ENTRY, data: cut },
];

/** Both workflows on one session whose log is `branch`. */
function activate(branch: unknown[]) {
	const pi = fakePi();
	const ctx = {
		hasUI: true,
		cwd: "/work/live",
		isIdle: () => true,
		sessionManager: {
			getBranch: () => branch,
			getEntries: () => branch,
			getSessionId: () => SESSION,
		},
		ui: {
			setStatus: () => {},
			notify: () => {},
			theme: { fg: (_colour: string, text: string) => text },
		},
	};
	// In the order pi finds them, a folder's entries by name.
	awayWorkflow(pi);
	jobWorkflow(pi);
	const fire = async (name: string, event: unknown = {}) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get(name) ?? []) {
			answers.push(await withSession(SESSION, () => handler(event, ctx)));
		}
		return answers;
	};
	/** A line pi reads, and whether it began a run. */
	const reads = async (text: string, source = "interactive") => {
		const answers = await fire("input", { text, source });
		const held = answers.some(
			(answer) =>
				typeof answer === "object" &&
				answer !== null &&
				"action" in answer &&
				answer.action === "handled",
		);
		return held ? "no run" : "a run";
	};
	return {
		fire,
		reads,
		/** Each message laid for the next turn, by its words. */
		laid: () =>
			pi.recorded.sentWith
				.filter((one) => one.message.customType === LANDED_RESTING_MESSAGE)
				.filter((one) => one.options?.deliverAs === "nextTurn")
				.map((one) => String(one.message.content)),
		/**
		 * What each prompt the job workflow sent began, read as pi reads
		 * a line an extension sends.
		 */
		async prompts() {
			const began: string[] = [];
			for (const sent of pi.recorded.sentAsUser) {
				began.push(await reads(String(sent), "extension"));
			}
			return began;
		},
		/** Every word a program said to the session, laid or sent. */
		said: () =>
			[
				...pi.recorded.sentAsUser.map(String),
				...pi.recorded.sent.map((one) => String(one.content)),
			].join("\n"),
	};
}

let session: ReturnType<typeof activate>;

/** Start a session here whose log ends on `cut`, with `kept` standing. */
async function lands(cut: CutOff, kept: readonly KeptWant[] = [QUESTION]) {
	writeKept(SESSION, kept);
	session = activate(log(cut));
	await session.fire("session_start", { reason: "startup" });
}

/** What stands beside whatever is laid: the ask, and that it is the one ask. */
const ONE_ASK = `it rests on an ask to the person that stood as it returned and stands still, unanswered, as it was: «${ASK}». Nothing said it again. Where a later run ends with that ask still open, end on its line word for word, so it stays the one ask.`;

/** `text` as a pattern that matches it alone. */
const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** How often `text` holds `word`. */
const times = (text: string, word: string) => text.split(word).length - 1;

beforeEach(() => {
	// A session at a desk, whose notice waits on no node's word.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	vi.stubEnv("PI_SETTLE_FIRST", "off");
	forgetWants();
	rmSync(keptWantsDir(), { recursive: true, force: true });
	resetAway();
	rmSync(machineAwayPath(), { force: true });
});

afterEach(async () => {
	await session.fire("session_shutdown", { reason: "reload" });
	vi.useRealTimers();
	vi.unstubAllEnvs();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
	rmSync(keptWantsDir(), { recursive: true, force: true });
});

describe("a session that lands resting, its record naming jobs that ended", () => {
	it("begins no run, on its arrival line or on word of its cut", async () => {
		await lands(JOBS);

		expect(await session.reads(CARRIED)).toBe("no run");
		expect(await session.prompts()).toEqual([]);
	});

	it("reads each job that ended, by its label, in a message laid for it", async () => {
		await lands(JOBS);
		await session.reads(CARRIED);

		const laid = session.laid().join("\n");
		expect(laid).toContain("j3 (build the image)");
		expect(laid).toContain("j4 (pnpm test)");
		expect(laid).toContain(ASK);
	});

	it("is told of each job once, whichever word came first", async () => {
		await lands(JOBS);
		await session.reads(CARRIED);
		await session.reads(CARRIED);

		expect(times(session.said(), "build the image")).toBe(1);
		expect(times(session.said(), "pnpm test")).toBe(1);
	});

	it("is laid the notice beside its ask where it comes ahead of the arrival line", async () => {
		await lands(JOBS);

		const [first] = session.laid();
		expect(first).toMatch(
			/^This session ended at .*, when the machine stopped it rather than the person, while it waited on background work/,
		);
		expect(first).toContain(
			`\n\nThis session begins no run on that: ${ONE_ASK}`,
		);
		expect(endedRestingText("It ended.", ASK)).toBe(
			`It ended.\n\nThis session begins no run on that: ${ONE_ASK}`,
		);
	});

	it("is laid its arrival line after it as it always was, word for word", async () => {
		await lands(JOBS);
		await session.reads(CARRIED);

		expect(session.laid()).toHaveLength(2);
		expect(session.laid()[1]).toBe(landedRestingText(CARRIED, ASK));
	});
});

describe("a session that lands resting on a machine whose node may have regrown it", () => {
	beforeEach(() => {
		// The notice waits there for its node's word, so the line comes first.
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "/run/node/worker.sock");
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
	});

	it("reads its arrival line, its ask and what ended in the one laid message", async () => {
		await lands(JOBS);

		expect(await session.reads(CARRIED)).toBe("no run");
		vi.runOnlyPendingTimers();

		const [only, ...more] = session.laid();
		expect(more).toEqual([]);
		expect(only).toMatch(
			new RegExp(
				`^${escaped(landedRestingText(CARRIED, ASK))}\n\nThis session ended at .* These jobs died with it and will never report: j3 \\(build the image\\), j4 \\(pnpm test\\)\\.`,
			),
		);
		expect(await session.prompts()).toEqual([]);
	});

	it("reads an approval its call waited on in that one message, named once", async () => {
		await lands(WAITED);

		await session.reads(CARRIED);
		vi.runOnlyPendingTimers();

		expect(session.laid()).toHaveLength(1);
		expect(session.laid()[0]).toContain("asks the person nothing now");
		expect(times(session.said(), "Send message to #ops")).toBe(1);
		expect(await session.prompts()).toEqual([]);
	});
});

describe("a session that lands resting, its record naming an approval a call waited on", () => {
	it("begins no run, and reads the approval by its title", async () => {
		await lands(WAITED);

		expect(await session.reads(CARRIED)).toBe("no run");
		expect(await session.prompts()).toEqual([]);
		expect(session.laid().join("\n")).toContain('"Send message to #ops"');
	});

	it("reads that the approval asked before it ended does not stand now", async () => {
		await lands(WAITED);
		await session.reads(CARRIED);

		expect(session.laid().join("\n")).toContain("asks the person nothing now");
		expect(times(session.said(), "Send message to #ops")).toBe(1);
	});
});

describe("a session whose record names neither a job nor a wait", () => {
	it("is laid its arrival line as it always was, word for word", async () => {
		await lands(RUN);
		await session.reads(CARRIED);

		expect(session.laid()).toContain(landedRestingText(CARRIED, ASK));
	});

	it("is told of its cut run as it always was, which begins a run", async () => {
		await lands(RUN);

		expect(await session.prompts()).toEqual(["a run"]);
		expect(session.said()).toContain("mid-run, and nothing has resumed it");
	});
});

describe("a session that rests on no ask", () => {
	it("is told of its jobs as a job's result, which begins a run", async () => {
		await lands(JOBS, []);

		expect(await session.prompts()).toEqual(["a run"]);
		expect(session.laid()).toEqual([]);
		expect(times(session.said(), "build the image")).toBe(1);
	});
});
