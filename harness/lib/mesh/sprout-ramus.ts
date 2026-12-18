/**
 * The ramus a sprout names for its lane to extend: the words mycelium
 * takes it by, and how an answer says that nothing began, so the same
 * piece can be started as a cell of its own.
 *
 * A session on a cloud machine starts a piece of its hypha's own work
 * as a ramus under that hypha. The ramus is germinated where the
 * session stands, and its lane may land on a machine beside it that
 * holds none of it, so the sprout names the ramus (`--quest`) and asks
 * that the machine the lane lands on be given it to write first
 * (`--give`): its node gives it, or starts nothing. A node's own
 * socket gives nothing so and refuses the word, so it is said at a
 * worker's socket alone.
 *
 * Four things begin nothing, and each is met by the same sprout naming
 * no hypha: this machine's mycelium is from before one of the two
 * words, its node is from before `give`, the hypha can't be given, or
 * the socket asked gives none. The first is the parser's own refusal,
 * read by its exit. The other three are a node's refusal, and no key
 * of its answer says yet whether anything began: until one does, the
 * clause every such refusal holds is the only tell. A refusal without
 * it says nothing either way, since a node may refuse after the start
 * was asked of the lane's machine, where a session may have begun and
 * the hypha stays given.
 */

/** The flag mycelium takes the hypha a sprout's session extends by. */
const QUEST_FLAG = "--quest";

/** The flag that asks the machine its lane lands on be given that hypha. */
const GIVE_FLAG = "--give";

/** What of a sprout names a hypha for its session to extend. */
interface NamesHypha {
	readonly quest?: string;
	readonly give?: true;
}

/**
 * The words `mycelium sprout` is run with for the hypha `sprouting`
 * names, or nothing where it names none: the hypha, and that it be
 * given where the sprout asks so.
 */
export function hyphaArguments(sprouting: NamesHypha): string[] | undefined {
	const hypha = sprouting.quest?.trim();
	if (!hypha) return undefined;
	return [`${QUEST_FLAG}=${hypha}`, ...(sprouting.give ? [GIVE_FLAG] : [])];
}

/**
 * Whether this machine's mycelium is from before a sprout named a
 * hypha or asked that it be given, by `knowsNo`, which says whether
 * its parser refused a flag: only of a sprout that names one.
 */
export function takesNoHypha(
	sprouting: NamesHypha,
	knowsNo: (flag: string) => boolean,
): boolean {
	if (!sprouting.quest?.trim()) return false;
	return [QUEST_FLAG, GIVE_FLAG].some(knowsNo);
}

/** Why nothing began where this machine's mycelium is from before either word. */
export const TAKES_NO_HYPHA =
	"this machine's mycelium is from before a sprout could name the hypha its session extends and ask that it be given, so nothing was asked and nothing began";

/**
 * The clause a node's refusal holds where it refused before anything
 * began, as mycelium writes it. No key of the answer says so yet, so
 * these words, whole and exact, are read in its place and nothing
 * else of the sentence is.
 */
const NOTHING_BEGAN = "so nothing was started: ";

/** What of a sprout's answer says whether anything began. */
interface Unbegun {
	readonly ok: boolean;
	readonly reason?: string;
	readonly mayLand?: true;
	readonly nothingStarted?: true;
	readonly nothingAsked?: true;
}

/**
 * Whether `answer`, to a sprout that named a hypha, says nothing
 * began: no node was asked, or the node asked refused in the clause
 * that says so. Any other refusal is not known to have begun nothing.
 */
export function beganNothing(answer: Unbegun): boolean {
	if (answer.ok || answer.mayLand) return false;
	if (answer.nothingAsked) return true;
	return (
		answer.nothingStarted === true &&
		(answer.reason ?? "").includes(NOTHING_BEGAN)
	);
}
