/**
 * A steer whose words ask no turn (`"no_turn": true`) is handed to
 * its session with none: idle it starts no run, and in a run it waits
 * for no end of one. The words are the machine's, said as no talk of
 * the person's, and the session's next model call reads them: the log
 * then says so once a steer, and so does the talk the steer opened.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import {
	WORD,
	WORD_HEARD,
} from "../../../extensions/mesh-workflow/peer/no-turn.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
} from "../../../lib/internal/priority/typed.ts";
import {
	personsTypedLines,
	personWroteIn,
} from "../../../lib/internal/session/person-behind.ts";
import { onTurnEnd } from "../../../lib/internal/session/turn-end.ts";
import { letIn, turnAway } from "../../../lib/internal/session/turned-away.ts";
import { giveSteer, inboxOf } from "../../../lib/mesh/steer.ts";
import { isOthersSteerText } from "../../../lib/mesh/steer-whose.ts";
import { talkEvents } from "../../../lib/mesh/talk.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-no-turn";
const SAID = "The person put this off; it stands in his Later.";

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** One entry of a session's log, as far as these cases read it. */
interface Entry {
	readonly type: string;
	readonly id: string;
	readonly customType?: string;
	readonly content?: string;
	readonly details?: unknown;
	readonly data?: unknown;
	readonly message?: { readonly role: string; readonly stopReason?: string };
}

/** A session's log, which outlives the pi that wrote it. */
const newLog = (): Entry[] => [];

/**
 * A session over `log`, as pi keeps one: a custom message sent with
 * no turn is written at once where no run is under way, and once the
 * turn's results are in where one is.
 */
function sessionOver(log: Entry[], met: { idle: boolean; paused?: boolean }) {
	const root = mkdtempSync(join(tmpdir(), "steerer-no-turn-"));
	roots.push(root);
	const sent: unknown[] = [];
	const said: string[] = [];
	const reached: string[] = [];
	const pending: Entry[] = [];
	const lives = new Map<string, ((event: unknown, ctx: unknown) => void)[]>();
	const entry = (one: Omit<Entry, "id">): Entry => ({
		...one,
		id: `e${log.length + pending.length}`,
	});
	const ctx = {
		isIdle: () => met.idle,
		hasUI: false,
		sessionManager: { getBranch: () => log, getSessionId: () => SESSION },
	};
	const state = {
		peer: { addresses: [ADDRESS], session: SESSION },
		pausing: {
			act: () => reached.push("pausing.act"),
			talked: () => reached.push("pausing.talked"),
			ahead: () => undefined,
			paused: met.paused ?? false,
		},
		moving: { cancel: () => reached.push("moving.cancel") },
		talks: {
			opened: () => reached.push("talks.opened"),
			held: () => reached.push("talks.held"),
		},
		ctx,
		pi: {
			sendUserMessage: (_text: string, options?: unknown) => sent.push(options),
			sendMessage: (
				message: { customType: string; content: string; details?: unknown },
				options: unknown,
			) => {
				expect(options, "how pi is told to take it").toEqual({
					triggerTurn: false,
				});
				const one = entry({ type: "custom_message", ...message });
				(met.idle ? log : pending).push(one);
			},
			appendEntry: (customType: string, data: unknown) =>
				log.push(entry({ type: "custom", customType, data })),
			on: (name: string, handler: (event: unknown, ctx: unknown) => void) =>
				lives.set(name, [...(lives.get(name) ?? []), handler]),
			events: {
				// What says the person talked or answered, of all the bus hears.
				emit: (channel: string) => {
					if ([PERSON_TALKED, PERSON_ANSWERED].includes(channel))
						said.push(channel);
				},
				on: () => () => undefined,
			},
		},
		steering: undefined,
		steerRoot: undefined,
	};
	// The steerer is wired against the whole peer state; these are the
	// parts a machine's word reaches.
	const m = state as unknown as MeshState;
	const tell = (name: string, event: unknown = {}) => {
		for (const handler of lives.get(name) ?? []) handler(event, ctx);
	};
	// As the extension wires it: each turn's end goes to the steerer.
	const steerer = createSteerer(m);
	onTurnEnd(m.pi, steerer.wordsHeard);
	steerer.steer(root);
	tell("session_start");
	return {
		root,
		sent,
		said,
		reached,
		/** The session takes what waits in its inbox. */
		async look() {
			await m.steering?.look();
		},
		/**
		 * A model call ends as `stopReason` says and its results come in,
		 * where pi writes what it held for them; then the next call starts.
		 */
		turn(stopReason = "stop") {
			const answer = entry({
				type: "message",
				message: { role: "assistant", stopReason },
			});
			log.push(answer);
			tell("message_end", { message: answer.message });
			log.push(...pending.splice(0));
			tell("turn_start");
		},
		stop: () => m.steering?.stop(),
	};
}

/** The words handed over in `log`, each by its kind and what it keeps. */
const handedIn = (log: readonly Entry[]) =>
	log
		.filter((one) => one.type === "custom_message")
		.map((one) => [one.customType, one.details]);

/** What `log` says was heard, each by what it names. */
const heardIn = (log: readonly Entry[]) =>
	log
		.filter((one) => one.type === "custom" && one.customType === WORD_HEARD)
		.map((one) => one.data);

/** The stages the talk `id` has gone through under `root`. */
const stagesOf = (root: string, id: string) =>
	talkEvents(inboxOf(root, ADDRESS), id).map(({ stage }) => stage);

describe("a steer whose words ask no turn", () => {
	it("is handed to an idle session with no turn, as nobody's talk", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		const file = giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			no_turn: true,
		});
		await one.look();
		one.stop();

		expect(one.sent, "as a user's message, which begins a run").toEqual([]);
		expect(handedIn(log), "with no turn").toEqual([
			[WORD, { file, address: ADDRESS }],
		]);
		expect(one.said, "said on the bus, as the person's talk is").toEqual([]);
		expect(one.reached, "what a talk reaches").toEqual([]);
	});

	it("waits for no run's end where one is under way", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: false });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();
		one.stop();

		expect(one.sent, "after the run, as a turn of its own").toEqual([]);
		expect(handedIn(log), "written before the turn's results are in").toEqual(
			[],
		);
		one.turn();
		expect(handedIn(log), "written once they are").toHaveLength(1);
	});

	it("reads as the machine's, asking nothing, whomever its file claims", async () => {
		for (const from of ["machine", "joel", "person", undefined]) {
			const log = newLog();
			const one = sessionOver(log, { idle: true });
			giveSteerRaw(one.root, { text: SAID, from, no_turn: true });
			await one.look();
			one.stop();

			const text = log[0]?.content ?? "";
			expect(isOthersSteerText(text), `signed ${from}: not his`).toBe(true);
			expect(text, `signed ${from}`).toMatch(
				/^\[Automated message, no human input: said by this machine's mycelium node and asking no turn, not by the person, through this session's steer inbox\.\] /,
			);
			expect(text, `signed ${from}: the words whole`).toMatch(
				new RegExp(`\\n\\n${SAID.replace(/[.;]/g, "\\$&")}$`),
			);
			expect(one.said, `signed ${from}: no talk of the person's`).toEqual([]);
			expect(
				personsTypedLines(log, [], false),
				`signed ${from}: among the lines the person typed`,
			).toEqual([]);
			expect(
				personWroteIn(log, [], false),
				`signed ${from}: held as the person's writing`,
			).toBe(false);
		}
	});

	it("is handed to a session its person holds as to any, lifting nothing", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true, paused: true });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();
		one.stop();

		expect(handedIn(log)).toHaveLength(1);
		expect(one.reached, "what a talk reaches").toEqual([]);
	});

	it("is said heard once, by the first model call that read the words", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		const file = giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			id: "t1",
			no_turn: true,
		});
		await one.look();

		expect(heardIn(log), "before any call read them").toEqual([]);
		expect(stagesOf(one.root, "t1"), "before any call").toEqual(["delivered"]);

		one.turn();
		one.turn();
		one.stop();

		expect(heardIn(log), "one entry a steer").toEqual([{ file, id: "t1" }]);
		expect(stagesOf(one.root, "t1"), "the talk's record").toEqual([
			"delivered",
			"heard",
		]);
	});

	it("opens no talk where its writer gave no id", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		const file = giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			no_turn: true,
		});
		await one.look();
		one.turn();
		one.stop();

		expect(heardIn(log), "counted all the same").toEqual([{ file }]);
	});

	it("is not heard by a call that failed or was stopped", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();

		one.turn("error");
		one.turn("aborted");
		expect(heardIn(log), "by a call that read nothing").toEqual([]);

		one.turn();
		one.stop();
		expect(heardIn(log), "by the call that did").toHaveLength(1);
	});

	it("is heard by the round after the one it was handed into", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: false });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();

		one.turn();
		expect(heardIn(log), "by the round whose results it came after").toEqual(
			[],
		);

		one.turn();
		one.stop();
		expect(heardIn(log), "by the next").toHaveLength(1);
	});

	it("is kept across the session's restart until read", async () => {
		const log = newLog();
		const before = sessionOver(log, { idle: true });
		const file = giveSteerRaw(before.root, {
			text: SAID,
			from: "machine",
			no_turn: true,
		});
		await before.look();
		before.stop();

		// A pi started again on the same log, which holds the words.
		const after = sessionOver(log, { idle: true });
		after.turn();
		expect(heardIn(log), "by the start that read them").toEqual([{ file }]);

		// And one started after that says nothing again.
		const later = sessionOver(log, { idle: true });
		later.turn();
		later.stop();
		after.stop();
		expect(heardIn(log), "once a steer, however many starts").toHaveLength(1);
	});

	it("is kept out of a log its session is leaving, and its talk says why", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			id: "t2",
			no_turn: true,
		});
		turnAway(SESSION, "This session was carried to osprey.", "open");
		try {
			await one.look();
		} finally {
			letIn(SESSION);
			one.stop();
		}

		expect(handedIn(log), "handed over").toEqual([]);
		const lines = talkEvents(inboxOf(one.root, ADDRESS), "t2");
		expect(lines.map(({ stage }) => stage)).toEqual(["delivered", "failed"]);
		expect(lines[1]).toMatchObject({
			why: "This session was carried to osprey.",
		});
	});

	// Pins: what stood before, and stands beside it.
	it("leaves the machine's words without it a turn of their own", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		giveSteerRaw(one.root, { text: SAID, from: "machine" });
		await one.look();
		one.stop();

		expect(one.sent, "as a turn").toEqual([undefined]);
		expect(handedIn(log), "with no turn").toEqual([]);
	});
});

/**
 * Lay a steer as its writer does, in the wire's own keys, which
 * `giveSteer` takes as the reader names them; answers the file's name.
 */
function giveSteerRaw(root: string, said: Record<string, unknown>): string {
	return giveSteer(root, ADDRESS, said as Parameters<typeof giveSteer>[2]);
}
