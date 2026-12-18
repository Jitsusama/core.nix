/**
 * The word a sprout gives that the session it starts stays on the
 * machine it starts on, and why, as `mycelium sprout` is asked it
 * (presence-stays.ts says what the word is and what comes of it).
 *
 * It goes as `--stays=WHY`, which the node lays in the session's seed
 * and nowhere else, so the session's own start reads it. It is never
 * left out to get a start: a session started without it is carried
 * off as any other, which is the harm the word is for, so a mycelium
 * or a node from before the word starts nothing and says so. The
 * node's own refusals come back in its words: of a why out of shape,
 * of a node from before the word, and of a start that would land on
 * a machine made to be emptied.
 *
 * The program is known by its file's name, never by the whole word
 * it is run by: a sprout runs the build its machine's node runs, by
 * that build's whole path, and one the search path finds by name
 * where the node names none. A word put in only for the one spelling
 * would go unsaid on the other, and the start would begin without it.
 *
 * In a file of its own because sprout.ts is at its length: the word
 * is put into the arguments as the program is run, and a parser's
 * refusal of it is read from that run.
 */

import { basename } from "node:path";
import { WHY_MOST, whyOf } from "./presence-stays.ts";
import { knowsNo, type RunProgram } from "./sprout.ts";

/** The flag mycelium takes a sprout's word that its session stays under. */
const STAYS_FLAG = "--stays";

/** The file's name of the program a sprout is asked of, however it is run. */
const MYCELIUM = "mycelium";

/** How many of `mycelium sprout`'s arguments stand before its flags. */
const BEFORE_FLAGS = ["sprout", "-o", "json"].length;

/**
 * Why nothing began where this machine's mycelium is from before a
 * sprout could say its session stays.
 */
export const BEFORE_STAYS =
	"this machine's mycelium is from before a sprout could say why its session stays (--stays), so nothing was started, since without the word its session would be carried as any other. Ask again without stays for such a session, or with it once this machine's mycelium is newer";

/**
 * Why a call's `stays` starts nothing, before anything is asked, or
 * nothing where it is a why or the call gives none.
 */
export function staysRefused(said: string | undefined): string | undefined {
	if (said === undefined || whyOf(said) !== undefined) return undefined;
	const line = said.replace(/\s+/g, " ").trim();
	const what =
		line === ""
			? "empty"
			: line.length > WHY_MOST
				? `${line.length} characters long`
				: "without a letter in it";
	return `a sprout's \`stays\` is one line of 1 to ${WHY_MOST} characters saying why its session stays where it starts, and this one is ${what}: say why in a sentence, or leave the word out`;
}

/** A sprout's runs, saying the word, and what its parser made of it. */
export interface StaysSaying {
	/** `mycelium sprout` run with the word first among its flags. */
	readonly run: RunProgram;
	/** Whether this machine's mycelium turned the word away unasked. */
	readonly unknown: () => boolean;
}

/**
 * `run` saying `said` on each `mycelium sprout` it runs, first of its
 * flags, so a mycelium from before the word refuses it by name
 * whatever else it doesn't know; `run` itself where the call gives no
 * word. A parser refuses before any node is asked, so a run it
 * refused began nothing.
 */
export function sayingStays(
	run: RunProgram,
	said: string | undefined,
): StaysSaying {
	const why = whyOf(said);
	if (why === undefined) return { run, unknown: () => false };
	let unknown = false;
	return {
		run: async (program, args, options) => {
			if (basename(program) !== MYCELIUM || args[0] !== "sprout") {
				return run(program, args, options);
			}
			const ran = await run(
				program,
				[
					...args.slice(0, BEFORE_FLAGS),
					`${STAYS_FLAG}=${why}`,
					...args.slice(BEFORE_FLAGS),
				],
				options,
			);
			unknown ||= knowsNo(STAYS_FLAG, ran);
			return ran;
		},
		unknown: () => unknown,
	};
}
