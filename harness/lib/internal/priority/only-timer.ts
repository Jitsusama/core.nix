/**
 * A shell command that is only a timer: it sleeps a number of seconds
 * and then says the time or some words, and nothing else.
 *
 * A command that only waits is stopped by a carry to another machine,
 * and its session was told where it landed, in a turn of its own, to
 * start it again (lib/jobs/leaving.ts). On 16 December 2026 ninety-one
 * sessions had waits out, most of them a waker of this shape, and a
 * session woken by its move rather than by its timer spends a turn to
 * lay the same timer again from its start. A timer is the one wait
 * whose whole meaning is a time, which every machine tells alike, so
 * the harness runs it again itself where the session lands, with the
 * sleep it had left, and the session wakes when it would have.
 *
 * What is run again unasked must change nothing and read nothing of
 * the machine it left, so a timer is a closed shape and never a guess
 * from a command's words: `sleep` of a plain number, then only `date`
 * and `echo` steps, whose substitutions run only `date`. Every
 * character past the sleep is read as a word of such a step or as the
 * end of one, and a command with one that is neither is no timer: a
 * pipe, an `||`, a redirection, a bracket, a second command inside a
 * substitution. `date` takes only the words that say a time, never
 * one that sets the clock or reads a file. It must also read whole as
 * a wait (only-waits.ts), with every corner of bash that reader was
 * hardened against. Anything else that waits is still stopped and
 * said, as before, but the other shapes of a time that timed-wait.ts
 * reads beside this one.
 */

import { onlyWaits } from "./only-waits.ts";

/** A timer: how long it sleeps, and what it runs once it has. */
export interface Timer {
	/** How long its sleep is, in seconds. */
	readonly seconds: number;
	/** The command past its sleep, from the separator on; empty for a bare sleep. */
	readonly rest: string;
}

/** How many seconds each of sleep's unit letters stands for. */
const UNIT_SECONDS: Readonly<Record<string, number>> = {
	"": 1,
	s: 1,
	m: 60,
	h: 3600,
	d: 86_400,
};

/**
 * A timer's sleep, at the command's start: a plain number, with a
 * fraction and a unit letter as sleep takes them, and then the end of
 * its step. No variable, no second operand, no option.
 */
const SLEEP =
	/^[ \t\n]*sleep[ \t]+(\d+(?:\.\d+)?)([smhd]?)(?=[ \t]*(?:;|&&|\n|$))/;

/** A variable read as it stands, never worked on as `${...}` works one. */
const VARIABLE = String.raw`\$(?:[A-Za-z_]\w*|\?)`;

/** How a substitution that runs `date` opens. */
const DATE_OPENS = String.raw`\$\([ \t]*date(?![^ \t)])`;

/**
 * What such a substitution hands `date`, up to its closing bracket:
 * no end of a step, pipe, redirection, bracket or substitution of its
 * own, so `date` is all it runs.
 */
const DATE_HANDED = String.raw`[^()|;&<>\`$\\\n#]*`;

/** A substitution that runs `date` and nothing after it. */
const DATE_RUNS = String.raw`${DATE_OPENS}${DATE_HANDED}\)`;

/**
 * A word of a step, piece by piece: plain characters, a quoted word,
 * a variable or a `date` substitution. Inside double quotes only the
 * last two expand, so only they may hold a `$` there.
 */
const WORD = String.raw`(?:[^\s;&|<>()\`$\\'"#]+|'[^']*'|"(?:[^"$\`\\]|${VARIABLE}|${DATE_RUNS})*"|${VARIABLE}|${DATE_RUNS})+`;

/** What a timer holds past its sleep: a step's end, a blank or a word. */
const PART = new RegExp(String.raw`(;|&&|\n)|[ \t]+|(${WORD})`, "y");

/** Each `date` substitution, what it hands `date` in the first group. */
const EACH_DATE_RUNS = new RegExp(
	String.raw`${DATE_OPENS}(${DATE_HANDED})\)`,
	"g",
);

/** A word wholly in one pair of quotes, what it holds in the second group. */
const QUOTED = /^(['"])(.*)\1$/s;

/** A word `date` takes that says how the time is said, and sets nothing. */
const DATE_SAYS =
	/^(?:\+.*|-u|-R|-I[a-z]*|--utc|--universal|--rfc-email|--iso-8601(?:=[a-z]+)?|--rfc-3339=[a-z]+|--date=.+)$/s;

/**
 * The steps of `text`, each as its words; nothing where a character
 * of it is neither a word of a step nor the end of one.
 */
function stepsOf(text: string): string[][] | undefined {
	const steps: string[][] = [[]];
	PART.lastIndex = 0;
	while (PART.lastIndex < text.length) {
		const part = PART.exec(text);
		if (!part) return undefined;
		if (part[1] !== undefined) steps.push([]);
		else if (part[2] !== undefined) steps.at(-1)?.push(part[2]);
	}
	return steps.filter((step) => step.length > 0);
}

/**
 * Whether `words` are all `date` takes to say a time: a format, how
 * it is said, and the time to say. A bare operand sets the clock, as
 * `-s` does, and `-f` and `-r` read a file, so each is refused.
 */
function saysATime(words: readonly string[]): boolean {
	for (let at = 0; at < words.length; at += 1) {
		const word = (words[at] ?? "").replace(QUOTED, "$2");
		if (DATE_SAYS.test(word)) continue;
		// The time to say is the word after it, whatever that reads as.
		if ((word === "-d" || word === "--date") && at + 1 < words.length) at += 1;
		else return false;
	}
	return true;
}

/** Whether `rest`, a timer's command past its sleep, only says. */
function onlySays(rest: string): boolean {
	const steps = stepsOf(rest);
	if (steps === undefined) return false;
	for (const [first, ...words] of steps) {
		if (first === "date" ? !saysATime(words) : first !== "echo") return false;
	}
	// What a substitution hands `date` is held to the same words.
	for (const [, handed] of rest.matchAll(EACH_DATE_RUNS)) {
		const inner = stepsOf(handed ?? "");
		if (inner === undefined || inner.length > 1) return false;
		if (!saysATime(inner[0] ?? [])) return false;
	}
	return true;
}

/**
 * `command` as a timer, or nothing when it is anything else. Only a
 * command that reads whole as a wait is one, so nothing here needs to
 * read bash better than that reader: this asks only whether the wait
 * is a sleep and then words.
 */
export function timerOf(command: string): Timer | undefined {
	const sleep = SLEEP.exec(command);
	if (!sleep || !onlyWaits(command)) return undefined;
	const seconds = Number(sleep[1]) * (UNIT_SECONDS[sleep[2] ?? ""] ?? 1);
	if (!Number.isFinite(seconds)) return undefined;
	const rest = command.slice(sleep[0].length);
	return onlySays(rest) ? { seconds, rest } : undefined;
}

/**
 * `command` with its sleep cut by the `spentMs` it has already slept,
 * never below nothing, in whole seconds rounded up so it never ends
 * early; nothing when `command` is no timer.
 */
export function timerWithLeft(
	command: string,
	spentMs: number,
): string | undefined {
	const timer = timerOf(command);
	if (timer === undefined) return undefined;
	const spent = Number.isFinite(spentMs) ? Math.max(0, spentMs) / 1000 : 0;
	const left = Math.max(0, Math.ceil(timer.seconds - spent));
	return `sleep ${left}${timer.rest}`;
}
