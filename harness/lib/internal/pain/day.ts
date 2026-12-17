/**
 * One UTC day of a machine's pains, counted from its file and its
 * marks: what its sessions met, which of it went sore, and how much of
 * that reached the network by the session that met it, with nobody
 * watching.
 *
 * This is the count the behaviour is held to. A pain found is one
 * whose mark says it went sore on the day. It reached the network
 * where the mark names the send that put it, and the minutes are from
 * the first call of the window that made it sore to that send: the
 * time the machine's sessions paid before any cell could be working
 * on it. A pain the told session said was its own doing is counted
 * apart, as neither put nor left: it was weighed by the one session
 * that could, and there was no cause for a cell. A put outranks that
 * word: a pain some session went on to put is counted as put alone.
 * A pain whose need the mesh sent to nobody, because a hypha holds it
 * already, is counted apart too, as held: it reached no cell anew and
 * its minutes say nothing of how long a cell took to be on it.
 *
 * Known wrong: a pain's mark lasts a week and a later finding of the
 * same pain writes over it, so a day read more than a week on has lost
 * the marks found again since. A send that reached a cell is counted
 * as reaching the network whatever the cell then did with it.
 */

import { PROGRAM, painsSince } from "./kept.ts";
import type { PainKind } from "./met.ts";
import { type Mark, marksKept } from "./sore.ts";

const DAY_MS = 24 * 60 * 60_000;
const MINUTE_MS = 60_000;

/** How many of a day's signatures a count lists, the most met first. */
const KINDS_LISTED = 12;

/** One signature's share of a day. */
export interface KindOfDay {
	readonly sign: string;
	readonly kind: PainKind;
	readonly tool: string;
	readonly words: string;
	readonly met: number;
	/** In how many sessions; none where a program said it of itself. */
	readonly sessions: number;
}

/** One pain found sore on a day, and what became of it. */
export interface FoundOfDay {
	readonly sign: string;
	readonly tool: string;
	readonly words: string;
	/** When the first call of its window was met. */
	readonly since: string;
	readonly soreAt: string;
	/** How many sessions were told of it. */
	readonly told: number;
	/** When it was put to the network, and to whom, where it was. */
	readonly putAt?: string;
	readonly to?: readonly string[];
	/** Whole minutes from its first call to its put. */
	readonly minutes?: number;
	/**
	 * The hypha that held it already, where its need went to nobody,
	 * when the mesh answered so, and the cell on that hypha then, none
	 * where no live cell was. A pain held was not put, and has no put's
	 * time, cells or minutes.
	 */
	readonly held?: string;
	readonly heldAt?: string;
	readonly heldBy?: string;
	/** When its told session said it was its own doing, and why; none of a pain put. */
	readonly ownAt?: string;
	readonly why?: string;
}

/** A machine's pains for one UTC day. */
export interface PainDay {
	/** The day, as `YYYY-MM-DD`. */
	readonly day: string;
	readonly met: number;
	readonly refused: number;
	readonly failed: number;
	/** How many sessions met one; a program is none. */
	readonly sessions: number;
	/** How many of the day's lines a program said of itself. */
	readonly programs: number;
	/** How many signatures were met, and the most met of them. */
	readonly signatures: number;
	readonly kinds: readonly KindOfDay[];
	readonly found: readonly FoundOfDay[];
	/** How many of the found were put to the network and reached a cell. */
	readonly put: number;
	/** How many of the found a hypha held already, so their need went to nobody. */
	readonly held: number;
	/** How many of those held had no live cell on their hypha. */
	readonly heldAlone: number;
	/** How many of the found a told session said were its own doing. */
	readonly own: number;
	/** The median minutes from first call to put, where any was put. */
	readonly medianMinutes?: number;
}

/** The middle of `numbers`, the mean of the two middles where even. */
function median(numbers: readonly number[]): number | undefined {
	const sorted = [...numbers].sort((a, b) => a - b);
	const upper = sorted[Math.floor(sorted.length / 2)];
	if (upper === undefined) return undefined;
	if (sorted.length % 2 === 1) return upper;
	const lower = sorted[sorted.length / 2 - 1] ?? upper;
	return (lower + upper) / 2;
}

/** What a mark says became of its pain. */
function foundOf(mark: Mark): FoundOfDay {
	const { put, own } = mark;
	return {
		sign: mark.sign,
		tool: mark.tool,
		words: mark.words,
		since: mark.since,
		soreAt: mark.soreAt,
		told: mark.told.length,
		...(put !== undefined &&
			put.held === undefined && {
				putAt: put.at,
				to: put.to,
				minutes: Math.max(
					0,
					Math.round((Date.parse(put.at) - Date.parse(mark.since)) / MINUTE_MS),
				),
			}),
		...(put?.held !== undefined && {
			held: put.held,
			heldAt: put.at,
			...(put.cell !== undefined && { heldBy: put.cell }),
		}),
		...(put === undefined &&
			own !== undefined && { ownAt: own.at, why: own.why }),
	};
}

/**
 * The pains kept in `folder` for the UTC day `day` (`YYYY-MM-DD`), or
 * nothing where `day` names no day. A folder that isn't there counts
 * as a day with nothing met. Never throws.
 */
export async function painDay(
	folder: string,
	day: string,
): Promise<PainDay | undefined> {
	const from = /^\d{4}-\d{2}-\d{2}$/u.test(day)
		? Date.parse(`${day}T00:00:00.000Z`)
		: Number.NaN;
	if (Number.isNaN(from)) return undefined;
	const to = from + DAY_MS;
	const rows = (await painsSince(folder, from)).filter(
		(row) => Date.parse(row.at) < to,
	);
	const bySign = new Map<string, { kind: KindOfDay; sessions: Set<string> }>();
	for (const row of rows) {
		const held = bySign.get(row.sign) ?? {
			kind: { ...row, met: 0, sessions: 0 },
			sessions: new Set<string>(),
		};
		if (row.session !== PROGRAM) held.sessions.add(row.session);
		bySign.set(row.sign, {
			kind: {
				sign: row.sign,
				kind: row.kind,
				tool: row.tool,
				words: row.words,
				met: held.kind.met + 1,
				sessions: held.sessions.size,
			},
			sessions: held.sessions,
		});
	}
	const found = (await marksKept(folder))
		.filter((mark) => {
			const at = Date.parse(mark.soreAt);
			return at >= from && at < to;
		})
		.sort((a, b) => Date.parse(a.soreAt) - Date.parse(b.soreAt))
		.map(foundOf);
	const minutes = found.flatMap((one) => one.minutes ?? []);
	const middle = median(minutes);
	return {
		day,
		met: rows.length,
		refused: rows.filter((row) => row.kind === "refused").length,
		failed: rows.filter((row) => row.kind === "failed").length,
		sessions: new Set(
			rows.flatMap((row) => (row.session === PROGRAM ? [] : row.session)),
		).size,
		programs: rows.filter((row) => row.session === PROGRAM).length,
		signatures: bySign.size,
		kinds: [...bySign.values()]
			.map((held) => held.kind)
			.sort((a, b) => b.met - a.met || a.sign.localeCompare(b.sign))
			.slice(0, KINDS_LISTED),
		found,
		put: minutes.length,
		held: found.filter((one) => one.held !== undefined).length,
		heldAlone: found.filter(
			(one) => one.held !== undefined && one.heldBy === undefined,
		).length,
		own: found.filter((one) => one.ownAt !== undefined).length,
		...(middle !== undefined && { medianMinutes: middle }),
	};
}
