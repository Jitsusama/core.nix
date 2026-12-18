/**
 * mesh_sense's `sources`: what this machine's node says may be sensed
 * here, read before a want is said.
 *
 * The tool's own words name each source by hand, so a source a
 * machine's table came to say was one no cell could find, and a cell
 * learnt which units were open to it only by being refused one. The
 * person, 18 December 2026: "i want to make sure that they are all
 * filterable, discoverable, and easily connected to any cell that
 * needs it." So a cell asks the node, which answers from the table it
 * runs by: every source, what a unit of it looks like, each field, and
 * the units open to the cell that asks.
 *
 * A node from before it said so answers nothing, and the cell is told
 * the tool's own words are still all there is to go by.
 */

import {
	type SenseableAnswer,
	senseableText,
} from "../../../lib/mesh/senseable.ts";
import { type Answer, answer, type Local } from "./local.ts";
import { type SenseParams, type Sensing, sense } from "./sense.ts";

/** What mesh_sense is called with: a sense's own acts, or `sources`. */
export type SenseAsked =
	| SenseParams
	| {
			readonly action: "sources";
			/** A source's name, or words to find one by; left out, every source. */
			readonly said?: string;
	  };

/** Asks the node what may be sensed by the cell at `cell`. */
export type AsksSenseable = (
	cell: string,
	signal?: AbortSignal,
) => Promise<SenseableAnswer>;

/** What a cell goes by where its machine's node doesn't say. */
const BY_THE_WORDS =
	"Until its node says, the units and fields this tool's own words name are all there is to go by, and a want of a unit the machine's table doesn't open is refused at the want, with why.";

/** What the node says may be sensed by the cell at `at`, found by `said`. */
async function sources(
	at: Local,
	said: string | undefined,
	ask: AsksSenseable,
	signal?: AbortSignal,
): Promise<Answer> {
	const told = await ask(at.peer.signature, signal);
	if ("unanswered" in told) {
		return answer(
			told.older
				? `What may be sensed here isn't said: ${told.unanswered}. ${BY_THE_WORDS}`
				: `What may be sensed here wasn't read: ${told.unanswered}. Ask again, or go by this tool's own words.`,
			{ senseable: false },
		);
	}
	return answer(senseableText(told, said), { senseable: told });
}

/** What mesh_sense does with `params`, for the cell at `at`. */
export function senseAsked(
	at: Local,
	params: SenseAsked,
	sensing: Sensing,
	ask: AsksSenseable,
	signal?: AbortSignal,
): Promise<Answer> {
	return params.action === "sources"
		? sources(at, params.said, ask, signal)
		: sense(at, params, sensing, signal);
}
