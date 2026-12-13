/**
 * A line of the person's that holds a post back, read broadly, for
 * a word of theirs that reaches later reviews.
 *
 * His word for one review of a change reaches the session's later
 * reviews of it for a day, so a no that is not heard lets a review
 * go in his name after he typed not to. The lines that take a review
 * back elsewhere are read narrowly, since there a miss cost nothing:
 * every later review waited for a line of his. Here a miss posts.
 * So this errs the other way: any sentence that holds a no or a wait
 * beside a word for a review, its sending or a remark beside it
 * holds the post back, and so does one that says to leave a change
 * be, and a short one that says to stop or wait ("stop", "hold off",
 * "not yet"). What it costs where he meant no such thing is one
 * more line from him to post.
 */

/** A no or a wait, in any of the ways a sentence holds one. */
const NO_OR_WAIT =
	/\b(?:not|never|stop|hold|wait|pause|before|until|unless|without|no more|nothing|cannot|ask me|show me|(?:do|does|did|is|are|was|were|have|has|had|wo|would|should|could|ca|must)n['\u2019]?t)\b/i;

/**
 * A review, the sending of one, or a remark beside one: the word
 * reaches what is said on the change after, so a no to a reply, an
 * answer, a resolve or a reaction holds it back as a no to a review.
 */
const OF_A_REVIEW =
	/\b(?:post|send|sent|review|approv|publish|submit|comment|feedback|repl(?:y|ies|ied|ying)|respon|answer|resolv|react|thread|remark|annotat|touch|say)/i;

/** Words that say to leave a change be, with no other no beside them. */
const LEAVES =
	/(?<![\w-])leave\b[^.;!?]*\balone\b|(?<![\w-])hands\s+off\b|(?<![\w-])(?:stay|keep)\s+(?:away|off|out)\b/i;

/** Words that say to stop or wait whatever they are said of. */
const STOPS =
	/\b(?:stop|wait|pause|hold (?:off|on|it|that)|not yet|no more)\b/i;

/** The most words of a sentence that stops with no word for a review. */
const SHORT_MOST = 6;

/** Whether `typed` holds a post back, as a word that reaches is ended by. */
export function holdsAPostBack(typed: string): boolean {
	return typed.split(/[.!?;]+(?:\s+|$)|\n+/).some((sentence) => {
		if (LEAVES.test(sentence)) return true;
		if (!NO_OR_WAIT.test(sentence)) return false;
		if (OF_A_REVIEW.test(sentence)) return true;
		const words = sentence.trim().split(/\s+/).length;
		return words <= SHORT_MOST && STOPS.test(sentence);
	});
}
