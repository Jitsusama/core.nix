/**
 * Whether a reply that asks its person something has first settled
 * what was its own to settle, and what to tell it when nobody knows.
 *
 * Joel, 28 November 2026: "fuck asking me meaningless qusitions you
 * should be able to answer. we have a mycelium, use it to figure that
 * out"; 11 December: "i turst you to make a correct decision based on
 * data and careful thought. do that and you need no permission"; 14
 * December: "i have no clue, why are you asking me, figure it out."
 * From 9 to 16 December the sessions of his own machine put 172 asks
 * to him, 152 of them by a `Needs you:` line. By their own words 89
 * were a go for a step, a choice between ways or neither, which are
 * the kinds a session's own judgement most often settles; 18 the
 * session took back itself before he said a word, and 16 he could
 * not read. The rules a session reads already said which asks are
 * his. They are read once, as the session starts, and the ask is
 * written hours later with its own work in mind.
 *
 * So the first `Needs you:` line of an ask is not put to them: the
 * run is sent back once, with the line, what is theirs alone and
 * where a session looks before it asks (its records, the skills, the
 * network). The run that answers is never sent back, so an ask that
 * is theirs reaches them one run later, as that run writes it, and
 * no decision of theirs is made without them. A reply that says an
 * ask already standing is left alone, since it was weighed when it
 * was first said, and so is one that ends `Blocked:`, which says a
 * want of its own.
 *
 * Every ask is sent back, whatever it asks for. A reading of the
 * line for the kind of decision would guess, and of the 20 asks a
 * session could have settled that week 12 read, by their words, as
 * kinds that are his. One run on a warm cache is what a guess-free
 * rule costs an ask that was his all along.
 */

/** The log entry that says an ask was sent back before it reached its person. */
export const SETTLE_FIRST_ENTRY = "away-settle-first";

/** The most of an ask's line that is said back to its session. */
const MAX_ASKED = 400;

/** What the check remembers between runs. */
export interface SettleFirstMemory {
	/** Whether a run was sent back and the run answering it is under way. */
	sentBack: boolean;
}

/** Nothing sent back yet. */
export function freshSettleFirst(): SettleFirstMemory {
	return { sentBack: false };
}

/** What a first ask is sent back with. */
export function settleFirstText(asked: string): string {
	const line =
		asked.length > MAX_ASKED ? `${asked.slice(0, MAX_ASKED)}…` : asked;
	return [
		`Your last reply asks the person: "${line}". It has not reached them yet. First settle what is yours to settle.`,
		"Theirs alone are a release to production, spending, anything in their name, a step nothing undoes, and taste that no rule, skill or earlier word of theirs settles. Everything else is yours: look for the answer in your records, the skills and the repository's guide, put what you can't find to the network (mesh_send to need), then choose, act, and tell them after what you did and what undoes it.",
		"If it is theirs, end again on the `Needs you:` line and the lines under it, saying in them which of those it is. It reaches them as you write it then.",
	].join("\n");
}

/**
 * Decide what follows a run that ended asking `asked`, a line nothing
 * says to its person yet, or `undefined` where it asked nothing new:
 * the words to send it back with, as `words` says them of its line,
 * or nothing where it goes on to them. Updates `memory`.
 */
export function beforeAsking(
	asked: string | undefined,
	memory: SettleFirstMemory,
	words: (asked: string) => string = settleFirstText,
): string | undefined {
	if (memory.sentBack) {
		memory.sentBack = false;
		return undefined;
	}
	if (asked === undefined) return undefined;
	memory.sentBack = true;
	return words(asked);
}
