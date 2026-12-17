/**
 * A shell command whose whole meaning is a time, in the shapes
 * sessions write one: a timer (only-timer.ts), a sleep with words said
 * before it, a sleep until a clock time, and a loop until one.
 *
 * A timer that opens with its sleep follows its session to another
 * machine (shell-workflow's timer-again.ts). On 16 December 2026 the
 * wakers that didn't were written otherwise: `now=$(date -u +%s);
 * target=$(date -u -d "08:08" +%s); sleep $((target-now)); date -u`
 * was one session's hourly tick, `while [ "$(date -u +%s)" -lt
 * "$(date -u -d '2026-12-16 08:04' +%s)" ]; do sleep 20; done`
 * another's, and each held its session on a machine being emptied.
 *
 * What is run again unasked must change nothing, so each shape is
 * closed, step by step, and never a guess from a command's words. A
 * step is one of four things. It says: `date` and `echo`, judged
 * together as a timer's are. It names a time: a lowercase name given
 * `$(date +%s)`, a clock time read by `date -u -d`, or one less the
 * other. It sleeps: a plain number, or exactly a clock time less now.
 * Or it loops until a clock time. Arithmetic reads a name's value as
 * more arithmetic, which would run a substitution kept there, so a
 * name counts only where this command gave it one of those values.
 *
 * A clock time is a time of day with or without its date, read as
 * UTC, so every machine reads it alike. One with its date is the same
 * second whenever it is read. One without is the day's it was first
 * read on, and read again after midnight it would be the next day's:
 * said again, it is given the date of the day its wait began. A word
 * counted from the day it is read, as `tomorrow 08:00` is, has no such
 * date to give, so it is no such time and its command stays held.
 *
 * One wait more is no time at all: a program the machine's setting
 * names as only waiting (wait-programs.ts), run by `bash` with the
 * work it waits on as one plain word and, at most, its limit in
 * seconds. It stands where the sleep would, and is run again with
 * what is left of the limit it was given, never more than that. What
 * is run again is the text the machine read and summed, as bash's own
 * words (`bash -c`), with the path where bash names the program: the
 * path is never opened a second time for whoever writes there to
 * have changed.
 */

import { timerOf, timerWithLeft } from "./only-timer.ts";

const MS_PER_SECOND = 1000;

/**
 * A name this reads: lowercase from its first letter, so none is one
 * bash treats as special. `_` alone is one of those: bash gives it
 * the last word of each command it runs.
 */
const NAME = "[a-z][a-z0-9_]*";

/** The second it is now, as `date` says it. */
const NOW = String.raw`\$\(date(?:[ \t]+-u)?[ \t]+\+%s\)`;

/** A time of day, with or without its date, and nothing counted from today. */
const CLOCK = String.raw`(?:\d{4}-\d\d-\d\d[ T])?\d\d?:\d\d(?::\d\d)?Z?`;

/** The second a clock time is, read as UTC on every machine. */
const THEN = String.raw`\$\(date[ \t]+-u[ \t]+-d[ \t]+(?:'${CLOCK}'|"${CLOCK}")[ \t]+\+%s\)`;

/** One word of arithmetic: a time, a name, a minus or a bracket. */
const WORD = new RegExp(
	String.raw`(${THEN})|(${NOW})|\$?(${NAME})|(-)|[ \t()]+`,
	"y",
);

/** A value that is one reading of the clock and nothing more. */
const READING = new RegExp(`^(?:(${THEN})|${NOW})$`);

/** A step that gives a name a value, the value in the second group. */
const NAMES = new RegExp(`^(${NAME})=(.+)$`, "s");

/** Arithmetic, what it works out in the first group. */
const ARITHMETIC = /^\$\(\((.*)\)\)$/s;

/** A step that sleeps, what it sleeps in the first group. */
const SLEEPS = /^sleep[ \t]+(\S.*)$/s;

/** A plain number of seconds, as a timer's sleep is one. */
const PLAIN = /^\d+(?:\.\d+)?[smhd]?$/;

/**
 * What says whether a program only waits on this machine: the text of
 * the one at a path, as it was read and summed, or nothing where the
 * machine names no such program.
 */
export type ProgramText = (path: string) => string | undefined;

/** A loop's test that now is before a clock time, or not yet past it. */
const UNTIL_THEN = new RegExp(
	String.raw`^(?:while[ \t]+\[[ \t]+"${NOW}"[ \t]+-lt[ \t]+"${THEN}"|until[ \t]+\[[ \t]+"${NOW}"[ \t]+-ge[ \t]+"${THEN}")[ \t]+\]$`,
);

/** A loop's body: one plain sleep, its number in the first group. */
const LOOP_SLEEP = /^do[ \t]+sleep[ \t]+(\d+(?:\.\d+)?)[smhd]?$/;

/**
 * The least a loop sleeps each time round: one that slept nothing
 * would turn a core for as long as its time is to come, under a job
 * that says it only waits.
 */
const LOOP_LEAST_SECONDS = 1;

/**
 * A step that runs a program by its whole path, with one plain word
 * for the work it waits on and at most a limit in whole seconds, of
 * no more digits than a number is still written out in full by.
 */
const PROGRAM =
	/^bash[ \t]+(\/[\w./-]+)[ \t]+([a-z0-9][a-z0-9-]*)(?:[ \t]+(\d{1,9}))?$/;

/** A clock time with no date where `date` reads one, cut in three. */
const UNDATED =
	/(\$\(date[ \t]+-u[ \t]+-d[ \t]+['"])(\d\d?:\d\d(?::\d\d)?Z?['"][ \t]+\+%s\))/g;

/**
 * `command` with each clock time that names no date given the date,
 * in UTC, of the day `startedMs` fell on: the day `date` read it on
 * first, whichever day it is run again on.
 */
function dated(command: string, startedMs: number): string {
	const day = new Date(startedMs).toISOString().slice(0, "2026-12-16".length);
	return command.replace(UNDATED, `$1${day} $2`);
}

/** No program: what is named where a caller names none. */
const NO_PROGRAM: ProgramText = () => undefined;

/** `text` as one word of a command, whatever it holds. */
function quoted(text: string): string {
	return `'${text.replaceAll("'", String.raw`'\''`)}'`;
}

/**
 * A loop's test until a clock time, said as the one while now is
 * before it. The two end alike wherever `date` reads the time; where
 * it can't (`-d` is GNU's), `until` would go round for good on a test
 * that only fails, and `while` ends at once.
 */
function whileBefore(test: string): string {
	return test.startsWith("until")
		? test.replace("until", "while").replace("-ge", "-lt")
		: test;
}

/** What a value works out to: a clock time, now, or one less the other. */
type Worth = "then" | "now" | "left";

/** A step of a command, and where it lies in it. */
export interface Step {
	readonly text: string;
	readonly start: number;
	readonly end: number;
}

/**
 * The steps of `command`, cut at `;`, `&&` and a new line outside
 * quotes; nothing where it can't be read step by step. Quotes pair as
 * bash pairs them only while no backslash, comment or here-document
 * is about and no substitution is left open inside a quoted word,
 * where bash would begin quoting afresh, so each of those is refused.
 * A substitution left open at a step's end spans a cut, and is too.
 */
export function stepsOf(command: string): Step[] | undefined {
	if (/[^\x20-\x7e\t\n]|[\\`#<]/.test(command)) return undefined;
	const steps: Step[] = [];
	let start = 0;
	let open = 0;
	let at = 0;
	const cut = (end: number, next: number): boolean => {
		if (open !== 0) return false;
		const text = command.slice(start, end);
		const lead = text.length - text.trimStart().length;
		if (text.trim() !== "") {
			steps.push({
				text: text.trim(),
				start: start + lead,
				end: start + lead + text.trim().length,
			});
		}
		start = next;
		return true;
	};
	while (at < command.length) {
		const char = command[at];
		if (char === '"' || char === "'") {
			const close = command.indexOf(char, at + 1);
			if (close < 0) return undefined;
			const quoted = command.slice(at + 1, close);
			if (char === '"' && !balanced(quoted)) return undefined;
			at = close + 1;
		} else if (char === ";" || char === "\n") {
			if (!cut(at, at + 1)) return undefined;
			at += 1;
		} else if (char === "&" && command[at + 1] === "&") {
			if (!cut(at, at + 2)) return undefined;
			at += 2;
		} else {
			if (char === "(") open += 1;
			if (char === ")") open -= 1;
			if (open < 0) return undefined;
			at += 1;
		}
	}
	return cut(command.length, command.length) ? steps : undefined;
}

/** Whether every bracket `text` opens is closed in it, and none before. */
function balanced(text: string): boolean {
	let open = 0;
	for (const char of text) {
		if (char === "(") open += 1;
		if (char === ")") open -= 1;
		if (open < 0) return false;
	}
	return open === 0;
}

/**
 * What `arithmetic` works out to, by the names `named` so far: a
 * clock time, now, or the first less the second, and nothing for any
 * other sum or a name this command never gave a value.
 */
function worthOf(
	arithmetic: string,
	named: ReadonlyMap<string, Worth>,
): Worth | undefined {
	// Brackets pair as a sum's do: unpaired, bash reads no sum there.
	if (!balanced(arithmetic)) return undefined;
	const words: string[] = [];
	WORD.lastIndex = 0;
	while (WORD.lastIndex < arithmetic.length) {
		const word = WORD.exec(arithmetic);
		if (!word) return undefined;
		const [, then, now, name, minus] = word;
		if (then !== undefined) words.push("then");
		else if (now !== undefined) words.push("now");
		else if (minus !== undefined) words.push("-");
		else if (name !== undefined) {
			const worth = named.get(name);
			if (worth === undefined) return undefined;
			words.push(...(worth === "left" ? ["then", "-", "now"] : [worth]));
		}
	}
	const said = words.join(" ");
	if (said === "then - now") return "left";
	return said === "then" || said === "now" ? said : undefined;
}

/** What a step gives its name, or nothing where it is no such step. */
function givenBy(
	value: string,
	named: ReadonlyMap<string, Worth>,
): Worth | undefined {
	const inner = ARITHMETIC.exec(value)?.[1];
	if (inner !== undefined) return worthOf(inner, named);
	// Outside arithmetic a value is one substitution, never a sum.
	const reading = READING.exec(value);
	if (!reading) return undefined;
	return reading[1] === undefined ? "now" : "then";
}

/** A timed wait: how its command is said again once some of it is spent. */
interface TimedWait {
	readonly again: (spentMs: number) => string;
}

/**
 * How a sleep of `operand` is run again, by the names `named` so far:
 * a plain number with what is left of it, a clock time less now as it
 * stands, never below nothing, since the time may pass on the way.
 */
function sleepAgain(
	operand: string,
	named: ReadonlyMap<string, Worth>,
): ((spentMs: number) => string) | undefined {
	if (PLAIN.test(operand)) {
		return (spentMs) => timerWithLeft(`sleep ${operand}`, spentMs) ?? "sleep 0";
	}
	const bare = operand.replace(/^"(.*)"$/s, "$1");
	const inner =
		ARITHMETIC.exec(bare)?.[1] ?? new RegExp(`^\\$(${NAME})$`).exec(bare)?.[1];
	if (inner === undefined || worthOf(inner, named) !== "left") return undefined;
	const left = `(${inner.trim()})`;
	return () => `sleep $(( ${left} > 0 ? ${left} : 0 ))`;
}

/**
 * `command` read as a timed wait that is no plain timer, or nothing:
 * steps that say, steps that name a time, and one wait among them.
 * `program` says the text of a program that only waits on this
 * machine, asked only where a step runs one.
 */
function shaped(command: string, program: ProgramText): TimedWait | undefined {
	const steps = stepsOf(command);
	if (steps === undefined) return undefined;
	const named = new Map<string, Worth>();
	const says: string[] = [];
	let wait: TimedWait | undefined;
	for (let at = 0; at < steps.length; at += 1) {
		const step = steps[at];
		if (step === undefined) return undefined;
		const names = NAMES.exec(step.text);
		const sleeps = SLEEPS.exec(step.text);
		const looped = steps[at + 2];
		if (names?.[1] !== undefined && names[2] !== undefined) {
			const worth = givenBy(names[2], named);
			if (worth === undefined || named.has(names[1])) return undefined;
			named.set(names[1], worth);
		} else if (sleeps?.[1] !== undefined) {
			const again = sleepAgain(sleeps[1], named);
			if (again === undefined || wait !== undefined) return undefined;
			wait = {
				again: (spentMs) =>
					command.slice(0, step.start) +
					again(spentMs) +
					command.slice(step.end),
			};
		} else if (
			UNTIL_THEN.test(step.text) &&
			Number(LOOP_SLEEP.exec(steps[at + 1]?.text ?? "")?.[1]) >=
				LOOP_LEAST_SECONDS &&
			looped?.text === "done"
		) {
			if (wait !== undefined) return undefined;
			// It reads the clock each time round, so it is run again from
			// its first words, its test said as the one that ends where
			// the clock can't be read.
			wait = {
				again: () =>
					command.slice(0, step.start) +
					whileBefore(step.text) +
					command.slice(step.end),
			};
			at += 2;
		} else if (PROGRAM.test(step.text)) {
			// A second wait where its program is named, and words no timer
			// says where it isn't: none either way, and nothing is read.
			if (wait !== undefined) return undefined;
			const ran = programRun(step, command, program);
			if (ran === undefined) says.push(step.text);
			else wait = ran;
		} else {
			says.push(step.text);
		}
	}
	if (wait === undefined) return undefined;
	// What it says is judged as a timer's words are, all of it at once.
	if (says.length > 0 && timerOf(`sleep 0; ${says.join("; ")}`) === undefined) {
		return undefined;
	}
	return wait;
}

/**
 * `step` of `command` read as a run of a program that only waits
 * here, by `program`, or nothing where it runs none: how it is said
 * again once some of its limit is spent.
 */
function programRun(
	step: Step,
	command: string,
	program: ProgramText,
): TimedWait | undefined {
	const [, path, work, limit] = PROGRAM.exec(step.text) ?? [];
	if (path === undefined || work === undefined) return undefined;
	const text = program(path);
	if (text === undefined) return undefined;
	return {
		again: (spentMs) => {
			// One given no limit keeps the program's own, counted anew. One
			// given a limit is never said more than it was, and never
			// nothing where it was something: a program may read no
			// seconds as no limit at all.
			const left =
				limit === undefined
					? ""
					: ` ${Math.min(
							Number(limit),
							Math.max(1, Math.ceil(Number(limit) - spentMs / MS_PER_SECOND)),
						)}`;
			return `${command.slice(0, step.start)}bash -c ${quoted(text)} ${path} ${work}${left}${command.slice(step.end)}`;
		},
	};
}

/**
 * Whether `command` is a wait whose whole meaning is a time, or one
 * on a program `program` says only waits here.
 */
export function isTimedWait(
	command: string,
	program: ProgramText = NO_PROGRAM,
): boolean {
	return (
		timerOf(command) !== undefined || shaped(command, program) !== undefined
	);
}

/**
 * The path of the program `command` waits on, were its machine to
 * name it: the command is a wait in every other word. Nothing where
 * it runs no program, or is no wait whatever its machine names.
 */
export function waitProgramOf(command: string): string | undefined {
	let asked: string | undefined;
	const wait = shaped(command, (path) => {
		asked = path;
		return "";
	});
	return wait === undefined ? undefined : asked;
}

/**
 * `command` as any machine runs it again at `now` once `spentMs` of
 * it is spent, ending when it first would have; nothing when
 * `command` is no timed wait. What is spent is never less than
 * nothing, so no record of a start still to come lengthens a wait.
 */
export function timedWaitAgain(
	command: string,
	spentMs: number,
	program: ProgramText = NO_PROGRAM,
	now: number = Date.now(),
): string | undefined {
	const timer = timerWithLeft(command, spentMs);
	if (timer !== undefined) return timer;
	const spent = Number.isFinite(spentMs) ? Math.max(0, spentMs) : 0;
	// A start before the clock's own is no day at all: held to its first.
	// Dated before it is said again, so a program's text, which stands in
	// what is said again, is never among what is given a date.
	const began = dated(command, Math.max(0, now - spent));
	return shaped(began, program)?.again(spent);
}
