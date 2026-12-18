/**
 * A shell command that only waits and asks its node to carry the
 * session that runs it: `sleep 75; mycelium carry QUEST --to MACHINE
 * --itself --why WORDS`, or a loop that asks until it is taken.
 *
 * Every background command but a wait claims heavy work, and a claim
 * refuses an ordered carry (only-waits.ts). A session that asks to
 * move itself from the background, so that it rests when its node
 * tells it, was so refused the carry it asked for, for the command
 * that asked it: on 18 December 2026 three of six such carries were
 * refused, some of them sessions leaving machines that must seat
 * none. The command still claims, since a carry its node chose would
 * stop an asking the session has yet to make. Only the carry the
 * session asked of itself sets that claim aside
 * (extensions/mesh-workflow/leases/own-ask.ts): stopping the command
 * then loses nothing but another asking.
 *
 * It is read as narrowly as a wait is. Each step that asks is read as
 * `true`, and what the command then says must only wait. A step asks
 * where `mycelium carry` stands at its start, under a time limit at
 * most, with `--itself` a word of its own. The program is named bare,
 * or by its path in the nix store or the system's profile, which no
 * session writes; between it and `carry` stand only its realm and
 * its socket, as `mycelium --realm work carry` is typed on a machine
 * of several realms (five of the eight such carries of 18 December).
 * Every word of the step is plain, a name read, or quoted with
 * nothing in it that expands but a name; and what it prints goes
 * nowhere, to another stream or to a file such a word names. A name
 * read may make any word, and still only a word `mycelium carry` is
 * asked with. A backslash is read nowhere, as in a wait. Anything
 * else claims as before, and its carry is refused as before: a build
 * that ends by asking is work, and so is a loop that reads the
 * answer with a `case`, which no wait is read past. Such a command
 * is told so as it starts (held-sleep.ts).
 */

import { onlyWaits } from "./only-waits.ts";
import type { ProgramText } from "./timed-wait.ts";

/** A name read, as `$to`. */
const NAME = /\$[A-Za-z_]\w*/.source;

/**
 * One word of a step that asks: plain letters, names read, and quoted
 * parts that expand nothing but a name.
 */
const WORD = `(?:[\\w.,:=@%+/~-]|${NAME}|"(?:[^"$\`]|${NAME})*"|'[^']*')+`;

/** Where what a step prints may go: another stream, or a file a word names. */
const SENT = `[ \\t]*(?:[12]?>&[12]|(?:[12]|&)?>>?[ \\t]*${WORD})`;

/**
 * Where a step starts: the command's start, or past a `;`, a line's
 * end, `&&`, `||` or the `$(` of a substitution; then the shell's
 * words that run nothing, and a time limit in whole seconds.
 */
const STARTS =
	/(?<=(?:^|[;\n]|&&|\|\||\$\()[ \t]*(?:(?:do|then|else|elif|if|while|until|!)[ \t]+)*(?:timeout[ \t]+\d+[smh]?[ \t]+)?)/
		.source;

/**
 * The program as a step may name it: bare, or by its path in the nix
 * store or the system's profile.
 */
const PROGRAM =
	/(?:\/nix\/store\/[\w.+-]+\/bin\/|\/run\/current-system\/sw\/bin\/)?mycelium/
		.source;

/** What may stand between the program and `carry`: its realm and its socket. */
const REACHED = `(?:[ \\t]+--(?:realm|socket)(?:=|[ \\t]+)${WORD})*`;

/** A step that runs `mycelium carry`, its words in the first group. */
const CARRIES = new RegExp(
	`${STARTS}${PROGRAM}${REACHED}[ \\t]+carry((?:[ \\t]+${WORD})*)(?:${SENT})*`,
	"y",
);

/** Each word of a step's words. */
const EACH_WORD = new RegExp(WORD, "g");

/** The word that makes a carry the asking session's own. */
const ITSELF = "--itself";

/** What a step that asks is read as: a word that runs and changes nothing. */
const ASKED = "true";

/**
 * `command` with each step that asks its session's own carry read as
 * `true`, and how many it held. Quoted words are passed over whole, so
 * a step named inside one is no step; undefined where a quote pairs
 * with none.
 */
function asksRead(
	command: string,
): { readonly rest: string; readonly asks: number } | undefined {
	let rest = "";
	let asks = 0;
	for (let at = 0; at < command.length; ) {
		const char = command[at] ?? "";
		if (char === '"' || char === "'") {
			const end = command.indexOf(char, at + 1);
			if (end < 0) return undefined;
			rest += command.slice(at, end + 1);
			at = end + 1;
			continue;
		}
		CARRIES.lastIndex = at;
		const step = char === "m" || char === "/" ? CARRIES.exec(command) : null;
		const words: readonly string[] = step?.[1]?.match(EACH_WORD) ?? [];
		if (step && words.includes(ITSELF)) {
			rest += ASKED;
			asks++;
			at = CARRIES.lastIndex;
			continue;
		}
		rest += char;
		at++;
	}
	return { rest, asks };
}

/**
 * Whether `command` only waits and asks its node to carry the session
 * that runs it: it holds a step that asks, and with each such step
 * read as `true` it only waits (only-waits.ts), a program `program`
 * says this machine names as only waiting counted.
 */
export function asksOwnCarry(command: string, program?: ProgramText): boolean {
	if (command.includes("\\")) return false;
	const read = asksRead(command);
	return read !== undefined && read.asks > 0 && onlyWaits(read.rest, program);
}

/**
 * Whether `label`, a background job's, reads whole as such an asking:
 * one cut short, ending `...`, could hide anything past where it was
 * cut.
 */
export function wholeAsk(label: string, program?: ProgramText): boolean {
	return !label.endsWith("...") && asksOwnCarry(label, program);
}
