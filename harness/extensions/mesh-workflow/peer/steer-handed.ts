/**
 * Words from outside the window handed to pi as a user's message
 * that begins a turn or waits for the run under way to end
 * (steerer.ts; talk read into a run goes its own way there), so that
 * none is refused as a run begins.
 *
 * pi takes a user's message in two steps. Handed the words, it first
 * runs every extension's input hook, and only then looks at whether a
 * run is under way: it queues them into that run where they say how
 * (`deliverAs`), refuses them where they don't, and begins a run with
 * them where there is none. A refusal reaches no caller: pi says it
 * as an error of its own, so words refused are gone, their steer
 * taken off its inbox already. Two things begin a run inside that
 * first step, and each cost the words handed beside it:
 *
 * - A message that asks a turn, as a mesh note does, marks its run
 *   under way at once. Words handed just before it, to a session
 *   read as idle, said no `deliverAs` and were refused. So every
 *   message here says `followUp`: pi reads that only where a run is
 *   under way, and begins a turn at once with words that meet none.
 * - Words handed while earlier words are still in that first step
 *   pass pi's look as they did, since no run is marked until a step
 *   after it, and pi then refuses the second run whatever its words
 *   say. So words that meet an idle session while earlier ones have
 *   yet to begin their run are held here, in the order they came,
 *   until pi says a run began, and then go into it as the first
 *   case's do; where a run ended instead, the next begins a turn.
 *
 * Both were shown on pi 1.5.2 itself with a model that answers at
 * once, and neither by a steer lost on a machine.
 *
 * Held words are in memory alone. A seat that ends holding some, or
 * whose pi takes nothing more (it throws only once its runtime is
 * given up for the next), gives each steer back to the inbox it was
 * taken from, as its writer put it there, and stops taking from its
 * inboxes, so the seat that follows takes it and this one takes it
 * no second time. The session's log says each given back, and each
 * it couldn't give back: an answer's words come with no steer to
 * write again, and are kept in that entry.
 *
 * Known and kept: a steer given back is a new file, so one that
 * claimed the person is theirs at its next take only on what the node
 * says of that file; a log that can't be written says nothing, and
 * the steer in its inbox is then the only trace; words handed first
 * that pi refuses for another cause (no model, a compaction it runs
 * by hand) are still lost, and words that came after them wait here
 * until a run begins or the seat ends; and a run that ends while
 * words held for it are in pi's first step meets them as an idle
 * session does.
 */

import { basename } from "node:path";
import { giveSteer, type Steer } from "../../../lib/mesh/steer.ts";
import type { MeshState } from "./mesh.ts";
import { counts } from "./steer-counts.ts";

/**
 * The log entry that says a steer taken off its inbox was put back
 * there unhanded: its file, its inbox's address, the talk it opened
 * and why.
 */
export const GIVEN_BACK_ENTRY = "mesh-steer-given-back";

/**
 * The log entry that keeps words that could be neither handed to pi
 * nor given back to an inbox, and why.
 */
export const UNHANDED_ENTRY = "mesh-words-unhanded";

/** Why words went unhanded: the seat ended while they were held. */
export const SEAT_ENDED = "this seat ended before the run they waited on began";

/** Why words went unhanded: pi threw as it was handed them. */
export const PI_GONE = "this seat's pi takes no more words";

/** The steer that brought words, and the inbox it was taken from. */
export interface Brought {
	readonly steer: Steer;
	readonly inbox: string;
}

/** Words waiting here, with the steer that brought them where one did. */
interface Held {
	readonly text: string;
	readonly brought?: Brought;
}

/** What of the peer a hand to pi reaches. */
type Handing = Pick<MeshState, "pi" | "steering" | "steerRoot" | "ctx">;

/**
 * `steer` as a writer to its inbox would put it: its words, and what
 * says whose they are and which talk they open. What a take judged of
 * it stays out, since the next take judges for itself.
 */
function asWritten(steer: Steer): Omit<Steer, "file"> {
	const { text, act, at, from, by, id, re, now } = steer;
	return {
		text,
		...(act === undefined ? {} : { act }),
		...(at === undefined ? {} : { at }),
		...(from === undefined ? {} : { from }),
		...(by === undefined ? {} : { by }),
		...(id === undefined ? {} : { id }),
		...(re === undefined ? {} : { re }),
		...(now === undefined ? {} : { now }),
	};
}

/** Hands words to this peer's pi, one beginning at a time. */
export function createHanded(m: Handing) {
	/**
	 * Whether words handed to an idle pi have yet to be followed by its
	 * word that a run began, or ended.
	 */
	let beginning = false;
	const held: Held[] = [];

	/**
	 * Put `one` back where it was taken from, and say so; where it
	 * can't be, keep its words in the log. This seat takes nothing
	 * from its inboxes after, or it would take the steer again.
	 */
	const giveBack = (one: Held, why: string): boolean => {
		m.steering?.stop();
		const { brought, text } = one;
		const root = m.steerRoot;
		try {
			if (brought !== undefined && root !== undefined) {
				const { steer, inbox } = brought;
				const address = basename(inbox);
				giveSteer(root, address, asWritten(steer));
				const talk = steer.id;
				counts(m.pi, GIVEN_BACK_ENTRY, {
					file: steer.file,
					address,
					talk,
					why,
				});
				return true;
			}
		} catch {
			// A disk that refused the file: its words are kept in the log.
		}
		counts(m.pi, UNHANDED_ENTRY, { text, why });
		return false;
	};

	/** Give back all that is held, as a seat that hands nothing more does. */
	const giveBackHeld = (why: string): void => {
		for (const one of held.splice(0)) giveBack(one, why);
	};

	/**
	 * Hand `one` to pi. pi throws here only once it takes nothing more:
	 * the steer is given back with all that is held, and the throw goes
	 * on only for words no steer can be written again for.
	 */
	const send = (one: Held): void => {
		try {
			m.pi.sendUserMessage(one.text, { deliverAs: "followUp" });
		} catch (error) {
			const back = giveBack(one, PI_GONE);
			giveBackHeld(PI_GONE);
			if (!back) throw error;
		}
	};

	/**
	 * pi said a run began (`running`) or ended: what was held goes
	 * into the run, or its first begins a turn and the rest wait on it.
	 */
	const release = (running: boolean): void => {
		beginning = false;
		while (!beginning) {
			const next = held.shift();
			if (next === undefined) return;
			beginning = !running;
			send(next);
		}
	};
	m.pi.on("agent_start", () => release(true));
	m.pi.on("agent_settled", () => release(false));
	m.pi.on("session_shutdown", () => giveBackHeld(SEAT_ENDED));

	/**
	 * Hand `text` to pi as a user's message: a turn of its own where
	 * `idle` says no run is under way, and after the run otherwise.
	 * Held, where earlier words have yet to begin their run or wait
	 * here still, so each is read once and in the order it came.
	 */
	const hand = (text: string, idle: boolean, brought?: Brought): void => {
		const one = brought === undefined ? { text } : { text, brought };
		if (held.length > 0 || (idle && beginning)) {
			held.push(one);
			return;
		}
		if (idle) beginning = true;
		send(one);
	};

	return { hand };
}
