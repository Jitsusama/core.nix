/**
 * What one pass of the machine's sweep does with the folders no
 * record speaks for (`lane-unrecorded.ts` has the rule for one
 * folder): which it reads, which it only says, which it sets aside,
 * and what it keeps of each beside its list for the pass after.
 *
 * The first pass that finds a folder would be set aside only says
 * so, in a line of its own with its path, its bytes and why
 * ({@link wouldLines}), and keeps that it said so. A pass sets the
 * folder aside only where that saying was on an earlier day (UTC),
 * so the line stands a day's turn in the journal before the folder
 * moves and a machine just started says before it moves, and where
 * every pass since found it so: a pass that keeps the folder, lists
 * it as anything else, lists it not at all or writes no list
 * forgets the saying, and the pass that next finds it due says it
 * anew. So that a pass stopped before its end forgets them too,
 * wherever it is stopped, a pass takes the sayings out of the file
 * before it reads anything else ({@link unrecordedBegun}) and
 * keeps them again at its end, for the folders it still found so.
 * A pass that stands down says the line, sets none aside, and
 * neither makes a saying nor forgets one: at its end it reads the
 * file anew and lays over it only what it read of each folder's
 * writes, so a walk that ran past its time is not made again that
 * day. A pass asked only to list holds no lock, and writes nothing
 * to the file at all: a hand's listing changes nothing a timer's
 * pass decides, one that runs beside it included.
 *
 * A pass sets aside a few at most, counted with the folders it
 * takes, and begins no walk once it has run past the minutes a pass
 * takes in, since it holds the pass's lock through every one.
 *
 * It lies apart from `lanes-pass.ts` since it changes for another
 * reason: what a pass does with a folder nobody's record names,
 * against the order of a pass and what it does with the folders
 * records do name.
 */

import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import {
	dayOf,
	knownRead,
	knownWritten,
	type UnrecordedAsking,
	type UnrecordedKnown,
	unrecordedAside,
	unrecordedRead,
} from "./lane-unrecorded.ts";
import type { LaneRow } from "./lanes-listed.ts";

/** What a pass reads of the machine to set aside a folder no record speaks for. */
export type UnrecordedPassing = UnrecordedAsking & {
	/** The file that keeps what a pass read and said of each, beside the list. */
	readonly knownAt: string;
	/**
	 * Why the node didn't answer this pass, or nothing where it did:
	 * asked where the records name no session to ask it of.
	 */
	readonly nodeAnswers: () => Promise<string | undefined>;
	/**
	 * Set where the pass holds no lock, as one asked only to list:
	 * it reads that file and never writes it, since a pass that
	 * holds the lock may write it meanwhile.
	 */
	readonly unlocked?: true;
};

/** A folder no record speaks for that a pass would set aside, and didn't. */
export interface WouldAside {
	readonly folder: string;
	/** The bytes it holds, left out where they weren't counted, and whether it holds more. */
	readonly bytes?: number;
	readonly more?: boolean;
	/** Why it would be set aside. */
	readonly why: string;
	/** Why this pass didn't. */
	readonly notNow: string;
}

/** What one pass counted of the folders no record speaks for. */
export interface UnrecordedCounted {
	/** Those of the folders not known that no record speaks for. */
	readonly unrecorded: number;
	/** Those set aside whole with a note now, and the bytes they held. */
	readonly unrecordedAsided: number;
	readonly unrecordedAsidedBytes: number;
	/** Those a reading keeps where they stand, and why the first is. */
	readonly unrecordedKept: number;
	readonly firstUnrecordedKept?: string;
	/** Those that would be set aside and weren't this pass: each is said in a line of its own. */
	readonly would: readonly WouldAside[];
	/** Why what this pass read and said of them couldn't be kept. */
	readonly wouldUnkept?: string;
}

/** What one pass did with the folders no record speaks for. */
export interface UnrecordedPassed {
	asided: number;
	asidedBytes: number;
	kept: number;
	firstKept?: string;
	readonly would: WouldAside[];
	/**
	 * What to keep of each beside the list, once the list is written:
	 * for a pass that stood down (`down`), only what it read of the
	 * folders it read, laid over the file as it then stands.
	 */
	readonly known: Map<string, UnrecordedKnown>;
	readonly down: boolean;
	/** Those this pass was the first to say would be set aside. */
	readonly saidNow: Set<string>;
}

/** What the pass that asks hands over of itself. */
export interface UnrecordedPassAt {
	/** The folders something stands in, or nothing where that wasn't read. */
	readonly busy: ReadonlySet<string> | undefined;
	/** Whether the node answered for a session already this pass. */
	readonly nodeAsked: boolean;
	/** When the pass began, and how long from then it begins a walk. */
	readonly began: number;
	readonly withinMs: number;
	/** Why a pass that has set `done` aside begins no other now, or nothing. */
	readonly mayNot: (done: number) => Promise<string | undefined>;
	/** Why the pass's list wasn't written, where it wasn't. */
	readonly unlisted: string | undefined;
	/** What the pass read of the file as it began. */
	readonly begun: UnrecordedBegun | undefined;
}

/** What a pass read of the file as it began, before it took the sayings out. */
export interface UnrecordedBegun {
	readonly before: ReadonlyMap<string, UnrecordedKnown>;
	/** Why this pass sets none aside, where it stands down. */
	readonly down: string | undefined;
}

/** What a pass before read of each folder's writes, with no saying. */
const unsaid = (
	before: ReadonlyMap<string, UnrecordedKnown>,
): Map<string, UnrecordedKnown> =>
	new Map([...before].map(([folder, { said: _, ...read }]) => [folder, read]));

/**
 * Reads the file as a pass begins, before the pass reads anything
 * else of the machine, and takes every saying out of it: they are
 * this pass's to keep again at its end, so one stopped anywhere
 * before it has forgotten them, as a pass that kept the folder
 * would have. A pass that stands down for `down`, and one that
 * holds no lock, leaves the file as it is. Where the sayings
 * couldn't be taken out the pass sets none aside, as one that
 * stands down. A folder this pass put `back` where it stood has
 * no saying: one kept at its name was of whatever lay there while
 * it lay aside. Nothing where the pass is given no such reading.
 */
export function unrecordedBegun(
	un: UnrecordedPassing | undefined,
	down: string | undefined,
	back: readonly string[] = [],
): UnrecordedBegun | undefined {
	if (un === undefined) return undefined;
	const before = knownRead(un.knownAt);
	const said = [...before.values()].some((one) => one.said !== undefined);
	for (const folder of back) {
		const { said: _, ...read } = before.get(folder) ?? {};
		if (before.has(folder)) before.set(folder, read);
	}
	if (down !== undefined || un.unlocked === true || !said) {
		return { before, down };
	}
	return { before, down: knownWritten(un.knownAt, unsaid(before)) };
}

/** What a pass that only says a folder would be set aside says of why it didn't. */
const FIRST_SAID =
	"this pass is the first to find it so and only says it, and a pass on a later day (UTC) sets it aside where every pass until then still reads it so";

const stamp = (ms: number): string => new Date(ms).toISOString();

/** `read`'s answer, a throw read as why it wasn't read. */
async function whole(
	read: () => Promise<string | undefined>,
): Promise<string | undefined> {
	try {
		return await read();
	} catch (error) {
		return oneLine(messageOf(error));
	}
}

/**
 * Reads each folder of `rows` that no record speaks for, says in
 * its row what came of it, and sets aside those a pass on a day
 * before this one said it would: nothing where the pass is given no
 * such reading. Where the node answered for no session this pass it
 * is asked here, and a node that doesn't answer keeps every one of
 * them. Where the pass's list wasn't written no folder is read, and
 * every saying is forgotten.
 *
 * What it answers to keep of each folder holds a saying only for a
 * folder this pass found it would set aside, and none where the
 * pass stands down, which leaves each saying as the file has it.
 */
export async function unrecordedPassed(
	ask: {
		readonly unrecorded?: UnrecordedPassing;
		readonly now?: () => number;
	},
	rows: LaneRow[],
	at: UnrecordedPassAt,
): Promise<UnrecordedPassed | undefined> {
	const un = ask.unrecorded;
	if (un === undefined || at.begun === undefined) return undefined;
	const now = ask.now ?? Date.now;
	const { busy, began } = at;
	const { before, down } = at.begun;
	const done: UnrecordedPassed = {
		asided: 0,
		asidedBytes: 0,
		kept: 0,
		would: [],
		// Where no list was written, what was read of each folder's
		// writes is as true as it was.
		known:
			at.unlisted !== undefined && down === undefined
				? unsaid(before)
				: new Map(),
		down: down !== undefined,
		saidNow: new Set(),
	};
	if (at.unlisted !== undefined) return done;
	const listed = rows.flatMap((row, index) =>
		row.unrecorded === true ? [index] : [],
	);
	if (listed.length === 0) return done;
	const nodeUnread = at.nodeAsked ? undefined : await whole(un.nodeAnswers);
	for (const index of listed) {
		const lane = rows[index];
		if (lane === undefined) continue;
		const was = before.get(lane.folder) ?? {};
		/**
		 * The folder stays for a reading: what a pass read of its writes
		 * is kept, and never that one said it would be set aside, so the
		 * pass that next finds it due says so anew.
		 */
		const keeps = (
			why: string,
			read?: { readonly newest?: number; readonly slow?: true },
		) => {
			rows[index] = { ...lane, came: `kept: ${why}` };
			done.kept += 1;
			done.firstKept ??= why;
			const newest =
				read?.newest === undefined ? was.newest : stamp(read.newest);
			const slow = read?.slow === true ? dayOf(began) : undefined;
			const slowOn = read === undefined ? was.slowOn : slow;
			done.known.set(lane.folder, {
				...(newest === undefined ? {} : { newest }),
				...(slowOn === undefined ? {} : { slowOn }),
			});
		};
		if (nodeUnread !== undefined) {
			keeps(`the node wasn't read this pass (${nodeUnread})`);
			continue;
		}
		if (busy === undefined) {
			keeps("who stands in it wasn't read");
			continue;
		}
		if (busy.has(lane.folder)) {
			keeps("a process, or a session on the mesh, stands in it");
			continue;
		}
		// A walk may take minutes, and the pass holds its lock through
		// every one: past the minutes a pass takes in, it begins no other.
		if (now() - began > at.withinMs) {
			keeps(
				"this pass ran past the minutes it takes in before it read this one, and a pass after this one reads it",
			);
			continue;
		}
		const read = await unrecordedRead(un, lane, was);
		if (!read.due) {
			keeps(read.why, read);
			continue;
		}
		/** It would be set aside and isn't now: said in a line, with when it was first said kept. */
		const would = (notNow: string, said: string | undefined) => {
			done.would.push({
				folder: lane.folder,
				...(lane.bytes === undefined ? {} : { bytes: lane.bytes }),
				...(lane.more === true ? { more: true } : {}),
				why: read.why,
				notNow,
			});
			rows[index] = {
				...lane,
				came: `would be set aside: ${read.why}; ${notNow}`,
			};
			done.known.set(lane.folder, {
				newest: stamp(read.newest),
				...(said === undefined ? {} : { said }),
			});
		};
		if (down !== undefined) {
			would(`this pass sets none aside (${down})`, was.said);
			continue;
		}
		if (was.said === undefined) {
			done.saidNow.add(lane.folder);
			would(FIRST_SAID, stamp(began));
			continue;
		}
		// The line that says it would go stands a day's turn before the
		// folder moves, so whoever reads a machine's journal meets it
		// first, and a machine just started says before it moves.
		if (!(dayOf(was.said) < dayOf(began))) {
			would(
				`a pass first said so on ${was.said}, and a folder is set aside on a later day (UTC) than the one it was first said on`,
				was.said,
			);
			continue;
		}
		const not = await at.mayNot(done.asided);
		if (not !== undefined) {
			would(not, was.said);
			continue;
		}
		const went = await unrecordedAside(un, lane, read).catch(
			(error: unknown) => ({
				kind: "stays" as const,
				why: oneLine(messageOf(error)),
			}),
		);
		if (went.kind === "stays") {
			keeps(went.why, read);
			continue;
		}
		done.asided += 1;
		done.asidedBytes += lane.bytes ?? 0;
		const unput =
			went.unput === undefined
				? ""
				: `; it was to be put back (${went.unput.why}) and couldn't be (${went.unput.since}), so it lies there, each pass tries again, and it never goes while it is to be put back`;
		const unsaid = went.said
			? ""
			: "; no hypha's Journey on this machine says so";
		rows[index] = {
			...lane,
			came: `set aside whole at ${went.at}, its note at ${went.note}: ${went.why}${unput}${unsaid}`,
		};
	}
	return done;
}

/**
 * Keeps beside the list what the pass read and said of each folder,
 * once its list is written or `unwritten` says why it wasn't, and
 * answers what the pass counted of them. That a pass said a folder
 * would be set aside is kept only where the list that says so was
 * written, and a pass that holds no lock keeps nothing.
 */
export function unrecordedCounted(
	rows: readonly LaneRow[],
	passed: UnrecordedPassed | undefined,
	un: Pick<UnrecordedPassing, "knownAt" | "unlocked"> | undefined,
	unwritten: string | undefined,
): UnrecordedCounted {
	let wouldUnkept: string | undefined;
	const nothingRead = passed?.down === true && passed.known.size === 0;
	const knownAt = un?.unlocked === true ? undefined : un?.knownAt;
	if (passed !== undefined && knownAt !== undefined && !nothingRead) {
		if (unwritten !== undefined) {
			for (const folder of passed.saidNow) {
				const { newest } = passed.known.get(folder) ?? {};
				passed.known.set(folder, newest === undefined ? {} : { newest });
			}
		}
		wouldUnkept = knownWritten(
			knownAt,
			passed.down ? laidOver(knownRead(knownAt), passed.known) : passed.known,
		);
	}
	return {
		unrecorded: rows.filter((one) => one.unrecorded === true).length,
		unrecordedAsided: passed?.asided ?? 0,
		unrecordedAsidedBytes: passed?.asidedBytes ?? 0,
		unrecordedKept: passed?.kept ?? 0,
		...(passed?.firstKept === undefined
			? {}
			: { firstUnrecordedKept: passed.firstKept }),
		would: passed?.would ?? [],
		...(wouldUnkept === undefined ? {} : { wouldUnkept }),
	};
}

/**
 * The file as it stands with what a pass that stood down read of
 * each folder's writes laid over it: every saying stays the
 * file's, whatever the pass held of one.
 */
function laidOver(
	file: ReadonlyMap<string, UnrecordedKnown>,
	read: ReadonlyMap<string, UnrecordedKnown>,
): Map<string, UnrecordedKnown> {
	const kept = new Map(file);
	for (const [folder, { said: _, ...mine }] of read) {
		const { said } = file.get(folder) ?? {};
		kept.set(folder, { ...mine, ...(said === undefined ? {} : { said }) });
	}
	return kept;
}

/** What a pass's line says of the folders no record speaks for, where it lists any. */
export function unrecordedSaid(passed: UnrecordedCounted): string {
	if (passed.unrecorded === 0) {
		return passed.wouldUnkept === undefined ? "" : ` (${passed.wouldUnkept})`;
	}
	const kept =
		passed.firstUnrecordedKept === undefined
			? ""
			: `, the first since ${passed.firstUnrecordedKept}`;
	const unkept =
		passed.wouldUnkept === undefined ? "" : `; ${passed.wouldUnkept}`;
	return ` (${passed.unrecorded} that no record speaks for: ${passed.unrecordedAsided} set aside whole with a note now, holding ${passed.unrecordedAsidedBytes} bytes; ${passed.would.length} that would be set aside, each said in a line of its own; ${passed.unrecordedKept} kept where they stand${kept}${unkept})`;
}

/**
 * The lines a pass gives its runner's journal after its own, one
 * for each folder no record speaks for that it would set aside and
 * didn't: its path, its bytes, why it would go and why not now.
 */
export function wouldLines(passed: Pick<UnrecordedCounted, "would">): string[] {
	return passed.would.map((one) => {
		const bytes =
			one.bytes === undefined
				? "bytes not counted"
				: `${one.more ? "over " : ""}${one.bytes} bytes`;
		return `session folders: would set aside ${one.folder}, holding ${bytes}: ${one.why}; ${one.notNow}`;
	});
}
