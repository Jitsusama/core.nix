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
 *
 * The clause is read only where it closes the refusal's opening, the
 * words before its first colon, which are the asked node's own: what
 * follows may relay another machine's words, and none of those may
 * decide that a ramus is taken back and the piece started again. A
 * machine that writes the whole of a refusal can still say it; a mark
 * on the wire is what ends that.
 *
 * One refusal in the clause is no reason to start the piece another
 * way: the ramus named is extended by a session already, so the piece
 * is in work.
 */

import { nodesMycelium } from "./nodes-program.ts";
import type { RunProgram } from "./run-program.ts";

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
 * How long mycelium is given to say what a sprout takes: it reads no
 * socket for it, so it answers at once or not at all.
 */
const HELP_WAIT_MS = 5_000;

/**
 * Whether this machine's mycelium says a sprout takes the word that
 * asks a hypha be given, by what it prints of a sprout's own words,
 * run from `cwd`. Asked before a ramus is germinated, so a machine
 * from before the word germinates none only to regress it. Where it
 * prints nothing to read, it is taken to: its parser then refuses the
 * word itself, and the same piece starts as a cell of its own.
 */
export async function givesOnASprout(
	run: RunProgram,
	cwd: string,
): Promise<boolean> {
	const ran = await run(nodesMycelium(), ["sprout", "--help"], {
		cwd,
		timeoutMs: HELP_WAIT_MS,
	});
	if (ran.code !== 0 || !ran.stdout.includes(QUEST_FLAG)) return true;
	return ran.stdout.includes(GIVE_FLAG);
}

/**
 * The clause a node's refusal holds where it refused before anything
 * began, as mycelium writes it, closing the refusal's opening. No key
 * of the answer says so yet, so these words, whole and exact, are
 * read in its place.
 */
const NOTHING_BEGAN = "so nothing was started";

/**
 * The opening of a refusal, the words before its first colon, where
 * `reason` has one: the asked node's own, whatever it relays after.
 */
function opening(reason: string | undefined): string | undefined {
	const ends = (reason ?? "").indexOf(": ");
	return ends < 0 ? undefined : reason?.slice(0, ends);
}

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
		(opening(answer.reason) ?? "").endsWith(NOTHING_BEGAN)
	);
}

/** How a node opens its refusal of a hypha a session extends already. */
const EXTENDED =
	/ starts no second session on hypha \S+, which ([A-Za-z0-9-]+) extends, so nothing was started$/u;

/**
 * The address of the session that extends the hypha a sprout named,
 * where `answer` says nothing began because one does: the piece is in
 * work, so it is started no other way.
 */
export function extendedBy(answer: Unbegun): string | undefined {
	if (!beganNothing(answer)) return undefined;
	return EXTENDED.exec(opening(answer.reason) ?? "")?.[1];
}
