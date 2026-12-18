/**
 * A start's first look at its steer inboxes is made as soon as a turn
 * it asks can be asked, and waits on no clock: once every extension
 * has started and the start has read whether a pause was left, and
 * beside no first prompt of pi's. On 18 December 2026 it was made
 * three seconds into every start, so a parked session a steer woke
 * took that steer three seconds after its pi was up.
 */
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { runStarted } from "../../../lib/internal/session/first-prompt.ts";
import { giveSteer, inboxOf } from "../../../lib/mesh/steer.ts";

// What a start's read of what was left waits on, where a case holds it
// open: the look takes an inbox by another read, which this holds none of.
const reading = vi.hoisted(() => ({
	held: undefined as Promise<void> | undefined,
}));
vi.mock("../../../lib/mesh/steer.ts", async (original) => {
	const real = await original<typeof import("../../../lib/mesh/steer.ts")>();
	return {
		...real,
		waitingSteers: async (inbox: string) => {
			await reading.held;
			return real.waitingSteers(inbox);
		},
	};
});

const ADDRESS = "A1B2C3";

/** What a cell wrote for the session while it was parked. */
const WORDS = "carry on with the lock";

/** What reached the session as a line of its person's, and how. */
type Sent = [text: string, options: { deliverAs?: string } | undefined];

/** One turn of the loop, where what was put off a turn runs. */
const loopTurn = () => new Promise((next) => setImmediate(next));

/**
 * More turns of the loop, each with a trip to the disk, than any look
 * at an inbox here takes: for showing that none was made.
 */
async function loopTurns(): Promise<void> {
	for (let turn = 0; turn < 40; turn += 1) {
		await stat(tmpdir());
		await loopTurn();
	}
}

/**
 * A peer's state as far as a first look reaches, with what pausing was
 * told kept in the order it was told, and pi's session events to tell.
 */
function session() {
	const sent: Sent[] = [];
	const told: string[] = [];
	const lives = new Map<string, (() => void)[]>();
	const run = { idle: true };
	const state = {
		peer: { addresses: [ADDRESS], session: "s-first-look" },
		pausing: {
			act: (act: string) => told.push(`took ${act}`),
			talked: () => undefined,
			ahead: (waits: boolean) => told.push(waits ? "a pause waits" : "none"),
		},
		moving: { cancel: () => undefined },
		talks: { opened: () => undefined },
		ctx: {
			isIdle: () => run.idle,
			hasUI: false,
			sessionManager: { getSessionId: () => "s-first-look" },
		},
		pi: {
			sendUserMessage: (text: string, options?: { deliverAs?: string }) =>
				sent.push([text, options]),
			sendMessage: () => undefined,
			on: (name: string, handler: () => void) =>
				lives.set(name, [...(lives.get(name) ?? []), handler]),
			events: createEventBus(),
		},
		steering: undefined,
		steerRoot: undefined,
	};
	// The steerer is wired against the whole peer state; these are the
	// parts a first look reaches.
	const m = state as unknown as MeshState;
	const tell = (name: string) => {
		for (const handler of lives.get(name) ?? []) handler();
	};
	return {
		m,
		sent,
		told,
		run,
		steerer: createSteerer(m),
		/** Every extension's start has finished, as pi says it. */
		started: () => tell("resources_discover"),
		ended: () => tell("session_shutdown"),
	};
}

let roots: string[] = [];

/** A folder of inboxes holding `steers` for the session, in order. */
function inboxes(...steers: Parameters<typeof giveSteer>[2][]): string {
	const root = mkdtempSync(join(tmpdir(), "steerer-first-look-"));
	roots.push(root);
	for (const steer of steers) giveSteer(root, ADDRESS, steer);
	return root;
}

/** How many steers still wait in the session's inbox under `root`. */
const waiting = (root: string) =>
	readdirSync(inboxOf(root, ADDRESS)).filter((name) => name.endsWith(".json"))
		.length;

const argv = process.argv;

beforeEach(() => {
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("agentic-harness.pi/first-prompt")
	];
	// No clock moves in any case here: a look that waited on one, as it
	// did for three seconds until 18 December 2026, is never made.
	vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "setInterval"] });
	// A start handed no words, as a wake from a park is.
	process.argv = ["node", "pi", "--session", "01a1"];
});

afterEach(() => {
	reading.held = undefined;
	process.argv = argv;
	vi.restoreAllMocks();
	vi.useRealTimers();
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** pi was started with words of its own a second ago, no run begun yet. */
function firstPromptOnItsWay(): void {
	process.argv = ["node", "pi", "--session", "01a1", "--", "Carry on"];
	vi.spyOn(process, "uptime").mockReturnValue(1);
}

describe("a start's first look at its steer inboxes", () => {
	it("is made once every extension has started, with no time passed, and asks its turn", async () => {
		const { m, sent, steerer, started } = session();
		const root = inboxes({ text: WORDS, from: "7M6JKG" });

		steerer.steer(root);
		started();
		await vi.waitFor(async () => {
			await loopTurn();
			expect(sent).toHaveLength(1);
		});
		m.steering?.stop();

		expect(sent[0]?.[0]).toContain(WORDS);
		// pi reads followUp only into a run, and begins a turn with words that meet none.
		expect(sent[0]?.[1], "a turn of its own, the session idle").toEqual({
			deliverAs: "followUp",
		});
		expect(waiting(root), "taken from its inbox").toBe(0);
	});

	// A host keeps each conversation's first prompt apart, and says
	// whose a hook is only while it runs one itself: a look that leant
	// on that was never made where anything else fired the hook.
	it("is made as its own conversation in a host, whoever says the start is over", async () => {
		const { m, sent, steerer, started } = session();
		const root = inboxes({ text: WORDS, from: "7M6JKG" });
		const unhosted = installHost({} as Host);

		try {
			steerer.steer(root);
			// Fired as no conversation's, as nothing here runs it as one.
			started();
			await vi.waitFor(async () => {
				await loopTurn();
				expect(sent).toHaveLength(1);
			});
		} finally {
			m.steering?.stop();
			unhosted();
		}

		expect(sent[0]?.[0]).toContain(WORDS);
		expect(waiting(root), "taken from its inbox").toBe(0);
	});

	// A turn asked from inside a start goes out before the extensions
	// after this one have settled their tools.
	it("is not made while extensions are starting still", async () => {
		const { m, sent, steerer } = session();
		const root = inboxes({ text: WORDS, from: "7M6JKG" });

		steerer.steer(root);
		await steerer.pauseLeft();
		await loopTurns();
		m.steering?.stop();

		expect(sent).toEqual([]);
		expect(waiting(root), "left where it lies").toBe(1);
	});

	// pi refuses a second turn beside its first prompt, and the words of
	// the one refused are lost.
	it("waits for pi's first prompt to become a run, then goes into that run", async () => {
		firstPromptOnItsWay();
		const { m, sent, run, steerer, started } = session();
		const root = inboxes({ text: WORDS, from: "7M6JKG" });

		steerer.steer(root);
		started();
		await loopTurns();
		expect(sent, "no turn asked beside the first prompt").toEqual([]);
		expect(waiting(root), "nor taken to be asked later").toBe(1);

		// The first prompt's run begins, as the mesh hears pi say it.
		run.idle = false;
		runStarted();
		await vi.waitFor(async () => {
			await loopTurn();
			expect(sent).toHaveLength(1);
		});
		m.steering?.stop();

		expect(sent[0]?.[0]).toContain(WORDS);
		expect(
			sent[0]?.[1],
			"after the run under way, as a cell's words go",
		).toEqual({ deliverAs: "followUp" });
	});

	// A Pause pressed on a parked row wakes nothing: the start reads it
	// where it lies so that nothing caught up on starts a run, and a look
	// that took it from under that read let the start go on unpaused.
	it("is made only once the start has read that a Pause was left, however long that takes", async () => {
		const { m, told, steerer, started } = session();
		const root = inboxes({ text: "", act: "pause", from: "joel" });
		let read: () => void = () => undefined;
		reading.held = new Promise((done) => {
			read = done;
		});

		steerer.steer(root);
		started();
		await loopTurns();
		expect(told, "nothing known, the start over and its read going on").toEqual(
			["none"],
		);
		expect(waiting(root), "and nothing taken from under that read").toBe(1);

		read();
		await steerer.pauseLeft();
		expect(told, "known as the start hands over what it missed").toEqual([
			"none",
			"a pause waits",
		]);
		await vi.waitFor(async () => {
			await loopTurn();
			expect(told).toHaveLength(4);
		});
		m.steering?.stop();

		expect(told, "then taken, and what waits now says for itself").toEqual([
			"none",
			"a pause waits",
			"took pause",
			"none",
		]);
	});

	it("takes what waited through a restart once, at the start that follows", async () => {
		const { m, sent, steerer, started } = session();
		const root = inboxes({ text: WORDS, from: "7M6JKG" });

		steerer.steer(root);
		// Started again before its extensions had finished starting.
		steerer.steer(root);
		started();
		await vi.waitFor(async () => {
			await loopTurn();
			expect(sent).toHaveLength(1);
		});
		started();
		await loopTurns();
		m.steering?.stop();

		expect(sent, "one turn, of the start that stands").toHaveLength(1);
	});

	it("is not made for a session that ended before its extensions had started", async () => {
		const { m, sent, steerer, started, ended } = session();
		const root = inboxes({ text: WORDS, from: "7M6JKG" });

		steerer.steer(root);
		ended();
		started();
		await loopTurns();
		m.steering?.stop();

		expect(sent).toEqual([]);
		expect(waiting(root), "left for the next start").toBe(1);
	});

	it("is not made for a session that ended while pi's first prompt was on its way", async () => {
		firstPromptOnItsWay();
		const { m, sent, steerer, started, ended } = session();
		const root = inboxes({ text: WORDS, from: "7M6JKG" });

		steerer.steer(root);
		started();
		await loopTurns();
		ended();
		runStarted();
		await loopTurns();
		m.steering?.stop();

		expect(sent).toEqual([]);
		expect(waiting(root), "left for the start that follows").toBe(1);
	});
});
