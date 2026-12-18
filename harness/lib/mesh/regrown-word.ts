/**
 * A node's word that it regrew a session, and the session's first read
 * of its steer inboxes, both said on the session's bus.
 *
 * A session its node regrew has two words waiting as it starts: its
 * harness's, read from its own log, that it was cut off and should
 * carry on and rerun what still matters; and its node's, that it
 * stands in a new hold and what ran in the old one went with it. On
 * 16 December 2026 the first was said as the session started and the
 * second three seconds on, where the inboxes were then first taken
 * (mesh-workflow's steerer), so the session acted on «rerun» before it
 * read that its commands and senses were gone.
 *
 * They are said as one. Whoever holds the first word says so here,
 * the steerer offers the node's word to it rather than handing it to
 * the session, and the holder says both, the node's first. Offered to
 * nobody, as where the session was cut off with nothing under way, the
 * node's word is handed over as any machine's is.
 *
 * The first read is said too, once the first look has ended, whether
 * or not every inbox could be read, and at once where the mesh keeps
 * no inboxes: a holder waits on that, not on a guess at a time, and
 * says its word alone where the look held no word of a regrow.
 */

import { FROM_MACHINE } from "./steer-who.ts";

/**
 * Whether a steer's file, as `parsed`, is its node's word that it
 * regrew the session: `"act": "regrown"` signed by the machine. It is
 * no act of a steer's, since it asks nothing, so a harness from before
 * this reads the words beside it alone.
 */
export function saysRegrown(parsed: object, from: string): boolean {
	return from === FROM_MACHINE && "act" in parsed && parsed.act === "regrown";
}

/**
 * Offered on pi's bus with the node's word and a callback, which
 * whoever says it with their own answers into before `emit` returns.
 */
const REGROWN_WORD = "mesh:regrown-word:v1";

/** Said on pi's bus as a session's first look at its inboxes ends. */
const STEERS_FIRST_READ = "mesh:steers-first-read:v1";

/** What pi's bus is to this file: somewhere to say and to hear. */
interface Bus {
	emit(channel: string, data: unknown): void;
	on(channel: string, handler: (data: unknown) => void): () => void;
}

/** What an offer carries: whose word, the word, and where to answer. */
interface Offer {
	readonly session: string;
	readonly word: string;
	readonly taken: () => void;
}

function isOffer(data: unknown): data is Offer {
	return (
		typeof data === "object" &&
		data !== null &&
		"session" in data &&
		typeof data.session === "string" &&
		"word" in data &&
		typeof data.word === "string" &&
		"taken" in data &&
		typeof data.taken === "function"
	);
}

/**
 * Offer `session`'s node's `word` on `bus`. Answers whether anyone took
 * it to say with their own: where nobody did, it is the caller's to
 * hand over.
 */
export function offerRegrownWord(
	bus: Pick<Bus, "emit">,
	session: string,
	word: string,
): boolean {
	let taken = false;
	const offer: Offer = {
		session,
		word,
		taken: () => {
			taken = true;
		},
	};
	bus.emit(REGROWN_WORD, offer);
	return taken;
}

/**
 * Take `session`'s node's word when it is offered on `bus`, where
 * `take` says it did: a host's bus may carry another conversation's,
 * which is left. Returns a disposer.
 */
export function takeRegrownWord(
	bus: Pick<Bus, "on">,
	session: string,
	take: (word: string) => boolean,
): () => void {
	return bus.on(REGROWN_WORD, (data) => {
		if (!isOffer(data) || data.session !== session) return;
		if (take(data.word)) data.taken();
	});
}

/** Say on `bus` that `session` has read what waited in its inboxes. */
export function saySteersFirstRead(
	bus: Pick<Bus, "emit">,
	session: string,
): void {
	bus.emit(STEERS_FIRST_READ, { session });
}

/** Hear `session`'s first read said on `bus`. Returns a disposer. */
export function onSteersFirstRead(
	bus: Pick<Bus, "on">,
	session: string,
	heard: () => void,
): () => void {
	return bus.on(STEERS_FIRST_READ, (data) => {
		if (typeof data !== "object" || data === null) return;
		if (!("session" in data) || data.session !== session) return;
		heard();
	});
}
