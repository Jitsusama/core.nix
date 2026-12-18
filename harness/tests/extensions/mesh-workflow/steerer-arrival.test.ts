/**
 * What pi-carry tells a session of its own arrival is handed over in
 * the run its start began, the one the node's first words opened, with
 * no turn of its own: an arrival is one run, and who carried it begins
 * no second.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { PI_CARRY } from "../../../lib/internal/carry/ordered.ts";
import { giveSteer } from "../../../lib/mesh/steer.ts";

const ADDRESS = "A1B2C3";
const WORD = "This session was carried here from osprey.";

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** What of a session a word meets. */
interface Met {
	/** Whether no run is under way. */
	readonly idle: boolean;
	/** Whether a run ended since the session started. */
	readonly settled?: boolean;
}

/** Nothing, as the parts of a peer no word here reaches answer. */
const quiet = () => undefined;

/**
 * How the machine's words, each signed by the program named, go to the
 * session they `met`: `sent` as a user's message, each by how it is
 * delivered, and `handed` over with no turn, each by its kind, its
 * text and how pi is told to take it.
 */
async function arriving(by: readonly string[], met: Met) {
	const root = mkdtempSync(join(tmpdir(), "steerer-arrival-"));
	roots.push(root);
	const sent: unknown[] = [];
	const handed: unknown[] = [];
	const lives = new Map<string, ((event: unknown) => void)[]>();
	const state = {
		peer: { addresses: [ADDRESS] },
		pausing: { act: quiet, talked: quiet, ahead: quiet },
		moving: { cancel: quiet },
		talks: { opened: quiet },
		ctx: { isIdle: () => met.idle, hasUI: false },
		pi: {
			sendUserMessage: (_text: string, options?: unknown) => sent.push(options),
			sendMessage: (
				message: { customType: string; content: string },
				options: unknown,
			) => handed.push([message.customType, message.content, options]),
			on: (name: string, handler: (event: unknown) => void) =>
				lives.set(name, [...(lives.get(name) ?? []), handler]),
			events: { emit: quiet, on: () => quiet },
		},
		steering: undefined,
		steerRoot: undefined,
	};
	// The steerer is wired against the whole peer state; these are the
	// parts a machine's word reaches.
	const m = state as unknown as MeshState;
	for (const program of by) {
		giveSteer(root, ADDRESS, { text: WORD, from: "machine", by: program });
	}
	createSteerer(m).steer(root);
	for (const handler of lives.get("session_start") ?? []) handler({});
	if (met.settled) {
		for (const handler of lives.get("agent_settled") ?? []) handler({});
	}
	await m.steering?.look();
	m.steering?.stop();
	return { sent, handed };
}

/** The word as pi-carry's, handed over with no turn, by its kind. */
const OVER = [
	"mesh-arrival-word",
	expect.stringMatching(/^\[.*this machine's pi-carry.*\]\n\n.*osprey\.$/),
	{ triggerTurn: false },
];

describe("pi-carry's word to a session of its arrival", () => {
	it("is handed over in the run its start began, with no turn of its own", async () => {
		const { sent, handed } = await arriving([PI_CARRY], { idle: false });

		expect(sent, "as a user's message, which begins a run").toEqual([]);
		expect(handed, "with no turn").toEqual([OVER]);
	});

	it("is handed over each, where an arrival left several", async () => {
		const { sent, handed } = await arriving([PI_CARRY, PI_CARRY], {
			idle: false,
		});

		expect(sent, "as a user's message, which begins a run").toEqual([]);
		expect(handed, "with no turn").toEqual([OVER, OVER]);
	});

	// Pins: what stood before, and stands beside it.
	it("starts a turn of its own where no run is under way", async () => {
		const { sent, handed } = await arriving([PI_CARRY], { idle: true });

		// pi reads followUp only into a run, and begins a turn with words that meet none.
		expect(sent, "as a turn").toEqual([{ deliverAs: "followUp" }]);
		expect(handed, "with no turn").toEqual([]);
	});

	it("waits for the run's end once a run has ended since the session started, as any machine's word does", async () => {
		const { sent, handed } = await arriving([PI_CARRY], {
			idle: false,
			settled: true,
		});

		expect(sent, "after a later run").toEqual([{ deliverAs: "followUp" }]);
		expect(handed, "with no turn").toEqual([]);
	});

	it("leaves another program's word waiting for the first run's end", async () => {
		const { sent, handed } = await arriving(["nix-offload"], { idle: false });

		expect(sent, "another program's").toEqual([{ deliverAs: "followUp" }]);
		expect(handed, "with no turn").toEqual([]);
	});
});
