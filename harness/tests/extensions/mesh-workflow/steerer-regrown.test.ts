/**
 * A node's word that it regrew a session is offered, as the session's
 * inboxes are first read, to whoever says it with the session's own
 * word of what was cut off, and handed over as any machine's word
 * where nobody takes it. The first read is said once it has ended.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	onSteersFirstRead,
	takeRegrownWord,
} from "../../../lib/mesh/regrown-word.ts";
import { giveSteer } from "../../../lib/mesh/steer.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s1";
const WORD = "This machine's node regrew you at 20:41:56Z.";

let roots: string[] = [];
afterEach(() => {
	vi.useRealTimers();
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** Nothing, as the parts of a peer no word here reaches answer. */
const quiet = () => undefined;

/** A peer's state as far as a machine's word reaches, on a bus of its own. */
function peer() {
	const sent: string[] = [];
	const events = createEventBus();
	const lives = new Map<string, (() => void)[]>();
	const state = {
		peer: { addresses: [ADDRESS], session: SESSION },
		pausing: { act: quiet, talked: quiet, ahead: quiet },
		moving: { cancel: quiet },
		talks: { opened: quiet },
		ctx: { isIdle: () => true, hasUI: false },
		pi: {
			sendUserMessage: (text: string) => sent.push(text),
			sendMessage: quiet,
			on: (name: string, handler: () => void) =>
				lives.set(name, [...(lives.get(name) ?? []), handler]),
			events,
		},
		steering: undefined,
		steerRoot: undefined,
	};
	// The steerer is wired against the whole peer state; these are the
	// parts a machine's word reaches.
	return {
		m: state as unknown as MeshState,
		sent,
		events,
		/** Every extension's start has finished, as pi says it. */
		started: () => {
			for (const handler of lives.get("resources_discover") ?? []) handler();
		},
	};
}

/** An inbox root holding the node's word for the session, as `said`. */
function inboxHolding(said?: { act?: string }): string {
	const root = mkdtempSync(join(tmpdir(), "steerer-regrown-"));
	roots.push(root);
	if (said) {
		// As a node writes it: `act` is no act of a steer's, so the
		// steer's own type has no place for it.
		const written = { text: WORD, from: "machine", ...said };
		giveSteer(root, ADDRESS, written as Parameters<typeof giveSteer>[2]);
	}
	return root;
}

describe("a node's word that it regrew the session", () => {
	it("goes to whoever says it with their own, and is handed to the session by nobody else", async () => {
		const { m, sent, events } = peer();
		const took: string[] = [];
		takeRegrownWord(events, SESSION, (word) => {
			took.push(word);
			return true;
		});

		createSteerer(m).steer(inboxHolding({ act: "regrown" }));
		await m.steering?.look();
		m.steering?.stop();

		expect(took, "the word, as the node wrote it").toEqual([WORD]);
		expect(sent, "handed over a second time").toEqual([]);
	});

	it("is handed over as the machine's words where nobody takes it", async () => {
		const { m, sent, events } = peer();
		takeRegrownWord(events, SESSION, () => false);

		createSteerer(m).steer(inboxHolding({ act: "regrown" }));
		await m.steering?.look();
		m.steering?.stop();

		expect(sent, "one turn").toHaveLength(1);
		expect(sent[0]).toMatch(/this machine's mycelium node/);
		expect(sent[0]).toContain(WORD);
	});

	it("is offered to nobody where the machine's words say no regrow", async () => {
		const { m, sent, events } = peer();
		const took: string[] = [];
		takeRegrownWord(events, SESSION, (word) => {
			took.push(word);
			return true;
		});

		createSteerer(m).steer(inboxHolding({}));
		await m.steering?.look();
		m.steering?.stop();

		expect(took, "plain words of the machine's").toEqual([]);
		expect(sent, "handed over").toHaveLength(1);
	});
});

describe("the first read of a session's inboxes", () => {
	it("is said once the look a start makes has ended, and not before", async () => {
		// No clock moves here: a look that waited on one is never made.
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
		const { m, events, started } = peer();
		let heard = 0;
		onSteersFirstRead(events, SESSION, () => {
			heard += 1;
		});

		createSteerer(m).steer(inboxHolding());
		for (let turn = 0; turn < 5; turn += 1) {
			await new Promise((next) => setImmediate(next));
		}
		expect(heard, "while its extensions are starting still").toBe(0);
		started();
		await vi.waitFor(() => {
			expect(heard, "once its look has ended").toBe(1);
		});
		m.steering?.stop();
	});

	it("is said at once where the mesh keeps no inboxes", () => {
		const { m, events } = peer();
		let heard = 0;
		onSteersFirstRead(events, SESSION, () => {
			heard += 1;
		});

		createSteerer(m).steer(undefined);

		expect(heard, "with nothing to read").toBe(1);
	});
});
