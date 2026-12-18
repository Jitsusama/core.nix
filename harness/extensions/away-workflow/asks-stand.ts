/**
 * The asks of a session that stand for its person through a run no
 * line of theirs began: its `Blocked:` while they are away
 * (block-stands.ts) and the question it asked them, away or here
 * (question-stands.ts), read together as a run settles and as one
 * starts.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { blockStandsText, endsBlock, standingBlock } from "./block-stands.ts";
import {
	type CarryOnMemory,
	type TakesBack,
	takeBackSaid,
} from "./carry-on.ts";
import {
	askedThrough,
	QUESTION_STOOD_ENTRY,
	type QuestionStood,
	questionStandsText,
} from "./question-stands.ts";

/** The asks of a session that stand for its person through a run. */
export interface Stands {
	/** Its `Blocked:` line. */
	readonly block?: string;
	/** The line of the question it asked them. */
	readonly question?: string;
}

/** The wants that say what stands of a session's asks. */
interface Wanting {
	standing(kind: "blocked" | "question"):
		| {
				readonly said: string;
				readonly answered?: true;
				readonly writtenTo?: string;
		  }
		| undefined;
}

/** The question `wanting` says the session asks: no answer of its own left unseen. */
function questionOf(wanting: Wanting): string | undefined {
	const asked = wanting.standing("question");
	return asked?.answered === true ? undefined : asked?.said;
}

/** Whether a line of their person's was written to the question `wanting` says stands. */
function writtenTo(wanting: Wanting): boolean {
	return wanting.standing("question")?.writtenTo !== undefined;
}

/**
 * The asks a run their absence judges may leave standing: those
 * `wanting` says stand, unless the run `answers` a line of theirs.
 */
export function standingAsks(wanting: Wanting, answers: boolean): Stands {
	const question = answers ? undefined : questionOf(wanting);
	return {
		...standingBlock(wanting, answers),
		...(question === undefined ? {} : { question }),
	};
}

/**
 * Take back what the run that ended on `text` says is over, of the
 * asks that `stood` as it settled, each run a question or a block
 * stood through told to the session's log, as one their person was
 * `here` for where they were. Answers whether the run takes a
 * `Blocked:` back.
 */
export function endsAsks(
	pi: Pick<ExtensionAPI, "appendEntry">,
	text: string,
	stood: Stands,
	wanting: TakesBack,
	carrying: CarryOnMemory,
	here = false,
): boolean {
	const asked = stood.question;
	takeBackSaid(pi, text, wanting, carrying, asked !== undefined);
	const ended = askedThrough(text, asked);
	if (asked !== undefined && ended !== undefined) {
		const through: QuestionStood = {
			asked,
			ended,
			...(here ? { here } : {}),
		};
		pi.appendEntry(QUESTION_STOOD_ENTRY, through);
	}
	return endsBlock(pi, text, stood);
}

/**
 * As {@link endsAsks}, of a run that settled with their person here,
 * where no `Blocked:` stands. The question the session asked them is
 * held through it unless a line of theirs was written to it: the
 * reply to that line is its word on the question, and settles it as
 * before (here.ts).
 */
export function endsHere(
	pi: Pick<ExtensionAPI, "appendEntry">,
	text: string,
	wanting: Wanting & TakesBack,
	carrying: CarryOnMemory,
): void {
	const question = writtenTo(wanting) ? undefined : questionOf(wanting);
	const stood = question === undefined ? {} : { question };
	endsAsks(pi, text, stood, wanting, carrying, true);
}

/**
 * What a session is told of its asks that stand for its person as a
 * run of their absence starts: its block's line and its question's,
 * each with how a reply to a peer is held to it; nothing where
 * neither stands.
 */
export function standsText(wanting: Wanting): string | undefined {
	const block = wanting.standing("blocked")?.said;
	const question = questionOf(wanting);
	const told = [
		block === undefined ? "" : blockStandsText(block),
		question === undefined ? "" : questionStandsText(question),
	].filter(Boolean);
	return told.length === 0 ? undefined : told.join(" ");
}
