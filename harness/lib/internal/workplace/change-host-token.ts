/**
 * How a machine asks for its change host's token, and what it hands a
 * fenced command with it, as its config tells them:
 *
 *     "sections": { "workplace": { "changeHostToken": {
 *       "command": ["PROGRAM", "WORD"],
 *       "fresh": "WORD",
 *       "variables": { "token": "NAME", "host": "NAME" }
 *     } } }
 *
 * The package holds no program's name and no variable's. Where a place
 * of work keeps its changes on a host of its own
 * (`change-host.ts`), a program of that place prints a token for the
 * host, and the place's tools read it from two variables: the token's
 * and the host's. The fence asks the program outside and hands each
 * fenced command the two (`../sandbox/host-token.ts`), and which
 * program, with which words, into which variables, is a fact of the
 * place. The machine names them here: the program is run with the
 * command's other words, then the host, then `fresh` where a token
 * minted afresh is asked for and the machine names a word for that.
 * What it prints is taken only where it is a JWT that names its
 * expiry, since that is how the fence knows when to ask again: a
 * program that prints any other token hands a fenced command none.
 *
 * The program runs as the person, outside every fence, so it is a
 * bare name, looked for in {@link HOST_TOKEN_FOLDER} alone, where a
 * place's installer puts its programs and only root writes
 * (`../sandbox/system-program.ts`), and never a path: and the fence
 * takes the key from the home folder's own config alone, which no
 * fenced command writes (`own-config.ts`). A variable is a name in
 * capital letters that says what it holds, the token's ending `_TOKEN`
 * and the host's `_HOST`, and never one a shell, a loader, git, a
 * forge's own tools or pi goes by, nor one the fence itself sets or
 * leaves out for a command (`../fence/fence-command.ts`): a token
 * under a name that changes how a command runs, or under one the fence
 * keeps from the tool that reads it, would go where nobody meant it.
 *
 * It is settled as the section's other keys are (`workplace.ts`): on
 * its own, a key spelt another way refused rather than passed over, and
 * a section written beside `sections` told apart from none. A key that
 * can't be read hands no token, as a host that can't be read does: a
 * fenced command takes less, never more.
 */

import type { ConfigLoadResult } from "../config/loader.ts";
import { fenceGoesBy } from "../fence/fence-command.ts";
import { isRecord } from "../record.ts";
import type { KeyRead, KeyUnread, SettledKey } from "./workplace.ts";
import { meant, settledOne, whyKeyUnread } from "./workplace.ts";

/** How a machine's change host's token is asked for and handed on. */
export interface HostTokenTold {
	/** The program that prints a token, then the words before the host. */
	readonly command: readonly string[];
	/** The word after the host that asks for a token minted afresh. */
	readonly fresh?: string;
	/** The variables a fenced command is handed. */
	readonly variables: {
		/** The one that holds the token. */
		readonly token: string;
		/** The one that holds the host the token is for. */
		readonly host: string;
	};
}

/** The key they are told by. */
const KEY = "changeHostToken";

/** How many words a command is told in at most, its program among them. */
const MOST_WORDS = 8;

/**
 * A program's bare name: letters, digits, dots, hyphens and
 * underscores, led by a letter or digit, at most 64 long. No slash, so
 * it is looked for only where root alone puts programs.
 */
const PROGRAM = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/**
 * One word of a command: letters, digits and the marks a flag is
 * written in, 1 to 64 long, with no space, quote or line's end.
 */
const WORD = /^[A-Za-z0-9._=:@%+,-]{1,64}$/u;

/** A variable's name: capitals, digits and underscores, led by a capital. */
const VARIABLE = /^[A-Z][A-Z0-9_]{0,63}$/u;

/** What the token's variable ends in, and the host's. */
const TOKEN_ENDS = "_TOKEN";
const HOST_ENDS = "_HOST";

/**
 * The one folder the program is looked for in: where a place's
 * installer puts its programs, which only root writes, and never the
 * system's own profiles.
 */
export const HOST_TOKEN_FOLDER = "/usr/local/bin";

/**
 * How names open that no token is handed under: what a loader and a
 * shell read as code to run, git's and a forge's tools' own, which the
 * fence's doors answer for, and pi's own, which say what a session is.
 * The names the fence itself sets or leaves out are its own to say
 * ({@link fenceGoesBy}); a name a shell finds its programs or its home
 * by ends as neither a token's nor a host's does.
 */
const KEPT_OPENINGS = [
	"PI_",
	"LD_",
	"DYLD_",
	"BASH_FUNC_",
	"GIT_",
	"GH_",
	"GITHUB_",
] as const;

/** The shape in words, as every sentence about it says. */
const HOST_TOKEN_RULE = `a set holding command, a list of 1 to ${MOST_WORDS} words whose first is a program's bare name, at most fresh, one word, and variables, a set of token, a name ending ${TOKEN_ENDS}, and host, a name ending ${HOST_ENDS}, each in capital letters, digits and underscores led by a letter, and neither a name a loader, a shell's functions, git, a forge's tools, a cloud's tools, the fence or pi goes by; the program is looked for in ${HOST_TOKEN_FOLDER} alone and must print a JWT that names its expiry`;

/** Whether `value` is a variable that ends in `ends` and may be handed. */
function isVariable(value: unknown, ends: string): value is string {
	return (
		typeof value === "string" &&
		VARIABLE.test(value) &&
		value.length > ends.length &&
		value.endsWith(ends) &&
		!KEPT_OPENINGS.some((opening) => value.startsWith(opening)) &&
		!fenceGoesBy(value)
	);
}

/** Whether `value` is one word of a command. */
function isWord(value: unknown): value is string {
	return typeof value === "string" && WORD.test(value);
}

/** Whether `record` holds no key but `keys`. */
function holdsOnly(
	record: Record<string, unknown>,
	keys: readonly string[],
): boolean {
	return Object.keys(record).every((key) => keys.includes(key));
}

/** The command as it is written, or nothing where it isn't in the shape read. */
function commandIn(value: unknown): readonly string[] | undefined {
	if (!Array.isArray(value) || value.length > MOST_WORDS) return undefined;
	const words: readonly unknown[] = value;
	const [program] = words;
	return typeof program === "string" &&
		PROGRAM.test(program) &&
		words.every(isWord)
		? words.filter(isWord)
		: undefined;
}

/** The two variables as they are written, or nothing where either isn't in the shape read. */
function variablesIn(value: unknown): HostTokenTold["variables"] | undefined {
	if (!isRecord(value) || !holdsOnly(value, ["token", "host"])) {
		return undefined;
	}
	const { token, host } = value;
	return isVariable(token, TOKEN_ENDS) && isVariable(host, HOST_ENDS)
		? { token, host }
		: undefined;
}

/** The whole of what is told, or nothing where a part isn't in the shape read. */
function toldIn(value: unknown): HostTokenTold | undefined {
	if (!isRecord(value)) return undefined;
	if (!holdsOnly(value, ["command", "fresh", "variables"])) return undefined;
	const command = commandIn(value.command);
	const variables = variablesIn(value.variables);
	const { fresh } = value;
	if (command === undefined || variables === undefined) return undefined;
	if (fresh === undefined) return { command, variables };
	return isWord(fresh) ? { command, fresh, variables } : undefined;
}

/**
 * `changeHostToken` as `section` tells it, untold where it names none.
 * The key in the plural is the likeliest slip, and is refused with the
 * spellings `meant` knows.
 */
function hostTokenIn(section: Record<string, unknown>): KeyRead<HostTokenTold> {
	const slipped = (key: string) =>
		meant(KEY, key) ||
		key === "changeHostTokens" ||
		meant("changeHostTokens", key);
	if (Object.keys(section).some(slipped)) return { ok: false };
	const { changeHostToken } = section;
	if (changeHostToken === undefined) return { ok: true, value: undefined };
	const told = toldIn(changeHostToken);
	return told === undefined ? { ok: false } : { ok: true, value: told };
}

/** What `loaded` settles: told, untold, or unread and how. */
export function settledHostToken(
	loaded: ConfigLoadResult,
): SettledKey<HostTokenTold> {
	return settledOne(loaded, hostTokenIn);
}

/**
 * Why the config left its change host's token unread, in fixed words a
 * model may read: what failed and what would mend it, with nothing of
 * the config's own text. `config` is what the file is called, where it
 * isn't the machine's own.
 */
export function whyNoHostToken(how: KeyUnread, config?: string): string {
	return whyKeyUnread(how, KEY, HOST_TOKEN_RULE, config);
}
