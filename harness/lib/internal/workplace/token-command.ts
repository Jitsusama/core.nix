/**
 * The command a machine's launcher resolves its gateway key with, as
 * its config tells it:
 *
 *     "sections": { "workplace": { "tokenCommand": ["PROGRAM", "WORD"] } }
 *
 * The package holds no program's name. A launcher resolves one key as
 * it starts a pi, by a command of its place of work that prints the
 * key its cache holds; a host outlives that key, so it runs the same
 * command again when the key is due (`host/service/gateway-key.ts`).
 * The machine names the command here, as the list of its words, the
 * program first: it is run as it is written, by no shell. The host
 * runs it as the person, outside every fence, so it takes the command
 * from the home folder's own config alone, which no fenced command
 * writes (`own-config.ts`), whatever config home it was started with.
 *
 * It is settled as the section's other keys are (`workplace.ts`): on
 * its own, a key spelt another way refused rather than passed over, and
 * a section written beside `sections` told apart from none. It is in
 * this section and not the host's, where the launcher's variables are:
 * it is a fact of where the machine works, and «host» in this package
 * is the pi host that carries conversations. A command that can't be
 * read is run by nobody: a host with no key in its environment then
 * fails each request, saying why, as one told no command does.
 */

import type { ConfigLoadResult } from "../config/loader.ts";
import {
	type KeyRead,
	type KeyUnread,
	meant,
	type SettledKey,
	settledOne,
	whyKeyUnread,
} from "./workplace.ts";

/** The key the command is told by. */
const KEY = "tokenCommand";

/** How many words a command is told in at most, its program among them. */
const MOST_WORDS = 16;

/**
 * One word of a command: letters, digits and the marks a program's
 * path and its flags are written in, 1 to 256 long. Nothing else is
 * taken: no space, quote or line's end, which a line's reader would
 * part a word at. That keeps one word one word and no more: a list of
 * them still reads as a sentence, so what a model reads says the
 * program and how many words follow it, never the words
 * (`quest config`, the host's journal).
 */
const WORD = /^[A-Za-z0-9._/=:@%+,-]{1,256}$/u;

/** The shape in words, as every sentence about it says. */
const TOKEN_COMMAND_RULE = `a command as a list of 1 to ${MOST_WORDS} words, its program first, as a bare name or a path from the root, and led by no hyphen, each of 1 to 256 letters, digits and the marks . _ / = : @ % + , -`;

/** Whether `value` is one word of a command. */
function isWord(value: unknown): value is string {
	return typeof value === "string" && WORD.test(value);
}

/**
 * Whether `word` names a program as the host may find it: a bare
 * name, looked for along the host's PATH, or a path from the root.
 * A path from wherever the host stands names a different program on
 * each machine, and a leading hyphen reads as a flag.
 */
function isProgram(word: string): boolean {
	return !word.startsWith("-") && (word.startsWith("/") || !word.includes("/"));
}

/** Whether `value` is a command in the shape read. */
function isCommand(value: unknown): value is readonly string[] {
	if (!Array.isArray(value) || value.length > MOST_WORDS) return false;
	const words: readonly unknown[] = value;
	const [program] = words;
	return isWord(program) && isProgram(program) && words.every(isWord);
}

/**
 * A told command as a line a model reads may say it: its program, and
 * how many words follow, never the words themselves.
 */
export function commandNamed(command: readonly string[]): string {
	const more = command.length - 1;
	if (more === 0) return `${command[0]}, with no word after it`;
	return `${command[0]}, with ${more} ${more === 1 ? "word" : "words"} after it`;
}

/**
 * `tokenCommand` as `section` tells it, untold where it names none.
 * The key with its last word in the plural is the likeliest slip, and
 * is refused with the spellings `meant` knows.
 */
function tokenCommandIn(
	section: Record<string, unknown>,
): KeyRead<readonly string[]> {
	const slipped = (key: string) =>
		meant(KEY, key) || key === "tokenCommands" || meant("tokenCommands", key);
	if (Object.keys(section).some(slipped)) return { ok: false };
	const { tokenCommand } = section;
	if (tokenCommand === undefined) return { ok: true, value: undefined };
	return isCommand(tokenCommand)
		? { ok: true, value: tokenCommand }
		: { ok: false };
}

/** The command `loaded` settles: told, untold, or unread and how. */
export function settledTokenCommand(
	loaded: ConfigLoadResult,
): SettledKey<readonly string[]> {
	return settledOne(loaded, tokenCommandIn);
}

/**
 * Why the config left its token command unread, in fixed words a model
 * may read: what failed and what would mend it, with nothing of the
 * config's own text. `config` is what the file is called, where it
 * isn't the machine's own.
 */
export function whyNoTokenCommand(how: KeyUnread, config?: string): string {
	return whyKeyUnread(how, KEY, TOKEN_COMMAND_RULE, config);
}
