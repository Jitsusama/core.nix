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
 * That count is all a shell has, so a word that can't be said in one
 * line is said by none of them: a done file is a file a command can
 * write, and a folder it names with a line's end in it would have the
 * launcher read a folder, or a fence, that the writer chose. No done
 * file to read is the same. The arrival then ends 1 with why on
 * stderr, as each verb does, and the launcher starts nothing.
 *
 * The lines are waited for before the arrival ends: a pipe takes a
 * write when it has room, and a process that ends first loses it
 * under an end of 0.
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
 * other than arrive, given twice, since the lines are counted by one
 * list, with a word that isn't one, with one twice or with none.
 */
export function saysAsked(
	say: readonly string[] | undefined,
	verb: string | undefined,
): readonly ArrivedWord[] | undefined {
	if (say === undefined) return [];
	const [only, ...more] = say;
	if (verb !== "arrive" || only === undefined || more.length > 0) {
		return undefined;
	}
	const asked = only.split(",");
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

/** Where an arrival's last lines go, and why it couldn't say them. */
interface SaidTo {
	readonly stdout: { write(text: string, taken: () => void): unknown };
	readonly stderr: { write(text: string): unknown };
}

/**
 * Says last what `words` ask of the session an arrival brought whole,
 * a line a word in their order, and answers what the arrival ends
 * with: 0 once the lines are taken, and 1, having said why and no
 * word, where one can't be said in a line of its own.
 */
export async function lastSaid(
	words: readonly ArrivedWord[],
	at: ArrivedAt,
	to: SaidTo = process,
): Promise<0 | 1> {
	const said = words.map((word) => arrivedSays(word, at));
	const lines = said.filter(
		(one): one is string => one !== undefined && !/[\n\r]/.test(one),
	);
	if (lines.length < said.length) {
		const why = `The arrival came whole, but what --say asked can't be said of session ${at.session} in a line each: no done file in ${at.handover} names it, or the folder it starts in has a line's end in its name. Ask pi-carry where and pi-carry fence in its place.`;
		to.stderr.write(`${JSON.stringify({ kind: "failed", why })}\n`);
		return 1;
	}
	if (lines.length === 0) return 0;
	const text = lines.map((line) => `${line}\n`).join("");
	await new Promise<void>((taken) => to.stdout.write(text, taken));
	return 0;
}
