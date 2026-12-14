/**
 * The person's word that they are back, said by a press at the desk
 * rather than in a session.
 *
 * The machine's mark turns to `here` only on their own word: by the
 * away tool in a session, or by a sitting of lines typed at the desk.
 * Someone who comes back and works outside pi says neither, so the
 * mark went on saying they had left, and everything that follows it
 * went on holding what was theirs to see: a knock for them is kept
 * back for as long as the mark says they left, though they sit at the
 * keys. Keys alone end no absence, since away is what they said and
 * not what a machine reads of them, so the desk's shell shows that
 * the mark says away and since when, and a press on that line is
 * their word. This is what the press runs.
 *
 * It writes the machine's word as a session does, so every session on
 * the machine hears it and the mark beside it is dated by the press.
 * When the mark was set is the mark's own time, which the word keeps
 * too, as the start of its absence. A cloud machine keeps no mark of
 * its own and follows the person's machine, so there it is refused,
 * with a status of its own for a shell to never offer the press on.
 *
 * A press is pressed on a line that shows one leave, and can reach
 * this door after the person came back and left again. So the shell
 * may say which leave its line showed, by the mark's time as it read
 * it, and a press shown an older leave than the one that stands ends
 * nothing.
 */

import { existsSync, readFileSync, statSync } from "node:fs";
import { type Desk, deskFor } from "./evidence.ts";
import {
	hereMarkPath,
	machineAwayPath,
	markAsWordStands,
	publishMachineWord,
	readMachineWord,
} from "./machine.ts";
import { onRoom } from "./room.ts";

/**
 * What a run exits with, for whatever ran it to act on without
 * reading its line: the mark reads here; it doesn't, and the line
 * says why; the asking was wrong; this machine keeps no mark, so a
 * press is never to be offered on it; a leave newer than the one the
 * press was shown stands; or nobody is at the keys by the desktop's
 * mark. A key ends that last only where the mark's keeper runs, and a
 * mark its keeper left behind says the same, so a shell asks again at
 * the person's next press and never by itself.
 *
 * Node ends 1 on a throw, on a file it can't parse and on one it
 * can't find, and keeps 1 to 13 for endings of its own, so a press
 * that marked nothing ends above them: whatever ran it tells the
 * door's word from a crash by the status. The 2 of a wrong asking
 * stays where a shell's own misuse is, and is told by its line.
 */
export const DESK_STATUS = {
	marked: 0,
	askedWrongly: 2,
	unmarked: 20,
	noMarkHere: 21,
	newerLeave: 22,
	nobodyAtTheKeys: 23,
} as const;

/** What `--help` says. */
export const DESK_WORD_HELP = [
	"pi-here back [--marked MILLISECONDS]",
	"",
	"Says the person is back at this machine, as their own word: the",
	"machine's mark turns to here, and every session on the machine ends",
	"its absence. For the desk's shell to run at a press on the line",
	"that says the mark is away; a session says the same with its away",
	"tool.",
	"",
	"A press comes from the desk: where the desktop's own mark says",
	"nobody is at the keys, nothing is marked.",
	"",
	"--marked says which leave the pressed line showed, as the mark's",
	"own time, a whole count of milliseconds since 1970 (thirteen digits",
	"or more): where the mark that stands is dated a second or more",
	"after it, nothing is marked. Where the mark says no leave and the",
	"word does, when the word was said is weighed in its place.",
	"",
	"One line is said: on stdout what was marked, or on stderr why it",
	`wasn't. It exits ${DESK_STATUS.marked} once the mark reads here, ${DESK_STATUS.unmarked} where it doesn't,`,
	`${DESK_STATUS.askedWrongly} when asked wrongly, and ${DESK_STATUS.noMarkHere} on a cloud machine, which keeps no`,
	"mark of its own: never offer the press there. With --marked it",
	`exits ${DESK_STATUS.newerLeave} where a leave newer than the one the press was shown`,
	`stands. It exits ${DESK_STATUS.nobodyAtTheKeys} where nobody is at the keys by the desktop's`,
	"mark. A key ends that only where the mark's keeper runs, so a shell",
	"asks again at the person's next press, never by itself. Any other",
	"exit is no word of this command's: the run itself failed, the mark",
	"may or may not have turned, and pressing again is safe.",
	"",
].join("\n");

/** What a run was asked: its help, the one act, or why it reads as neither. */
export type DeskAsked =
	| { help: true }
	| { wrong: string }
	| { act: "back"; marked?: number };

/**
 * A whole count of milliseconds no later than a date can hold, and of
 * thirteen digits at least: a count of seconds, ten, would read as a
 * time in 1970 that every leave is newer than.
 */
const WHOLE_COUNT = /^\d{13,15}$/;

/** The most of a word nobody knows that is said back. */
const SAID_BACK_CHARS = 40;

/** What `args` ask of the command. */
export function deskAsked(args: readonly string[]): DeskAsked {
	if (args.includes("--help") || args.includes("-h")) return { help: true };
	const [act, ...after] = args;
	if (act === undefined) {
		return { wrong: "no act was named: run `pi-here back`" };
	}
	if (act !== "back") {
		return {
			wrong: `${JSON.stringify(act.slice(0, SAID_BACK_CHARS))} is no act of this command: run \`pi-here back\``,
		};
	}
	if (after.length === 0) return { act: "back" };
	const [flag, time, ...more] = after;
	if (flag !== "--marked" || more.length > 0) {
		return {
			wrong: "back takes only --marked and a time after it: run `pi-here back`",
		};
	}
	if (time === undefined || !WHOLE_COUNT.test(time)) {
		return {
			wrong:
				"--marked takes a whole count of milliseconds since 1970, thirteen digits or more, so no count of seconds: run `pi-here back` with the time the leave it shows was said at",
		};
	}
	return { act: "back", marked: Number(time) };
}

/** How a press ended: the status its run exits with, and the one line said. */
export interface DeskAnswer {
	readonly status:
		| typeof DESK_STATUS.marked
		| typeof DESK_STATUS.unmarked
		| typeof DESK_STATUS.noMarkHere
		| typeof DESK_STATUS.newerLeave
		| typeof DESK_STATUS.nobodyAtTheKeys;
	readonly line: string;
}

/** What ended the absence, as the word keeps it, before what the desk said. */
const BY_A_PRESS = "said back by a press at the desk's shell";

/** Why a run the desktop's mark doesn't place at the desk marks nothing. */
const NOT_AT_THE_DESK = {
	nobody:
		"the desktop's own mark says nobody has touched this machine's keys in ten minutes",
	untold:
		"this run was told of no login's runtime folder, where the desktop keeps its mark of someone at the keys",
} as const;

/** The most of a time read from the word's file that a line says. */
const TIME_CHARS = 40;

/** A time as the word's file holds it, held to one line of plain letters. */
function plain(time: string): string {
	return time.replace(/[^ -~]/g, "?").slice(0, TIME_CHARS);
}

/** Whether the mark beside `word` reads here. */
function marksHere(word: string): boolean {
	try {
		return readFileSync(hereMarkPath(word), "utf8") === "here";
	} catch {
		// No mark, or one that can't be read, says nothing.
		return false;
	}
}

/**
 * How much later than the time a press was shown the mark must be
 * dated to count as a newer leave: a shell may hold the mark's time
 * cut to the second, and nobody comes back and leaves within one.
 */
const NEWER_BY_MS = 1000;

/**
 * What says the person left `NEWER_BY_MS` or more after `shown`, the
 * time the pressed line showed, and when: the mark beside `word`
 * where it says away, by its own time, and otherwise the word that
 * `stands` where that says a leave, by when it was said, since a
 * mark's write can fail and an older harness writes the word alone.
 * Nothing where neither says a leave that much newer.
 */
function newerLeave(
	word: string,
	stands: ReturnType<typeof readMachineWord>,
	shown: number,
): string | undefined {
	const after = (dated: number): string | undefined =>
		dated - shown >= NEWER_BY_MS ? new Date(dated).toISOString() : undefined;
	try {
		const path = hereMarkPath(word);
		if (readFileSync(path, "utf8") === "away") {
			const dated = after(statSync(path).mtimeMs);
			return dated === undefined
				? undefined
				: `the mark at ${path} says away and is dated ${dated}`;
		}
	} catch {
		// No mark to weigh: the word is, where it says a leave.
	}
	if (stands?.away === undefined) return undefined;
	const said = after(Date.parse(stands.at));
	return said === undefined
		? undefined
		: `the word at ${word} says away and was said at ${said}`;
}

/**
 * Say the person is back, as pressed at the desk at `now`. A word that
 * already says here is left as it is, so its time stays the moment
 * they came back, and the mark is put right beside it where it
 * disagrees.
 *
 * A press comes from the desk, so a run the desktop's own mark places
 * nowhere near the keys marks nothing: every other way back asks a
 * sign of the person, and without one any command or job run as them
 * would end the whole machine's absence, which once happened twice in
 * a night. A machine that keeps no such mark is taken at its word,
 * and the word's trace says which it was and what ran the press.
 *
 * `marked` is the mark's time as the pressed line showed it. Where
 * the mark that stands is dated after it, the press is for a leave
 * that is over and marks nothing. The mark's time is weighed and not
 * the word's start of absence, which a leaving session may say began
 * long before it published; where no mark says a leave, when the
 * word was said is weighed, and with neither the press is weighed as
 * one shown no leave, since nothing can be called newer.
 */
export function saidBackAtTheDesk({
	now = new Date(),
	word = machineAwayPath(),
	room = onRoom(),
	desk = deskFor(now),
	marked,
}: {
	now?: Date;
	word?: string;
	room?: boolean;
	/** What the desktop's own mark says of someone at the keys. */
	desk?: Desk;
	/** When the leave the press was shown was said, in milliseconds. */
	marked?: number;
} = {}): DeskAnswer {
	if (room) {
		return {
			status: DESK_STATUS.noMarkHere,
			line: "this is a cloud machine, which keeps no mark of its own and follows the one at the machine the person sits at: nothing run here says they are back, so press it there",
		};
	}
	if (desk === "nobody" || desk === "untold") {
		return {
			status:
				desk === "nobody" ? DESK_STATUS.nobodyAtTheKeys : DESK_STATUS.unmarked,
			line: `nothing was marked: ${NOT_AT_THE_DESK[desk]}, and only a press from the desk says they are back. A line typed in a session on this machine, then its away tool, says it too`,
		};
	}
	const stood = existsSync(word);
	const stands = readMachineWord(word);
	if (stands !== undefined && stands.away === undefined) {
		markAsWordStands(word);
		const since = plain(stands.at);
		return marksHere(word)
			? {
					status: DESK_STATUS.marked,
					line: `the mark already says here, since ${since}`,
				}
			: {
					status: DESK_STATUS.unmarked,
					line: `the word at ${word} says here since ${since}, but the mark beside it couldn't be made to say so: what follows the mark still holds what is theirs until that file can be written`,
				};
	}
	const left = stands?.away?.since;
	const newer =
		marked === undefined ? undefined : newerLeave(word, stands, marked);
	if (newer !== undefined && marked !== undefined) {
		return {
			status: DESK_STATUS.newerLeave,
			line: `nothing was marked: ${newer}, after ${new Date(marked).toISOString()}, the time of the leave this press was shown, so that one stands: the press on a line that shows it says they are back`,
		};
	}
	const by = `${BY_A_PRESS}, run by process ${process.ppid}, ${desk === "unmarked" ? "on a machine that keeps no desk mark" : "the desk's mark fresh"}`;
	if (!publishMachineWord(undefined, now, word, by)) {
		return {
			status: DESK_STATUS.unmarked,
			line: `the word at ${word} couldn't be written, so nothing is marked and no session heard: see whether this login may write its folder, which a fenced command never may`,
		};
	}
	const at = now.toISOString();
	if (!marksHere(word)) {
		return {
			status: DESK_STATUS.unmarked,
			line: `the word was written at ${at}, so every session on this machine is back, but the mark at ${hereMarkPath(word)} doesn't say here: a session's start puts it right, and until then what follows the mark still holds what is theirs`,
		};
	}
	if (left !== undefined) {
		return {
			status: DESK_STATUS.marked,
			line: `marked here at ${at}: the absence said at ${plain(left)} is over for every session on this machine`,
		};
	}
	return {
		status: DESK_STATUS.marked,
		line: `marked here at ${at}, for every session on this machine; ${stood ? `the word that stood at ${word} couldn't be read and is written anew` : `no word stood at ${word} before`}`,
	};
}
