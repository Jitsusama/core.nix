/**
 * Sheds the spend ledger of what is older than it keeps, with no pi
 * session: tool calls, inner calls and dropped calls' marks past
 * thirty days and turns past sixty, on the terms
 * `extensions/spend-workflow/shed.ts` says, pausing at a piece's end
 * where this machine's reclaim gave up or the person's apps stalled
 * (`shed-stops.ts`).
 *
 * A ledger's first shedding is run by hand, so that somebody watches
 * it, and prints the record it left:
 *
 *   node scripts/shed-ledger.ts [--shrink] [--minutes N]
 *                                [--dir FOLDER] [--agree]
 *
 * `--shrink` ends a shedding that took everything old enough with one
 * shrink of the file, whatever share of it is free. `--minutes` is how
 * long it sheds before it leaves the rest to the next run, twenty
 * unless given. Run it where its memory is bound and its work waits
 * behind the person's, as a scope of the background slice does.
 *
 * `--dir` sheds the ledger in another folder than the package's own,
 * as a copy of a ledger is shed before the ledger itself. `--agree`
 * reads the ledger's sums before and after (the whole, and spend by
 * model, day, session, kind, repo and hypha) and the rows old enough
 * to take, prints them with the record, and ends 1 where a sum came
 * apart by a cent or a turn.
 *
 * Once that record stands, the daily measure sheds after its report
 * (`measure.ts`), five minutes at the most, and never shrinks.
 */

import { join } from "node:path";
import { LEDGER_NAME } from "../extensions/spend-workflow/keeper.ts";
import {
	type ShedSettled,
	shedHere,
} from "../extensions/spend-workflow/shed.ts";
import {
	type CostDimension,
	oldRows,
	openTurnStore,
	type ShedTableName,
} from "../lib/core/observability/ledger/index.ts";
import { stateDir } from "../lib/internal/paths.ts";

const USAGE =
	"Usage: node scripts/shed-ledger.ts [--shrink] [--minutes N] [--dir FOLDER] [--agree]";

/** How long a run by hand sheds unless told, in minutes. */
const BY_HAND_MINUTES = 20;

/** What a run by hand was asked, or what it can't take. */
export function shedArguments(
	args: readonly string[],
):
	| { shrink: boolean; minutes: number; dir?: string; agree?: true }
	| { stray: string } {
	let shrink = false;
	let minutes = BY_HAND_MINUTES;
	let dir: string | undefined;
	let agree = false;
	for (let i = 0; i < args.length; i++) {
		const arg = args[i];
		const next = args[i + 1];
		if (arg === "--shrink") shrink = true;
		else if (arg === "--agree") agree = true;
		else if (arg === "--minutes" && Number(next) > 0) {
			minutes = Number(args[++i]);
		} else if (arg === "--dir" && next !== undefined) {
			dir = args[++i];
		} else return { stray: String(arg) };
	}
	return {
		shrink,
		minutes,
		...(dir === undefined ? {} : { dir }),
		...(agree ? { agree: true } : {}),
	};
}

/**
 * A ledger's sums as a shedding must leave them: under `whole` the one
 * sum of everything, and under each way spend is told the cost and the
 * turns of every slice.
 */
export type Sums = Readonly<
	Record<
		string,
		Readonly<Record<string, readonly [cost: number, turns: number]>>
	>
>;

/** The ways spend is told that a shedding must leave as they were. */
const SUMMED: readonly CostDimension[] = [
	"model",
	"day",
	"session",
	"kind",
	"repo",
	"quest",
];

/** The sums of the ledger in `dir`. */
export async function sumsOf(dir: string): Promise<Sums> {
	const store = await openTurnStore(join(dir, LEDGER_NAME));
	try {
		const whole = await store.total();
		const sums: Record<string, Record<string, [number, number]>> = {
			whole: { all: [whole.cost, whole.turns] },
		};
		for (const of of SUMMED) {
			sums[of] = Object.fromEntries(
				(await store.costBy(of)).map((slice) => [
					String(slice.key),
					[slice.cost, slice.turns],
				]),
			);
		}
		return sums;
	} finally {
		await store.close();
	}
}

/** Half a cent: two sums of the same cents added in another order differ by far less. */
const HALF_A_CENT = 0.005;

/**
 * Each sum that reads otherwise `after` than `before` by a cent or a
 * turn, a line each in the order they are told; none where they agree.
 */
export function sumsApart(before: Sums, after: Sums): string[] {
	const apart: string[] = [];
	for (const of of new Set([...Object.keys(before), ...Object.keys(after)])) {
		const was = before[of] ?? {};
		const is = after[of] ?? {};
		const keys = new Set([...Object.keys(was), ...Object.keys(is)]);
		for (const key of [...keys].sort()) {
			const [cost, turns] = was[key] ?? [0, 0];
			const [costNow, turnsNow] = is[key] ?? [0, 0];
			if (Math.abs(cost - costNow) < HALF_A_CENT && turns === turnsNow)
				continue;
			apart.push(
				`${of} ${key}: ${cost.toFixed(2)} over ${turns} turns before, ${costNow.toFixed(2)} over ${turnsNow} after.`,
			);
		}
	}
	return apart;
}

/** A shedding with what was read on either side of it. */
export interface ShedAgreeing {
	readonly settled: ShedSettled;
	/** The sums that came apart; none where the shedding kept them. */
	readonly apart: readonly string[];
	/** The whole's cost and turns, before and after. */
	readonly whole: readonly [
		readonly [number, number],
		readonly [number, number],
	];
	/** The rows old enough to take, before and after. */
	readonly old: readonly [
		Record<ShedTableName, number>,
		Record<ShedTableName, number>,
	];
}

/**
 * Shed the ledger in `dir` as {@link shedHere} does, reading its sums
 * and the rows old enough to take on either side, by one clock.
 */
export async function shedAgreeing(
	asked: Parameters<typeof shedHere>[0],
	dir = stateDir("observability"),
): Promise<ShedAgreeing> {
	const ledger = join(dir, LEDGER_NAME);
	const now = Date.now();
	const before = await sumsOf(dir);
	const old = await oldRows(ledger, now);
	const settled = await shedHere(asked, dir);
	const after = await sumsOf(dir);
	return {
		settled,
		apart: sumsApart(before, after),
		whole: [before.whole?.all ?? [0, 0], after.whole?.all ?? [0, 0]],
		old: [old, await oldRows(ledger, now)],
	};
}

async function main(): Promise<void> {
	const asked = shedArguments(process.argv.slice(2));
	if ("stray" in asked) {
		console.error(`Not an option this takes: ${asked.stray}\n${USAGE}`);
		process.exit(2);
	}
	const { dir, agree, ...how } = asked;
	if (!agree) {
		const settled = await shedHere({ byHand: true, ...how }, dir);
		console.log(JSON.stringify(settled, null, 2));
		return;
	}
	const agreeing = await shedAgreeing({ byHand: true, ...how }, dir);
	console.log(JSON.stringify(agreeing, null, 2));
	if (agreeing.apart.length > 0) process.exit(1);
}

if (import.meta.main) {
	await main();
}
