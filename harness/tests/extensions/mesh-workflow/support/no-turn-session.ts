/**
 * A session's log and a pi process over it, as far as words that ask
 * no turn reach them: the steerer wired as the extension wires it,
 * and pi's own keeping of a message sent with no turn.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { MeshState } from "../../../../extensions/mesh-workflow/peer/mesh.ts";
import {
	WORD,
	WORD_HEARD,
} from "../../../../extensions/mesh-workflow/peer/no-turn.ts";
import { createSteerer } from "../../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
} from "../../../../lib/internal/priority/typed.ts";
import { onTurnEnd } from "../../../../lib/internal/session/turn-end.ts";
import { giveSteer, inboxOf } from "../../../../lib/mesh/steer.ts";
import { talkEvents } from "../../../../lib/mesh/talk.ts";

/** The address the session goes by. */
export const ADDRESS = "A1B2C3";

/** The session's id. */
export const SESSION = "s-no-turn";

/** One entry of a session's log, as far as these cases read it. */
export interface Entry {
	readonly type: string;
	readonly id: string;
	readonly customType?: string;
	readonly content?: string;
	readonly details?: unknown;
	readonly data?: unknown;
	readonly message?: { readonly role: string; readonly stopReason?: string };
}

/** A session's log, which outlives the pi that wrote it. */
export const newLog = (): Entry[] => [];

let roots: string[] = [];

/** Remove every folder of inboxes a case here made. */
export function removeRoots(): void {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
}

/** pi's bus, as far as the steerer says and hears on it. */
interface Bus {
	emit(channel: string, data: unknown): void;
	on(channel: string, handler: (data: unknown) => void): () => void;
}

/** How a pi process over a log is met. */
interface Met {
	/** Whether no run is under way as it starts. */
	readonly idle: boolean;
	readonly paused?: boolean;
	/** Why pi says the session started; a start of the process unless said. */
	readonly reason?: string;
	/** The bus its extensions share, where a case has other listeners on it. */
	readonly bus?: Bus;
	/** The inboxes a process before it read, where it starts on those. */
	readonly root?: string;
	/** Whether its log refuses an entry an extension appends. */
	readonly logRefuses?: boolean;
	/**
	 * Whether its extensions are starting still as this answers: its
	 * start then ends when the case says `started`.
	 */
	readonly starting?: boolean;
	/** The mesh messages it has taken in this runtime, by id. */
	readonly seen?: readonly string[];
	/** Its read marker, the id a start catches up from. */
	readonly lastRead?: string;
}

/**
 * A pi process over `log`, as pi keeps a session: a custom message
 * sent with no turn is written at once where no run is under way, and
 * once the turn's results are in where one is. What it holds
 * unwritten goes with it: a process that ends before those results is
 * one whose `turn` is never called.
 */
export function sessionOver(log: Entry[], met: Met) {
	const root = met.root ?? mkdtempSync(join(tmpdir(), "steerer-no-turn-"));
	if (met.root === undefined) roots.push(root);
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
		cwd: "/trees/a-tree",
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
				const how = JSON.stringify(options);
				if (how !== '{"triggerTurn":false}') {
					throw new Error(`pi was told to take it as ${how}`);
				}
				const one = entry({ type: "custom_message", ...message });
				(met.idle ? log : pending).push(one);
			},
			appendEntry: (customType: string, data: unknown) => {
				if (met.logRefuses) throw new Error("the log can't be written");
				log.push(entry({ type: "custom", customType, data }));
			},
			on: (name: string, handler: (event: unknown, ctx: unknown) => void) =>
				lives.set(name, [...(lives.get(name) ?? []), handler]),
			events: {
				// What says the person talked or answered, of all the bus hears.
				emit: (channel: string, data: unknown) => {
					if ([PERSON_TALKED, PERSON_ANSWERED].includes(channel))
						said.push(channel);
					met.bus?.emit(channel, data);
				},
				on: (channel: string, handler: (data: unknown) => void) =>
					met.bus?.on(channel, handler) ?? (() => undefined),
			},
		},
		steering: undefined,
		steerRoot: undefined,
		seen: new Set(met.seen ?? []),
		transport: { lastRead: () => met.lastRead },
	};
	// The steerer is wired against the whole peer state; these are the
	// parts a machine's word reaches.
	const m = state as unknown as MeshState;
	const tell = (name: string, event: unknown = {}) => {
		for (const handler of lives.get(name) ?? []) handler(event, ctx);
	};
	// As the extension wires it: each turn's end goes to the steerer,
	// and pi says the session started before its inboxes are steered.
	const steerer = createSteerer(m);
	onTurnEnd(m.pi, steerer.wordsHeard);
	tell("session_start", { reason: met.reason ?? "startup" });
	steerer.steer(root);
	// pi asks for resources once every extension's start has finished.
	const started = () =>
		tell("resources_discover", { reason: met.reason ?? "startup" });
	if (!met.starting) started();
	return {
		root,
		/** Every extension's start has finished, as pi says it. */
		started,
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
export const handedIn = (log: readonly Entry[]) =>
	log
		.filter((one) => one.type === "custom_message")
		.map((one) => [one.customType, one.details]);

/** The text of each word handed over in `log`. */
export const wordsIn = (log: readonly Entry[]) =>
	log
		.filter((one) => one.type === "custom_message" && one.customType === WORD)
		.map((one) => one.content ?? "");

/** What `log` says was heard, each by what it names. */
export const heardIn = (log: readonly Entry[]) =>
	log
		.filter((one) => one.type === "custom" && one.customType === WORD_HEARD)
		.map((one) => one.data);

/** The stages the talk `id` has gone through under `root`. */
export const stagesOf = (root: string, id: string) =>
	talkEvents(inboxOf(root, ADDRESS), id).map(({ stage }) => stage);

/**
 * Lay a steer as its writer does, in the wire's own keys, which
 * `giveSteer` takes as the reader names them; answers the file's name.
 */
export function giveSteerRaw(
	root: string,
	said: Record<string, unknown>,
): string {
	return giveSteer(root, ADDRESS, said as Parameters<typeof giveSteer>[2]);
}
