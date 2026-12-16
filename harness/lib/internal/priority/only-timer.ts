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
 * What is run again unasked must change nothing, so a timer is a
 * closed shape and never a guess from a command's words: `sleep` of a
 * plain number, then only `date` and `echo` steps, whose substitutions
 * run only `date`. It must also read whole as a wait (only-waits.ts),
 * which refuses a redirect to a file, a step behind `&`, a changed
 * `PATH` and every corner of bash that reader was hardened against.
 * Anything else that waits is still stopped and said, as before.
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

/** A quoted word, which holds no step of its own. */
const QUOTED = /"[^"]*"|'[^']*'/g;

/** Where a timer's steps end. */
const SEPARATORS = /;|&&|\n/;

/** A step that says the time or some words. */
const SAYS = /^(?:date|echo)(?:[ \t]|$)/;

/** A substitution's opening, `$((` aside, which is arithmetic. */
const SUBSTITUTION = /\$\((?!\()/g;

/** A substitution that runs `date`. */
const DATE_SUBSTITUTION = /^\$\([ \t]*date(?:[ \t)]|$)/;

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
	for (const { index } of rest.matchAll(SUBSTITUTION)) {
		if (!DATE_SUBSTITUTION.test(rest.slice(index))) return undefined;
	}
	// Read with each quoted word emptied, so a `;` inside one ends no
	// step. A quote paired otherwise than bash pairs it can only show a
	// step that isn't there, which is then refused, or hide one that
	// reads whole as a wait, which changes nothing.
	const steps = rest
		.replace(QUOTED, '""')
		.split(SEPARATORS)
		.map((step) => step.trim())
		.filter((step) => step !== "");
	if (!steps.every((step) => SAYS.test(step))) return undefined;
	return { seconds, rest };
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
