/**
 * Words that ask no turn, handed to a session whose process ends
 * before pi wrote them, are handed over again by the start that
 * follows, from what the log kept as their steer came: once, and said
 * heard only once a model call has read them. So a session begun
 * again from outside reads its starter's words in the first run after
 * it, beside what it is told of the cut-off.
 *
 * Seen once: a session standing in an approval panel was begun again;
 * its starter's words (the person is away, do not make that call
 * again) reached it after the run its cut-off notice began, and the
 * model made the call again before it read them.
 */
import { EventEmitter } from "node:events";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	WORD,
	WORD_KEPT,
} from "../../../extensions/mesh-workflow/peer/no-turn.ts";
import { isAutomatedText } from "../../../lib/internal/automated.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import {
	type BeginAgainAsk,
	offerBeginAgain,
	withdrawBeginAgain,
} from "../../../lib/internal/reload/begin-again.ts";
import { personsTypedLines } from "../../../lib/internal/session/person-behind.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { isOthersSteerText } from "../../../lib/mesh/steer-whose.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { activate } from "../job-workflow/support/cut-off-session.ts";
import {
	ADDRESS,
	type Entry,
	giveSteerRaw,
	handedIn,
	heardIn,
	newLog,
	removeRoots,
	SESSION,
	sessionOver,
	stagesOf,
	wordsIn,
} from "./support/no-turn-session.ts";

/** The cell that begins the session again, and says why first. */
const STARTER = "D4E5F6";
const SAID = "The person is away: do not make that call again.";

/** The line the person typed before the run that stood in a panel. */
const TYPED = "Put the change up.";

/** Where a worker machine's environment names its node's socket. */
const SOCKET = "/run/skiff/worker.sock";

afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
	withdrawBeginAgain();
	removeRoots();
});

/** The starter's words, as a steer that asks no turn. */
const words = (extra: Record<string, unknown> = {}) => ({
	text: SAID,
	from: STARTER,
	no_turn: true,
	...extra,
});

/** The files of the words `log` keeps for a start to hand over again. */
const keptIn = (log: readonly Entry[]) =>
	log
		.filter((one) => one.type === "custom" && one.customType === WORD_KEPT)
		.map((one) => (isRecord(one.data) ? one.data.file : undefined));

/** A log that stops on a tool call, as a session standing in a panel leaves it. */
function logInAPanel(): Entry[] {
	const at = "2026-10-24T17:54:34.617Z";
	const message = (role: string, stopReason?: string) => ({
		type: "message",
		id: role,
		timestamp: at,
		message: { role, stopReason, content: [{ type: "text", text: TYPED }] },
	});
	return [message("user"), message("assistant", "toolUse")];
}

/**
 * A process in a run takes the starter's words and ends before the
 * turn's results are written. Answers the inboxes and the steer's file.
 */
async function endedHoldingWords(log: Entry[], id?: string) {
	const before = sessionOver(log, { idle: false });
	const file = giveSteerRaw(before.root, words(id ? { id } : {}));
	await before.look();
	before.stop();
	return { root: before.root, file };
}

describe("words that ask no turn, handed into a run whose process ends", () => {
	it("are lost to pi, which held them for the turn's results", async () => {
		const log = newLog();
		await endedHoldingWords(log);

		expect(handedIn(log), "written by pi before it ended").toEqual([]);
	});

	it("are handed over again by the start that follows, and heard once a call reads them", async () => {
		const log = newLog();
		const { root, file } = await endedHoldingWords(log, "t1");

		const after = sessionOver(log, { idle: true, root });

		expect(handedIn(log), "by the start, from what the log kept").toEqual([
			[WORD, { file, address: ADDRESS, id: "t1", again: true }],
		]);
		expect(wordsIn(log)[0], "the words whole, as they were said").toMatch(
			new RegExp(
				`^\\[Automated message, no human input: said by ${STARTER} and asking no turn, not by the person, through this session's steer inbox\\.\\] .*\\n\\n${SAID.replace(/[.:]/g, "\\$&")}$`,
			),
		);
		expect(heardIn(log), "before any call read them").toEqual([]);
		expect(stagesOf(root, "t1"), "before any call").toEqual(["delivered"]);

		after.turn();
		after.stop();

		expect(heardIn(log), "by the call that read them").toEqual([
			{ file, id: "t1" },
		]);
		expect(stagesOf(root, "t1")).toEqual(["delivered", "heard"]);
	});

	it("are handed over again once, however many starts follow", async () => {
		const log = newLog();
		const { root } = await endedHoldingWords(log);

		sessionOver(log, { idle: true, root }).stop();
		const later = sessionOver(log, { idle: true, root });
		later.turn();
		later.stop();
		sessionOver(log, { idle: true, root }).stop();

		expect(handedIn(log), "one message, whichever start reads it").toHaveLength(
			1,
		);
		expect(heardIn(log)).toHaveLength(1);
	});

	it("are handed over by the next start where that one ends holding them too", async () => {
		const log = newLog();
		const { root } = await endedHoldingWords(log);

		// A start whose first run was under way as it handed them over.
		sessionOver(log, { idle: false, root }).stop();
		expect(handedIn(log), "written by the start that ended").toEqual([]);

		sessionOver(log, { idle: true, root }).stop();
		expect(handedIn(log), "by the start after it").toHaveLength(1);
	});

	it("are left to the pi that holds them where it only reloads", async () => {
		const log = newLog();
		const before = sessionOver(log, { idle: false });
		giveSteerRaw(before.root, words());
		await before.look();

		// At rest, so a second handing would be written at once.
		const reloaded = sessionOver(log, {
			idle: true,
			root: before.root,
			reason: "reload",
		});
		expect(handedIn(log), "a second time, beside pi's own").toEqual([]);

		before.turn();
		reloaded.stop();
		before.stop();
		expect(handedIn(log), "by pi, as the turn's results came").toHaveLength(1);
	});

	it("are not handed over again where pi wrote them before it ended", async () => {
		const log = newLog();
		const before = sessionOver(log, { idle: false });
		giveSteerRaw(before.root, words());
		await before.look();
		before.turn("toolUse");
		before.stop();

		sessionOver(log, { idle: true, root: before.root }).stop();

		expect(handedIn(log), "what pi wrote, alone").toHaveLength(1);
	});

	it("are handed over all the same where the log can't keep them", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true, logRefuses: true });
		giveSteerRaw(one.root, words());
		await one.look();
		one.stop();

		expect(keptIn(log), "kept by a log that refuses").toEqual([]);
		expect(wordsIn(log), "handed over").toHaveLength(1);
	});

	it("are not handed over again where they came to a session at rest", async () => {
		const log = newLog();
		const before = sessionOver(log, { idle: true });
		giveSteerRaw(before.root, words());
		await before.look();
		before.stop();

		sessionOver(log, { idle: true, root: before.root }).stop();

		expect(handedIn(log), "what pi wrote at once, alone").toHaveLength(1);
	});
});

describe("a starter's words sent before its ask to begin again", () => {
	/** A session in a run whose seat's follower notes what the log kept as it is asked. */
	function seatInARun() {
		const log = newLog();
		const one = sessionOver(log, { idle: false });
		const asked: { ask: BeginAgainAsk; kept: unknown[] }[] = [];
		offerBeginAgain({
			ask: (ask) => asked.push({ ask, kept: keptIn(log) }),
		});
		return { one, asked };
	}

	it("are in the log's keeping by the time the seat's follower is asked", async () => {
		const { one, asked } = seatInARun();
		// Each says when, the words the earlier, as their sender writes
		// them: two put in one millisecond are then taken in that order.
		const now = Date.now();
		const at = (ms: number) => new Date(now + ms).toISOString();
		const said = giveSteerRaw(one.root, words({ at: at(0) }));
		giveSteerRaw(one.root, { act: "again", from: STARTER, at: at(1) });
		await one.look();
		one.stop();

		expect(asked.map(({ ask }) => ask.by)).toEqual([STARTER]);
		expect(asked[0]?.kept, "kept before the process may leave").toEqual([said]);
	});

	it("are taken first where both were put in one millisecond, by the time each says", async () => {
		const { one, asked } = seatInARun();
		const now = Date.now();
		const inbox = inboxOf(one.root, ADDRESS);
		mkdirSync(inbox, { recursive: true });
		const put = (name: string, steer: Record<string, unknown>) =>
			writeFileSync(join(inbox, name), JSON.stringify(steer));
		// The ask first by name, as random hex may leave it.
		put(`${now}-00000000.json`, {
			act: "again",
			from: STARTER,
			at: new Date(now + 1).toISOString(),
		});
		put(`${now}-ffffffff.json`, words({ at: new Date(now).toISOString() }));
		await one.look();
		one.stop();

		expect(asked[0]?.kept, "the words, before the ask").toEqual([
			`${now}-ffffffff.json`,
		]);
	});
});

describe("the first run after a session is begun again", () => {
	/** Let what was put off a tick run. */
	const tick = () => new Promise((resolve) => setImmediate(resolve));

	/**
	 * The session started again on a worker machine over `log`, its
	 * mesh and its job workflow on one bus, up to the first look at its
	 * inboxes: what its log holds then, and what it was told by then.
	 * Its extensions are starting still, which is what the look waits on.
	 */
	async function begunAgain(log: Entry[], root?: string) {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, SOCKET);
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
		const jobs = activate(log, new EventEmitter(), SESSION);
		await jobs.fire("session_start", { reason: "startup" });
		const mesh = sessionOver(log, {
			idle: true,
			bus: jobs.events,
			root,
			starting: true,
		});
		return { jobs, mesh };
	}

	/**
	 * Every extension has started, so the first look is made and ends,
	 * and the notice held for it is said, with no time passed.
	 */
	async function firstLook(
		jobs: { said: string[] },
		mesh: { started: () => void },
	) {
		mesh.started();
		await vi.waitFor(async () => {
			await tick();
			expect(jobs.said, "the cut-off notice").toHaveLength(1);
		});
	}

	/** What the model reads as the notice begins its run. */
	function readByFirstCall(log: Entry[], notice: string | undefined) {
		const told = {
			type: "message",
			id: "told",
			timestamp: new Date().toISOString(),
			message: { role: "user", content: [{ type: "text", text: notice }] },
		};
		return [...log, told];
	}

	it("shows the model the starter's words and the cut-off notice in one turn, neither as the person's", async () => {
		const log = logInAPanel();
		const { root } = await endedHoldingWords(log);

		const { jobs, mesh } = await begunAgain(log, root);
		expect(wordsIn(log), "in the log before any run begins").toHaveLength(1);
		expect(jobs.said, "the notice, held for the first look").toEqual([]);

		await firstLook(jobs, mesh);
		mesh.stop();

		const [notice] = jobs.said;
		expect(notice).toMatch(/mid-run, and nothing has resumed it since/);
		expect(isAutomatedText(notice ?? ""), "the notice: the machine's").toBe(
			true,
		);
		const [said] = wordsIn(log);
		expect(isOthersSteerText(said ?? ""), "the words: a cell's").toBe(true);
		expect(said).toContain(`said by ${STARTER} and asking no turn`);
		expect(said).toContain(SAID);
		expect(
			personsTypedLines(readByFirstCall(log, notice), [], false).map(
				({ text }) => text,
			),
			"the lines the person typed: the one before the panel",
		).toEqual([TYPED]);
	});

	it("shows both where the words still waited in its inbox as it started", async () => {
		const log = logInAPanel();
		const { jobs, mesh } = await begunAgain(log);
		giveSteerRaw(mesh.root, words());

		for (let turn = 0; turn < 5; turn += 1) await tick();
		expect(jobs.said, "before its inboxes are read").toEqual([]);
		await firstLook(jobs, mesh);
		mesh.stop();

		expect(wordsIn(log), "written before the notice began its run").toEqual([
			expect.stringContaining(SAID),
		]);
		expect(jobs.said[0]).toMatch(/mid-run, and nothing has resumed it since/);
	});
});
