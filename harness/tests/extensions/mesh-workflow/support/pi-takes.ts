/**
 * A pi that takes a user's message as pi 1.5.2 does, for a steerer
 * wired to it: handed the words, it looks a step later at whether a
 * run is under way, queues them where they say how and refuses them
 * where they don't, and marks the run they begin a step after that,
 * refusing a second run whatever its words say. A message that asks a
 * turn marks its run at once. What it refuses it tells no caller.
 */
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { MeshState } from "../../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../../extensions/mesh-workflow/peer/steerer.ts";

/** The address the session under test goes by. */
export const ADDRESS = "A1B2C3";

/** Nothing, as the parts of a peer no word here reaches answer. */
const quiet = () => undefined;

/** How a user's message says it is taken into a run under way. */
type Delivery = { readonly deliverAs?: string } | undefined;

/** A steerer on a pi that takes words in pi's two steps. */
export function steeredPi() {
	const root = mkdtempSync(join(tmpdir(), "steerer-run-begins-"));
	/** The words the session read, in the order it read them. */
	const read: string[] = [];
	/** The words pi refused, which reach nobody. */
	const refused: string[] = [];
	/** What the session's log was given, each by its type. */
	const logged: [string, unknown][] = [];
	const queued: string[] = [];
	const lives = new Map<string, ((event: unknown) => void)[]>();
	let running = false;
	let gone = false;
	let stalls = false;
	/** What is done just after pi is next handed words. */
	let handed: (() => void) | undefined;
	const say = (name: string) => {
		for (const handler of lives.get(name) ?? []) handler({});
	};
	const begin = () => {
		running = true;
		say("agent_start");
	};
	const sendUserMessage = (text: string, options: Delivery) => {
		if (gone) throw new Error("This extension ctx is stale.");
		queueMicrotask(() => {
			if (stalls) return;
			if (running) {
				if (options?.deliverAs === undefined) refused.push(text);
				else queued.push(text);
				return;
			}
			queueMicrotask(() => {
				if (running) {
					refused.push(text);
					return;
				}
				read.push(text);
				begin();
			});
		});
		const next = handed;
		handed = undefined;
		next?.();
	};
	const state = {
		peer: { addresses: [ADDRESS] },
		pausing: { act: quiet, talked: quiet, ahead: quiet },
		moving: { cancel: quiet },
		talks: { opened: quiet },
		ctx: { isIdle: () => !running, hasUI: false },
		pi: {
			sendUserMessage,
			sendMessage: quiet,
			appendEntry: (type: string, data: unknown) => logged.push([type, data]),
			on: (name: string, handler: (event: unknown) => void) =>
				lives.set(name, [...(lives.get(name) ?? []), handler]),
			events: { emit: quiet, on: () => quiet },
		},
		steering: undefined,
		steerRoot: undefined,
	};
	// The steerer is wired against the whole peer state; these are the
	// parts words from a machine's program reach.
	const m = state as unknown as MeshState;
	const steerer = createSteerer(m);
	steerer.steer(root);
	say("session_start");
	return {
		root,
		steerer,
		read,
		refused,
		logged,
		/** Take what waits in the inboxes, and let pi take what it is handed. */
		look: async () => {
			await m.steering?.look();
			await new Promise((taken) => setImmediate(taken));
		},
		/** A message that asks a turn, as a mesh note does, marks its run at once. */
		noteAsksTurn: () => {
			if (!running) begin();
		},
		/** Do `next` just after pi is next handed words. */
		afterHanded: (next: () => void) => {
			handed = next;
		},
		/** The run under way ends: what waited on it is read, each a turn. */
		settle: () => {
			read.push(...queued.splice(0));
			running = false;
			say("agent_settled");
		},
		/** pi goes no further with what it is handed, as with no model to ask. */
		stall: () => {
			stalls = true;
		},
		/** pi's runtime is given up for the next, and throws at every call. */
		giveUp: () => {
			gone = true;
		},
		/** The session ends. */
		end: () => say("session_shutdown"),
		stop: () => m.steering?.stop(),
	};
}
