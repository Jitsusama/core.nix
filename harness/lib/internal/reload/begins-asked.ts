/**
 * A room's launcher's own question, put by a seat before it quits for
 * a start made again: where does the session of this id begin?
 *
 * The launcher asks `pi-carry begins` by name, and on a room that name
 * is the room's own harness, which need not be the one this seat runs:
 * a seat follows the harness its node lays, and quits for one exactly
 * when the two differ. A seat that read its own code's answer would
 * quit for a start whose launcher is answered by an older program
 * that knows no `begins`, and nothing would come back. So it asks the
 * program the launcher will ask, by the same name, and takes an answer
 * by a rule no looser than a launcher's: it ended well and printed one
 * line that is a whole path.
 *
 * The program is a node of its own. One that answers this ask by its
 * small hand (lib/internal/carry/begins-hand.ts) takes under a tenth
 * of a second, and an older one, which a room may still name, about a
 * second. A seat that looks on a clock, or is about to quit, waits for it. A pi
 * naming its record as it starts must not: on 18 December a session a
 * carry had just landed held its start 990 to 1,090 ms on this one
 * question, a quarter of what it took to answer at all. So that asker
 * judges through {@link judgedAskingOff}, which runs the program off
 * the thread and judges again once it answered.
 */

import { execFile, spawnSync } from "node:child_process";

/** The program a room's launcher asks, as its PATH names it. */
const PROGRAM = "pi-carry";

/** How long the program gets to answer before no answer is taken. */
const ANSWERS_WITHIN_MS = 10_000;

/** One line that is a whole path, and nothing more. */
const ONE_FOLDER = /^(\/[^\n]*)\n$/;

/** How a program ended, and what it printed. */
export interface Ran {
	readonly status: number | null;
	readonly stdout: string;
	/** What it said aside, where the runner kept it. */
	readonly stderr?: string;
	/** Why it never ran to its end, as `ENOENT` or `ETIMEDOUT`. */
	readonly failed?: string;
}

/** Runs a program by name with its words, waiting for its end. */
export type Runs = (program: string, words: readonly string[]) => Ran;

/** As this process would: by its own PATH, in its own environment. */
export const byName: Runs = (program, words) => {
	const ran = spawnSync(program, [...words], {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "pipe"],
		timeout: ANSWERS_WITHIN_MS,
	});
	const code = (ran.error as NodeJS.ErrnoException | undefined)?.code;
	return {
		status: ran.status,
		stdout: ran.stdout ?? "",
		stderr: ran.stderr ?? "",
		...(ran.error === undefined ? {} : { failed: code ?? "no code" }),
	};
};

/**
 * How long a program that ended by itself is given for what it printed
 * to close, once its time is up: a turn of the loop where nothing else
 * holds it open, and no longer where something it started does.
 */
const CLOSES_WITHIN_MS = 500;

/** {@link Runs}, with nothing waiting on the program meanwhile. */
type RunsOff = (program: string, words: readonly string[]) => Promise<Ran>;

/** How a program {@link execFile} ran ended, read as {@link byName} reads one. */
function ended(
	error: (Error & { code?: unknown }) | null,
): Pick<Ran, "status" | "failed"> {
	if (error === null) return { status: 0 };
	if (typeof error.code === "number") return { status: error.code };
	// It never ran to an end of its own: it never started, was stopped by
	// a signal, or printed more than is kept.
	const failed = typeof error.code === "string" ? error.code : "no code";
	return { status: null, failed };
}

/**
 * As {@link byName} runs one, by the same path and within the same
 * time, `withinMs`, which is counted here rather than left to the
 * program's end: one still running at that time is killed and no
 * answer is taken, whether or not it has died. So a program that
 * heeds no signal holds its asker no longer than one that ends.
 *
 * A thread held past that time finds the timer due though the program
 * ended within it, and node reads a program's end only after its
 * timers. So the end is looked for one turn on, and one that has ended
 * is given {@link CLOSES_WITHIN_MS} more for what it printed to close,
 * which is when its answer is whole; past that it is given up as one
 * still running is, since another it started still holds what it
 * printed to.
 */
export const byNameOff = (
	program: string,
	words: readonly string[],
	withinMs: number = ANSWERS_WITHIN_MS,
): Promise<Ran> =>
	new Promise((resolve) => {
		let answered = false;
		const giveUp = (): void => {
			child.kill("SIGKILL");
			child.stdout?.destroy();
			child.stderr?.destroy();
			resolve({ status: null, stdout: "", failed: "ETIMEDOUT" });
		};
		const child = execFile(
			program,
			[...words],
			{ encoding: "utf8" },
			(error, stdout, stderr) => {
				answered = true;
				clearTimeout(stops);
				resolve({ ...ended(error), stdout, stderr });
			},
		);
		let stops = setTimeout(() => {
			setImmediate(() => {
				// Its answer came between the time and this look: nothing is left
				// to wait on, so no clock is set that nothing would clear.
				if (answered) return;
				if (child.exitCode === null) giveUp();
				else stops = setTimeout(giveUp, CLOSES_WITHIN_MS);
			});
		}, withinMs);
		// It is asked with nothing to read, as byName asks it.
		child.stdin?.end();
	});

/** What a launcher would take of how the program ended and what it printed. */
function folderSaid(ran: Ran): string | undefined {
	return ran.status === 0 ? ONE_FOLDER.exec(ran.stdout)?.[1] : undefined;
}

/**
 * The folder the launcher's program says a start made again begins
 * `session` in, or nothing where it names none a launcher would take:
 * no such program, one that knows no such question, one that ran out
 * of time, or any answer but one whole path on one line.
 */
export function askBegins(
	session: string,
	runs: Runs = byName,
): string | undefined {
	let ran: Ran;
	try {
		ran = runs(PROGRAM, ["begins", "--session", session]);
	} catch {
		// It couldn't be run at all: no answer.
		return undefined;
	}
	return folderSaid(ran);
}

/**
 * {@link askBegins}, with the program run off the thread: the same
 * question by the same name, answered by the same rule, and nothing
 * here waits while it runs.
 */
export async function askBeginsOff(
	session: string,
	runs: RunsOff = byNameOff,
): Promise<string | undefined> {
	try {
		return folderSaid(await runs(PROGRAM, ["begins", "--session", session]));
	} catch {
		// It couldn't be run at all: no answer.
		return undefined;
	}
}

/**
 * What `judges` says, with each question it puts to the launcher's
 * program run off the thread.
 *
 * A judgement is written to ask as it reads, and most never ask: only
 * a record a carry brought puts the question. So it is made once with
 * an asker that answers nothing and notes who was asked. One that
 * asked nobody is the answer, and no program was started. Otherwise
 * each session it named is asked through `off`, and it is made again
 * on those answers, as true as the moment they were given. A session
 * only the second judgement names is asked through `onThread`, as it
 * would have been.
 */
export async function judgedAskingOff<T>(
	judges: (asks: (session: string) => string | undefined) => T,
	off: (session: string) => Promise<string | undefined> = askBeginsOff,
	onThread: (session: string) => string | undefined = askBegins,
): Promise<T> {
	const named = new Set<string>();
	const unasked = judges((session) => {
		named.add(session);
		return undefined;
	});
	if (named.size === 0) return unasked;
	const answered = new Map<string, string | undefined>();
	for (const session of named) answered.set(session, await off(session));
	return judges((session) =>
		answered.has(session) ? answered.get(session) : onThread(session),
	);
}

/**
 * `asks`, asked again only once `forMs` have passed since its last
 * answer for the same session: a seat looks on a clock, and each ask
 * starts a program.
 */
export function askedWithin(
	asks: (session: string) => string | undefined,
	forMs: number,
	now: () => number = Date.now,
): (session: string) => string | undefined {
	let last:
		| { session: string; at: number; answer: string | undefined }
		| undefined;
	return (session) => {
		if (
			last === undefined ||
			last.session !== session ||
			now() - last.at >= forMs
		) {
			last = { session, at: now(), answer: asks(session) };
		}
		return last.answer;
	};
}
