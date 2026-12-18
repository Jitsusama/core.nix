/**
 * The kind of work a sprout hands over, as it is asked for and said
 * back: a call that names none is refused, the kind goes to mycelium
 * as a word, and the answer says what became of it.
 *
 * The kind chooses what the new session runs on, and the machine the
 * session lands on does the choosing. Its node lays the kind in the
 * seed it hands the session (mycelium's sprout.rs), and that
 * machine's own harness reads it there and moves the session onto
 * what its table names for the kind's role (lib/roles/handed.ts).
 * So whoever asks needs to know nothing of where the start lands or
 * what runs there, and no start can end on a model its machine
 * doesn't know: a harness from before kinds passes the seed's key
 * over and its session runs on what the machine starts one on.
 *
 * A mycelium or a node from before a sprout said a kind refuses the
 * word and begins nothing, so the same start is asked again without
 * it, as it was before a kind was said: this machine's mycelium by
 * the sprout itself (sprout-left-out.ts), its node by whoever reads
 * the refusal here.
 */

import { isWorkKind, WORK_KINDS, type WorkKind } from "../roles/index.ts";
import type { SproutAnswer } from "./sprout.ts";

/**
 * Why a start begins nothing for the `kind` it was asked with, where
 * that is no kind of work or none was said: the kinds there are, and
 * the ask that works.
 */
export function kindRefused(kind: unknown, tool: string): string | undefined {
	if (isWorkKind(kind)) return undefined;
	const said =
		kind === undefined ? "names no kind of work" : "names a kind that is none";
	return `this call ${said}, and the kind chooses what the new session runs on. Call ${tool} again as it was, with kind set to one of ${WORK_KINDS.join(", ")}.`;
}

/**
 * How a node from before a sprout said a kind refuses one that does,
 * as it writes the field and as an answer shows it, its marks made
 * plain quotes.
 */
const NODE_TAKES_NO_KIND = /unknown field [`']kind[`']/u;

/**
 * Whether `answer` is a node from before a sprout said a kind
 * refusing the ask for saying one: it reads no ask it knows no field
 * of, so nothing began and the same start saying none begins no
 * second.
 */
export function nodeTookNoKind(answer: SproutAnswer): boolean {
	return (
		!(answer.ok || answer.mayLand) && NODE_TAKES_NO_KIND.test(answer.reason)
	);
}

/** What the answer of a start says whose `kind` went with it. */
export function kindWent(kind: WorkKind): string {
	return `Its kind, ${kind}, went with it: the machine it lands on starts it on what its own table names for that kind of work, or on what it starts any session on where its harness is from before kinds.`;
}

/** What the answer of a start says whose `kind` its mycelium or its node took none of. */
export function kindUnsaid(kind: WorkKind): string {
	return `Its kind, ${kind}, went unsaid: this machine's mycelium or its node is from before a sprout said one, so it was asked saying none and runs on what its machine starts a session on.`;
}
