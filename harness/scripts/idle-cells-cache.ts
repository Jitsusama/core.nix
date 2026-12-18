/**
 * The three ways the idle-cell count found a prompt cache lost that a
 * rest alone doesn't explain (`idle-cells.ts` sums the rest): a first
 * call after a session started again on a newly laid harness, by the
 * harness laid, a wake after the session summed its context up as it
 * rested, and a wake on a cache its cell had last written to be kept
 * five minutes. On one worker machine on 16 December 2026 the
 * first was 31 of 38 restarts onto one lay reading nothing cached, and
 * the second four sessions that had stayed on a harness from before
 * the hour cache, paying for their whole context each half hour. A
 * day later 18 of 21 cold restarts on another machine had a
 * compaction in the gap, whose summary no lay could have kept read.
 *
 * It sums what `idle-cells-log.ts` read and says it as lines; it reads
 * no file.
 */

import {
	CACHE_WINDOW_MS,
	type CacheRead,
	HOUR_MS,
	type Restart,
	type Wake,
} from "./idle-cells-log.ts";

/** A count of first calls and what they cost. */
interface Tally {
	readonly wakes: number;
	readonly cost: number;
}

/** First calls after a restart onto one laid harness, by how much of the prompt each read cached. */
export interface Lay {
	readonly laid: string;
	readonly restarts: number;
	readonly unread: Tally;
	readonly part: Tally;
	readonly warm: Tally;
}

/** One cell's cold wakes on a cache kept five minutes. */
export interface ShortKept extends Tally {
	/** Its address, or the start of its session's id where it says none. */
	readonly cell: string;
}

/** Wakes after the session summed its context up as it rested. */
export interface AfterCompaction {
	readonly wakes: number;
	/** Those whose first call read under half of its prompt cached. */
	readonly cold: Tally;
	/** First calls after a restart that followed one, left out of the lays. */
	readonly restarts: number;
}

/** How many lays and cells are named: the costliest, since a day has dozens of each. */
const NAMED = 8;

/**
 * First calls after a restart summed by the harness laid, the costliest
 * cold lay first. One that followed a compaction is left out: it had
 * the summary to write whatever was laid.
 */
export function laysOf(all: readonly Restart[]): Lay[] {
	const restarts = all.filter((one) => one.compacted !== true);
	const of = (some: readonly Restart[], read: CacheRead): Tally => {
		const those = some.filter((one) => one.read === read);
		return { wakes: those.length, cost: sum(those.map((one) => one.cost)) };
	};
	const cold = (lay: Lay) => lay.unread.cost + lay.part.cost;
	return [...new Set(restarts.map((one) => one.laid))]
		.map((laid) => {
			const onto = restarts.filter((one) => one.laid === laid);
			return {
				laid,
				restarts: onto.length,
				unread: of(onto, "none"),
				part: of(onto, "part"),
				warm: of(onto, "warm"),
			};
		})
		.sort(
			(a, b) =>
				cold(b) - cold(a) ||
				b.restarts - a.restarts ||
				a.laid.localeCompare(b.laid),
		);
}

/**
 * Each cell's cold wakes after five minutes to an hour of rest on a
 * cache it had last written to be kept five minutes, the costliest
 * cell first. Those are the wakes a cache kept an hour would have
 * found warm: a shorter rest isn't why such a cache was cold, a longer
 * one loses either cache, and a restart's first call is the lay's.
 */
export function shortKeptOf(
	cells: readonly {
		readonly session: string;
		readonly address?: string;
		readonly wakes: readonly Wake[];
	}[],
): ShortKept[] {
	return cells
		.map((cell) => {
			const cold = cell.wakes.filter(
				(wake) =>
					wake.short === true &&
					!wake.warm &&
					wake.restarted !== true &&
					wake.restedMs !== null &&
					wake.restedMs >= CACHE_WINDOW_MS &&
					wake.restedMs < HOUR_MS,
			);
			return {
				cell: cell.address ?? cell.session.slice(0, 8),
				wakes: cold.length,
				cost: sum(cold.map((wake) => wake.firstCost)),
			};
		})
		.filter((cell) => cell.wakes > 0)
		.sort((a, b) => b.cost - a.cost || a.cell.localeCompare(b.cell));
}

/** The wakes and restarts that followed a compaction, over a machine's cells. */
export function afterCompactionOf(
	cells: readonly {
		readonly wakes: readonly Wake[];
		readonly restarts: readonly Restart[];
	}[],
): AfterCompaction {
	const wakes = cells
		.flatMap((cell) => cell.wakes)
		.filter((wake) => wake.compacted === true);
	const cold = wakes.filter((wake) => !wake.warm);
	return {
		wakes: wakes.length,
		cold: { wakes: cold.length, cost: sum(cold.map((wake) => wake.firstCost)) },
		restarts: cells
			.flatMap((cell) => cell.restarts)
			.filter((one) => one.compacted === true).length,
	};
}

/** What restarts, compactions and a cache kept five minutes cost, a line each where there was any. */
export function cacheLines(
	lays: readonly Lay[],
	short: readonly ShortKept[],
	summed: AfterCompaction,
): string[] {
	const lines: string[] = [];
	if (lays.length > 0) {
		const all = (pick: (lay: Lay) => Tally): Tally => ({
			wakes: sum(lays.map((lay) => pick(lay).wakes)),
			cost: sum(lays.map((lay) => pick(lay).cost)),
		});
		const unread = all((lay) => lay.unread);
		const part = all((lay) => lay.part);
		lines.push(
			`- **After a restart onto a newly laid harness:** ${sum(lays.map((lay) => lay.restarts))} first calls while the cache written before the restart was still kept. ${unread.wakes} read nothing from the prompt cache, for ${dollars(unread.cost)}, and ${part.wakes} read under half of its prompt there, for ${dollars(part.cost)}.`,
		);
	}
	if (summed.wakes > 0 || summed.restarts > 0) {
		const one = summed.restarts === 1;
		const left =
			summed.restarts > 0
				? ` ${summed.restarts} first ${one ? "call" : "calls"} after a restart onto a newly laid harness followed one too, and ${one ? "is" : "are"} left out of that line.`
				: "";
		lines.push(
			`- **After a compaction at rest:** ${summed.wakes} wakes came after their cell summed its context up as it rested, so their first calls wrote the summary to the prompt cache whatever the rest. ${summed.cold.wakes} read under half of their prompt cached, for ${dollars(summed.cold.cost)}.${left}`,
		);
	}
	if (short.length > 0) {
		const named = short
			.slice(0, NAMED)
			.map((one) => `${one.cell} ${one.wakes} (${dollars(one.cost)})`)
			.join(", ");
		const more =
			short.length > NAMED ? `, and ${short.length - NAMED} more` : "";
		lines.push(
			`- **On a cache kept five minutes:** ${sum(short.map((one) => one.wakes))} wakes after five minutes to an hour of rest found cold a prompt cache their cell had last written to be kept five minutes, as a harness from before the hour cache writes it, for ${dollars(sum(short.map((one) => one.cost)))}. By cell: ${named}${more}.`,
		);
	}
	return lines;
}

/** First calls after a restart as a table by the harness laid, or nothing where none restarted. */
export function laysTable(lays: readonly Lay[]): string[] {
	if (lays.length === 0) return [];
	const cell = (tally: Tally) => `${tally.wakes} (${dollars(tally.cost)})`;
	return [
		"| Harness laid | Restarts | Read nothing cached | Read under half | Warm |",
		"|---|---|---|---|---|",
		...lays
			.slice(0, NAMED)
			.map(
				(lay) =>
					`| ${lay.laid} | ${lay.restarts} | ${cell(lay.unread)} | ${cell(lay.part)} | ${cell(lay.warm)} |`,
			),
		"",
		...(lays.length > NAMED
			? [
					`The table names the ${NAMED} lays that cost most, and leaves out ${lays.length - NAMED} more.`,
					"",
				]
			: []),
	];
}

/** An amount in dollars, to the cent. */
export function dollars(amount: number): string {
	return `$${amount.toFixed(2)}`;
}

function sum(values: readonly number[]): number {
	return values.reduce((a, b) => a + b, 0);
}
