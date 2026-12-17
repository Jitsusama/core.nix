/**
 * The to-dos a presence holds: what its session has waiting on the
 * person for its quest, so a launcher on another machine lists them
 * without reading the folder of the machine that keeps them
 * (waiting.ts says what an item is).
 *
 * They are said on every machine alike, the person's own too, and are
 * no want: none rings and none takes a session's place for one. A
 * session says its loaded quest's alone, and one that ended says
 * none: its list would stand as it last was, with nothing to take a
 * settled item out, until one carries its quest on and says them as
 * its own.
 *
 * How an item will be known done, and ready, is said in one word
 * each: `person`, `check`, or `signal:` and a signal's name. A
 * check's command is never said, nor the path of a file it waits
 * on, said as `signal:file`: each is its session's, on its own
 * machine, and a presence is read by every peer and crosses a link
 * whole. `said` numbers the saying, which an answer names, so one
 * about an earlier saying is passed over: it only grows, and is
 * never one an earlier saying of that id had.
 *
 * An item's words are its session's own, so each is held, as it is
 * said and again as it is read, to one line of bounded length with
 * its credentials out of sight, and what names a thing (a quest, an
 * id, a machine, a signal) to itself whole or nothing. What reads
 * them reads a bounded count of bounded strings, and one item for
 * one quest and id.
 *
 * Beside them a presence says which to-dos its session still holds,
 * `toDosHeld`: the key, `<quest>:<id>`, of each of its own, of any
 * quest, that its waiting folder keeps unsettled, and no word of any.
 * None is named of a quest kept home, whose to-dos no presence says.
 * The folder is read as its peer is made, each time it says its
 * to-dos, as it parks and afresh as it ends, and the list is said in
 * every presence, an ended one's too, so a reader that missed a
 * settling learns of it from the session's last word: a key it lacks
 * is settled, and an empty list holds none. It is the whole list or
 * nothing. Missing, the session can't say: it could not read its
 * folder, holds more than `MOST_TO_DOS_HELD`, or runs a harness from
 * before the list was said, and a reader keeps what it knew.
 */

import { isRecord } from "../internal/record.ts";
import { exact, held, worded } from "./presence-looks.ts";
import { isSignal, type WaitingItem } from "./waiting.ts";
import { zonedTimeOf } from "./zoned-time.ts";

/** The most to-dos a presence says: those ready first, where more wait. */
export const MOST_TO_DOS_SAID = 16;

/** How many entries are read for each to-do said, before any is weighed. */
const READ_FOR_EACH_SAID = 4;

/** The most to-dos a presence says its session still holds. */
const MOST_TO_DOS_HELD = 64;

/** The most steps of an item, and the most characters of a name. */
const MOST_STEPS = 8;
const NAME_CHARS = 200;

/** The most characters of why it waits on him. */
const WHY_CHARS = 400;

/** How a file an item waits on is said: its path is its machine's. */
const A_FILE = "signal:file";

/** The most minutes an item says it takes: a week. */
const MOST_MINUTES = 7 * 24 * 60;

/** One to-do as a presence holds it. */
export interface SaidToDo {
	/** The quest it waits for, and its own name within that quest. */
	readonly quest: string;
	readonly id: string;
	/** What he is to do, in a few words, and why it waits on him. */
	readonly title: string;
	readonly why?: string;
	readonly minutes: number;
	/** Whether he can do it now. */
	readonly ready: boolean;
	/** When he can do it, in his words. */
	readonly when?: string;
	/** The time it is for, and the time it must be done by. */
	readonly at?: string;
	readonly deadline?: string;
	/** The machine it is done at, by name. */
	readonly machine?: string;
	readonly steps?: readonly string[];
	readonly raisedAt?: string;
	/** Which saying of it this is: 0 from before sayings were numbered. */
	readonly said: number;
	/** How it will be known done: `person`, `check`, `signal:NAME`. */
	readonly done: string;
	/** How it will be known ready, in the same words, while it isn't. */
	readonly readyBy?: string;
}

/**
 * One word of how an item will be known, held to those a reader
 * knows, or nothing: a signal is one an item may wait on, said whole,
 * but a file, which is said as that and never with its path.
 */
function known(word: unknown): string | undefined {
	if (word === "person" || word === "check" || word === A_FILE) return word;
	const said = exact(word, NAME_CHARS);
	const signal = said.startsWith("signal:") ? said.slice(7) : "";
	return isSignal(signal) && !signal.startsWith("file:") ? said : undefined;
}

/** How an item's file says it will be known, in one word. */
function knownBy(knowing: unknown): string | undefined {
	if (!isRecord(knowing)) return undefined;
	if (knowing.by === "person") return "person";
	if (typeof knowing.check === "string") return "check";
	if (typeof knowing.signal !== "string") return undefined;
	return isSignal(knowing.signal) && knowing.signal.startsWith("file:")
		? A_FILE
		: known(`signal:${knowing.signal}`);
}

/**
 * A time its session's machine reads, as two machines place it alike:
 * mesh_wait keeps one that names no zone, which is this machine's.
 */
function placed(value: unknown): unknown {
	const at = typeof value === "string" ? Date.parse(value) : Number.NaN;
	return Number.isNaN(at) ? value : new Date(at).toISOString();
}

/** `name: time` where `value` is a time two machines place alike. */
function timed<Name extends string>(
	name: Name,
	value: unknown,
): Partial<Record<Name, string>> {
	const time = zonedTimeOf(value);
	return time === undefined ? {} : ({ [name]: time } as Record<Name, string>);
}

/** A whole count from nothing up to `most`, or nothing counted. */
function counted(value: unknown, most: number): number {
	return typeof value === "number" &&
		Number.isInteger(value) &&
		value >= 0 &&
		value <= most
		? value
		: 0;
}

/** The steps an item says, each on one line, where it says any. */
function stepsOf(value: unknown): { steps?: string[] } {
	if (!Array.isArray(value)) return {};
	const steps = value
		.slice(0, MOST_STEPS)
		.map((step) => held(step, NAME_CHARS))
		.filter((step) => step !== "");
	return steps.length > 0 ? { steps } : {};
}

/**
 * One to-do held to its shape, or nothing where it names no quest, id
 * or title, or says how it will be known in no word a reader knows.
 */
function saidToDo(one: {
	readonly [field: string]: unknown;
}): SaidToDo | undefined {
	const quest = exact(one.quest, NAME_CHARS);
	const id = exact(one.id, NAME_CHARS);
	const title = held(one.title, NAME_CHARS);
	const done = known(one.done);
	if (quest === "" || id === "" || title === "" || done === undefined) {
		return undefined;
	}
	const readyBy = known(one.readyBy);
	if (one.readyBy !== undefined && readyBy === undefined) return undefined;
	const machine = exact(one.machine, NAME_CHARS);
	return {
		quest,
		id,
		title,
		...worded("why", one.why, WHY_CHARS),
		minutes: counted(one.minutes, MOST_MINUTES),
		ready: one.ready === true,
		...worded("when", one.when, NAME_CHARS),
		...timed("at", one.at),
		...timed("deadline", one.deadline),
		...(machine === "" ? {} : { machine }),
		...stepsOf(one.steps),
		...timed("raisedAt", one.raisedAt),
		said: counted(one.said, Number.MAX_SAFE_INTEGER),
		done,
		...(readyBy === undefined ? {} : { readyBy }),
	};
}

/**
 * The first `most` of `toDos`, those ready before the rest and
 * otherwise as they came, one for each quest and id: the first that
 * says it.
 */
function inOrder(toDos: readonly SaidToDo[], most: number): SaidToDo[] {
	const keys = new Set<string>();
	const first = toDos.filter((one) => {
		const key = `${one.quest}:${one.id}`;
		if (keys.has(key)) return false;
		keys.add(key);
		return true;
	});
	return [...first]
		.sort((one, other) => Number(other.ready) - Number(one.ready))
		.slice(0, most);
}

/**
 * The to-dos a presence says for `items`, a session's own as its
 * quest's file keeps them. A file is whatever was written to it, so
 * an item out of shape is left out rather than failing the rest. A
 * carry, which names every one its session owns, gives its own
 * `most`.
 */
export function toDosToSay(
	items: readonly WaitingItem[],
	most = MOST_TO_DOS_SAID,
): SaidToDo[] {
	const said = items.flatMap((item) => {
		if (!isRecord(item)) return [];
		const one = saidToDo({
			...item,
			minutes: Math.min(Number(item.minutes) || 0, MOST_MINUTES),
			at: placed(item.at),
			deadline: placed(item.deadline),
			machine: isRecord(item.where) ? item.where.machine : undefined,
			done: knownBy(item.doneWhen),
			// One that says how in no word a reader knows is left out whole.
			readyBy:
				item.ready === true || item.readyWhen === undefined
					? undefined
					: (knownBy(item.readyWhen) ?? null),
		});
		return one === undefined ? [] : [one];
	});
	return inOrder(said, most);
}

/**
 * Those of `toDos` a presence says now: the ones of the `quest` its
 * session has loaded, and none where it says none at all, as one that
 * ended or whose quest is kept home does. A quest it put down or left
 * is not its to say, whatever it last read of that quest's file.
 */
export function toDosNow(
	toDos: readonly SaidToDo[],
	quest: string | undefined,
	none: boolean,
): readonly SaidToDo[] {
	return none ? [] : toDos.filter((one) => one.quest === quest);
}

/** The most characters of a held to-do's key: a quest, a colon, an id. */
const KEY_CHARS = NAME_CHARS * 2 + 1;

/**
 * The keys of the to-dos `session` still holds among `items`, every
 * item its waiting folder keeps: one for each of its own, of any
 * quest, or nothing where it can't say, the folder unread or more
 * held than a presence says. One naming no quest or id, or of a quest
 * `keptHome` says keeps its words home, has no key: no presence said
 * it as a to-do either. They are said in one order, so a folder read
 * again unchanged says the same.
 */
export function toDosHeldBy(
	items: readonly WaitingItem[] | undefined,
	session: string,
	keptHome: (quest: string) => boolean,
): readonly string[] | undefined {
	if (items === undefined) return undefined;
	const keys = new Set<string>();
	const home = new Map<string, boolean>();
	const isHome = (quest: string) => {
		const known = home.get(quest) ?? keptHome(quest);
		home.set(quest, known);
		return known;
	};
	for (const item of items) {
		if (!isRecord(item.owner) || item.owner.session !== session) continue;
		const quest = exact(item.quest, NAME_CHARS);
		const id = exact(item.id, NAME_CHARS);
		if (quest !== "" && id !== "" && !isHome(quest)) {
			keys.add(`${quest}:${id}`);
		}
	}
	return keys.size > MOST_TO_DOS_HELD ? undefined : [...keys].sort();
}

/**
 * The to-dos a presence read from disk says its session still holds:
 * the list whole or nothing, since a key dropped from it would read
 * as a to-do settled. Nothing where it lists more than a presence
 * says, or holds a key that is not one as it would be said.
 */
export function toDosHeldSaid(value: unknown): {
	toDosHeld?: readonly string[];
} {
	if (!Array.isArray(value) || value.length > MOST_TO_DOS_HELD) return {};
	const whole = value.every(
		(key) => key !== "" && exact(key, KEY_CHARS) === key && key.includes(":"),
	);
	return whole ? { toDosHeld: [...new Set<string>(value)] } : {};
}

/**
 * The to-dos a presence read from disk says, each held to its shape:
 * of four entries for each it may say, so a presence that lists
 * more costs its reader no more. A done file is read to its carry's
 * own `most`.
 */
export function toDosSaid(
	value: unknown,
	most = MOST_TO_DOS_SAID,
): { toDos?: readonly SaidToDo[] } {
	if (!Array.isArray(value)) return {};
	const read = value.slice(0, most * READ_FOR_EACH_SAID);
	const said = read.filter(isRecord).flatMap((one) => {
		const toDo = saidToDo(one);
		return toDo === undefined ? [] : [toDo];
	});
	return said.length > 0 ? { toDos: inOrder(said, most) } : {};
}
