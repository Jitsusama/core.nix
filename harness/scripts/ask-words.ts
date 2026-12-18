/**
 * How the ask sensor reads words: what a line of his did with the ask
 * it followed, and the kind of decision an ask's own words put to him.
 *
 * Both are patterns of high precision, as the convention sensor's are,
 * kept apart from the reading of a session so a phrase missed or read
 * wrongly is mended here and nowhere else. Each of his phrases is one
 * he typed to a session between 16 November and 15 December 2026, or
 * its near spelling; tests/scripts/ask-words.test.ts holds them.
 */

/** The kind of decision an ask put to him, read from its own words. */
export type DecisionKind =
	| "production"
	| "spending"
	| "his-name"
	| "no-undo"
	| "access"
	| "taste"
	| "go-ahead"
	| "choice"
	| "other";

/** Every kind of decision, his by the rules first. */
export const KINDS: readonly DecisionKind[] = [
	"production",
	"spending",
	"his-name",
	"no-undo",
	"access",
	"taste",
	"go-ahead",
	"choice",
	"other",
];

/**
 * His words that say, wherever he says them, that he should not have
 * been asked. Each is a phrase he typed to a session between 16
 * November and 15 December 2026, or its near spelling.
 */
const NOT_HIS_TO_ANSWER: readonly RegExp[] = [
	/why (?:are|r) you (?:the one )?asking/i,
	/why do you need (?:me|to ask)/i,
	/why (?:can'?t|cant|couldn'?t) you\b/i,
	/can'?t you (?:just )?(?:figure|decide|see|work)/i,
	/shouldn'?t (?:be )?(?:you )?asking me|should not be (?:asking|presenting) me|shouldn'?t be you asking/i,
	/\byou (?:can )?figure (?:it|this|that) out\b|figure (?:it|this|that) out (?:for )?yoursel(?:f|ves)/i,
	/(?:don'?t|do not) (?:have to|need to) ask/i,
	/need(?:s)? no permission|(?:don'?t|do not) need (?:my )?permission/i,
	/stop (?:asking|waiting on|blocking on) me|don'?t ask me/i,
	/should be able to answer|meaningless qu\w+/i,
	/something we sh\w+ be spending time on/i,
	/judge for (?:yourself|yourselves|themselves)/i,
	/should(?: not|n'?t) be blocking you/i,
	/give me your own view/i,
];

/**
 * His words that send an ask back only where one stands: said to a
 * session that asked nothing they are plain instructions ("dig in and
 * figure this out"), so they are read only in a line that follows an
 * ask.
 */
const SETTLE_IT: readonly RegExp[] = [
	/(?<!help me )(?<!help us )\bfigure (?:it|this|that|them|the [\w-]+(?: [\w-]+)?) out\b/i,
	/\byou decide\b|use your (?:own )?judge?ment/i,
	/make (?:a|the|your own) (?:correct |good )?decision/i,
	/micromanag/i,
	/see (?:this|it) through/i,
];

/** His words for an ask he could not read. */
const NOT_UNDERSTOOD: readonly RegExp[] = [
	/\bexplain\b/i,
	/what (?:are|r) you (?:even )?(?:asking|waiting)/i,
	/(?:are you|you are) waiting on me for something/i,
	/no (?:clue|idea) what/i,
	/i(?:'m| am) (?:(?:so|very|really|totally|still) )?(?:confused|lost)\b/i,
	/(?:more|enough|good) context/i,
	/(?:don'?t|do not) unde+rste*and/i,
	/help me understand|walk me through/i,
	/what questions?\b|what does (?:that|this|it) mean/i,
	/what (?:the fuck |the hell )?are you talking about/i,
	/marked as needing me/i,
];

/**
 * Whether a line of his says he should not have been asked, whatever
 * it follows: the lines counted a day beside the asks, which read
 * none where no session asked what was its own to settle.
 */
export function saysNotHisToAnswer(line: string): boolean {
	return NOT_HIS_TO_ANSWER.some((pattern) => pattern.test(line));
}

/**
 * A line of his that is a yes and nothing more: the session's own
 * choice stood, and he added nothing to it. Joel, 18 October 2026:
 * "stop waiting on me for slack messages when they are ones i would
 * just approve anyways".
 */
const BARE_YES =
	/^(?:(?:yes|yep|yeah|yup|y|ok|okay|sure|go|do it|proceed|approved?|agreed|lgtm|continue|carry on|please do|go ahead|go for it|sounds good|ship it|post it|merge it|send it|do that|that works|1)(?:,? (?:please|thanks|go ahead|do it|do that|go|proceed))?[.! ]*)$/i;

/**
 * What a line of his did with the ask it followed: said it was the
 * session's to settle, asked what was being asked, said a bare yes,
 * or answered with more. One line can answer three parts and send a
 * fourth back, so a part sent back is what the line is read as.
 */
export function whatHeDid(
	line: string,
): "answered" | "bare-yes" | "yours-to-settle" | "not-understood" {
	if (
		saysNotHisToAnswer(line) ||
		SETTLE_IT.some((pattern) => pattern.test(line))
	)
		return "yours-to-settle";
	if (NOT_UNDERSTOOD.some((pattern) => pattern.test(line)))
		return "not-understood";
	return BARE_YES.test(line.trim()) ? "bare-yes" : "answered";
}

/**
 * A session's words, on the line that takes its ask back, for an ask
 * it raises again elsewhere: carried to another machine, where the
 * session that arrives asks it anew. Read on 17 December 2026 on a
 * cloud machine: "Needs you: nothing, carried to another machine and
 * asked again there".
 */
const CARRIED =
	/\bcarried (?:to|over|across)\b|\bmoved to (?:another|a new|the other) (?:machine|session|room)\b|\basked (?:it )?again there\b/i;

/**
 * A session's words, on the line that takes its ask back, for an ask
 * he answered where the session's log holds no line of his: at a
 * gate's own panel, on a row, or in another session. Read the same
 * day: "Needs you: nothing, the write was approved and the draft is
 * open."
 */
const ANSWERED_ELSEWHERE =
	/\b(?:was|were|is|are|been|got) (?:approved|answered|granted|confirmed|picked|chosen|released)\b|\byou(?:'ve| have| had| already| just)* (?:approved|answered|granted|confirmed|picked|chose|said|decided|replied|released)\b|\byour (?:answer|yes|go|pick|approval|word|reply)\b/i;

/**
 * What became of an ask its session took back, read from the line
 * that did so: carried where it is asked again, answered by him in
 * another place, or taken back with no word of his, which is the
 * one a cell could have settled. A line that gives no reason reads
 * as that last.
 */
export function whyTakenBack(
	line: string,
): "carried" | "answered" | "taken-back" {
	if (CARRIED.test(line)) return "carried";
	return ANSWERED_ELSEWHERE.test(line) ? "answered" : "taken-back";
}

/** A kind of decision and the words of an ask that signal it. */
const KIND_PATTERNS: ReadonlyArray<readonly [DecisionKind, RegExp]> = [
	[
		"production",
		/\bproduction\b|\bprod\b|\bdeploy\w*|\brelease[sd]?\b|\broll(?:s|ed|ing)? ?out\b|\brollout\b|\bgo(?:es)? live\b|\bcut ?over\b/i,
	],
	[
		"spending",
		/\$\s?\d|\bspend\w*|\bpurchase\w*|\bpaid\b|\bbilling\b|\bbudget\b|\bquota\b|\bsubscription\b|\bper (?:month|day|hour)\b/i,
	],
	[
		"his-name",
		/\bin your name\b|\bas you\b|\bslack\b|\bdraft\b|\be-?mail\b|\bpost(?:s|ed|ing)?\b|\breply to\b|\bsend (?:it|this|the|a)\b|\bmessage to\b/i,
	],
	[
		"no-undo",
		/\bdelet\w+|\bdestroy\w*|\bdrop(?:s|ped|ping)?\b|\bwipe\w*|\bforce[- ]push\w*|\birreversibl\w+|can(?:'|no)t be undone|\bnothing undoes\b|\bpurg\w+|\breboot\w*|\brestart the machine\b/i,
	],
	[
		"access",
		/\blog ?in\b|\bsign[- ]?in\b|\bsso\b|\bpassword\b|\btoken\b|\bsecret\b|\bcredential\w*|\bkeys?\b|\b2fa\b|\byubikey\b|\bsudo\b|\bunlock\w*|\bplug\w*|\bgrant\w*|\bauthori[sz]\w+|\bon your (?:laptop|phone|machine|screen)\b/i,
	],
	[
		"taste",
		/\blooks? (?:to you|wrong|right|good|off)\b|\bwhat you see\b|\bfeels?\b|\btaste\b|\bdesign\w*|\bwording\b|\bname for\b|\bnaming\b|\brenam\w+|\bcolou?rs?\b|\bfonts?\b|\blayout\b|\bprefer\w*|\blike it\b|\btry (?:it|the)\b|\bread (?:it|the) \w+,? (?:and|then) (?:tell|say)\b|\bwhat to change\b|\bmock\w*|\breads? (?:wrong|right|well)\b|\bconvinc\w+/i,
	],
	[
		"go-ahead",
		/\byour (?:go|word|yes|ok|okay|say|call|approval|nod)\b|\bsay (?:go|yes|so|the word)\b|\bgo[- ]ahead\b|\bapprov\w+|\bconfirm\w*|\bpermission\b|\bmay i\b|\bshall i\b|\bshould i\b|\bok(?:ay)? to\b|\bwant me to\b|\bproceed\b|\bmerge\w*|\bpush\w*|\bswitch\w*|\bstart\b|\bcarry on\b|\bgo on\b/i,
	],
	[
		"choice",
		/\bwhich\b|\bwhether\b|\bchoose\b|\bchoice\b|\bpick\b|\boptions?\b|\beither\b|\bor\b|\bdecide\b|\bdecision\b|\bkeep\b/i,
	],
];

/** The kinds that are his to decide by the rules every session reads. */
export const HIS_BY_RULE: ReadonlySet<DecisionKind> = new Set([
	"production",
	"spending",
	"his-name",
	"no-undo",
	"access",
	"taste",
]);

/**
 * The kind of decision an ask's own words put to him: the first in the
 * order of {@link KINDS} whose words it says, so one that is his by a
 * rule is never read as a plain go.
 */
export function kindOfDecision(said: string): DecisionKind {
	for (const [kind, pattern] of KIND_PATTERNS) {
		if (pattern.test(said)) return kind;
	}
	return "other";
}
