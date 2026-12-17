/**
 * What a session's arrival says of where and under what it starts:
 * the answers of `pi-carry where` and `pi-carry fence`, and the same
 * two said by `pi-carry arrive --say` as its last lines.
 *
 * A room's launcher needs both before it starts pi: the folder to
 * enter and what to set `PI_SANDBOX` to. It asked each of a pi-carry
 * of its own after the arrival's, three starts of the program for one
 * carried session, and a start costs 0.7 to 1 s before it does
 * anything (five runs on a room, 17 December 2026: the program's
 * modules are read and turned each time). An arrival has the done
 * file in hand as it ends, so asked with `--say` it says them itself
 * and the launcher starts the program once.
 *
 * The words are plain lines, as the two verbs print them, since the
 * shell that reads them can't read JSON. An arrival's own lines are
 * JSON objects, so the words come after every one of them, and only
 * from an arrival that came whole: a launcher takes the last lines of
 * a run that ended 0 and nothing of any other. Each word asked is one
 * line whatever it says, an empty one where its verb would print
 * nothing, so the lines are counted from the end by the words asked.
 *
 * A pi-carry from before this refuses `--say` as it refuses any flag
 * it doesn't know, before it reads a done file, so a launcher that
 * meets one asks the two verbs as it did.
 */

import { arrivedIn } from "./arrive.ts";
import { sandboxAsking } from "./fence.ts";
import { doneFileOf, readHandover } from "./handover.ts";

/** A word an arrival says of the session it brought. */
export type ArrivedWord = "where" | "fence";

const WORDS: readonly ArrivedWord[] = ["where", "fence"];

/** Said where `--say` is asked wrongly. */
export const SAY_HOW =
	"Say what an arrival says last with --say where, --say fence or --say where,fence, and to arrive alone.";

/** Where an arrived session's done file lies, and what places it. */
export interface ArrivedAt {
	/** The handover folder of the machine it left. */
	readonly handover: string;
	readonly session: string;
	readonly home: string;
	/** Its hypha's scratch on this machine. */
	readonly scratch: string;
}

/**
 * The words `--say` asks of the verb `verb`, in the order asked: none
 * where it wasn't given. Nothing where it is asked wrongly: of a verb
 * other than arrive, with a word that isn't one, with one twice or
 * with none.
 */
export function saysAsked(
	say: string | undefined,
	verb: string | undefined,
): readonly ArrivedWord[] | undefined {
	if (say === undefined) return [];
	if (verb !== "arrive") return undefined;
	const asked = say.split(",");
	const words = asked.filter((word): word is ArrivedWord =>
		WORDS.some((known) => known === word),
	);
	return words.length === asked.length && new Set(words).size === words.length
		? words
		: undefined;
}

/**
 * What `word` says of the session arrived at `at`, with no line's end:
 * the folder it starts in, or what `PI_SANDBOX` starts it under, empty
 * where an older harness carried it without saying. Nothing where no
 * done file names a session to arrive.
 */
export function arrivedSays(
	word: ArrivedWord,
	at: ArrivedAt,
): string | undefined {
	if (word === "where") {
		return arrivedIn(at.handover, at.session, at.home, at.scratch);
	}
	const done = readHandover(doneFileOf(at.handover, at.session));
	if (done?.sessionFile === undefined) return undefined;
	return done.fence === undefined ? "" : sandboxAsking(done.fence);
}

/**
 * The lines an arrival that came whole says last for `words`, one a
 * word, in their order: empty for a word that says nothing or can't
 * be said, so the count holds.
 */
export function saidLast(words: readonly ArrivedWord[], at: ArrivedAt): string {
	return words.map((word) => `${arrivedSays(word, at) ?? ""}\n`).join("");
}
