/**
 * A question that stands for its person through a run no line of
 * theirs began, whether or not they are away.
 *
 * A `Blocked:` stands through a reply to a peer (block-stands.ts),
 * and a question the session asked them did not: a `Done:` or
 * `Waiting:` at the end of any run took it back as saying nothing is
 * left for them (carry-on.ts), whoever began the run. An absence
 * makes every run end on one of three words, so a reply to a peer
 * that said nothing of the question ended it. An ask leaves its
 * person's list by their act, or by its session taking it back in
 * words that say so of that ask (ruled 18 December 2026).
 *
 * So in a run no line of theirs began, a `Done:` or `Waiting:` line
 * takes the question back only where it says `no longer asked`, and
 * a last line `Needs you: nothing` takes it back as before. Every
 * reply to a line of theirs is judged as before, and so is a reply
 * listed as answering them unseen, which is no ask of the session's.
 *
 * Nothing else of the run's judging changes, which is where a
 * question parts from a block. A block says everything left needs
 * them, so a reply that leaves it standing rests on it. A question
 * leaves the session its other work: a run that ends unmarked is
 * sent back as any is, as one under way where a session lands with
 * its question standing must be, and one that ends `Done:` or
 * `Waiting:` rests or is sent back as any does, the question
 * standing either way and named in what is sent back. Each run a
 * question stood through is said in the session's log
 * ({@link QUESTION_STOOD_ENTRY}), so the rows kept by a `Done:` or
 * `Waiting:` that said nothing of the question can be counted.
 *
 * With them here the ruling holds as it does in their absence, since
 * it names the run and not where they are. A line of theirs written
 * to the question marks it, and the reply to that line settles it
 * (here.ts): so there the question is held through every run that
 * ends with no such mark on it, and each is logged as one they were
 * here for. An unmarked reply is sent back to nobody, as before.
 */

import { endingOf } from "../../lib/internal/session/ending.ts";
import { needsNothing, saysAskOver } from "./asking.ts";

/** The log entry that says a question stood through a run: a {@link QuestionStood}. */
export const QUESTION_STOOD_ENTRY = "away-question-stood";

/** A question that stood through a run no line of its person's began. */
export interface QuestionStood {
	/** The question's line, as it stands on their list. */
	readonly asked: string;
	/** How the run's last reply ended. */
	readonly ended: "unmarked" | "done" | "waiting";
	/** That they were here as it settled; left out, they were away. */
	readonly here?: true;
}

/** The most of a question's line that is said back to its session. */
const MAX_SAID = 300;

/**
 * How a run that ended on `text` left `question` standing, the
 * question that stood as a run no line of its person's began
 * settled; nothing where none stood, the reply took it back, or it
 * ends `Blocked:`, which is judged as before.
 */
export function askedThrough(
	text: string,
	question: string | undefined,
): QuestionStood["ended"] | undefined {
	if (question === undefined) return undefined;
	const ending = endingOf(text);
	if (ending === undefined) return needsNothing(text) ? undefined : "unmarked";
	if (ending === "blocked" || saysAskOver(text)) return undefined;
	return ending;
}

/** How a reply to a peer or to background work is held to a question that stands. */
const HELD =
	"A reply to a peer or to background work is no word on it: the `Done:` or `Waiting:` line such a reply ends on leaves the question standing, and takes it back only where that line says `no longer asked`, with what answered it; write that only once it no longer needs their answer. A reply to a line of theirs is its word on the question, as before.";

/** What the away tool teaches of a question that stands, in one line. */
export const QUESTION_STANDS_RULE = `Away or not, a question of yours that stands on the person's list stands through every reply to a peer or to background work. ${HELD}`;

/** What a session is told of the question `line` that stands, as a run of its absence starts or is sent back. */
export function questionStandsText(line: string): string {
	const said = line.length > MAX_SAID ? `${line.slice(0, MAX_SAID)}…` : line;
	return `A question of yours stands on the person's list: "${said}". ${HELD}`;
}
