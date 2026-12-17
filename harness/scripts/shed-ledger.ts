/**
 * Sheds the spend ledger of what is older than it keeps, with no pi
 * session: tool calls, inner calls and dropped calls' marks past
 * thirty days and turns past sixty, on the terms
 * `extensions/spend-workflow/shed.ts` says. It writes what the ledger
 * keeps into a new file and puts that in the ledger's place, so a run
 * sheds the ledger whole or leaves it as it was.
 *
 * It is run by hand and prints the record it left:
 *
 *   node scripts/shed-ledger.ts --cap BYTES [--minutes N]
 *                                [--dir FOLDER] [--agree]
 *
 * `--cap` is how many bytes the machine's drives may write while it
 * runs; the run ends itself past that with the ledger as it was, and
 * is refused without one. `--minutes` is how long it may take, twenty
 * unless given. Run it where its memory is bound and its work waits
 * behind the person's, as a scope of the background slice does.
 *
 * No session runs this on a machine the person works at, at any cap,
 * until that machine's disk owner has given a cap for it by the sha it
 * runs: the form before this one cost a drive 167.8 GB in nine minutes.
 *
 * `--dir` sheds the ledger in another folder than the package's own,
 * as a copy of a ledger is shed. `--agree` reads the ledger's sums
 * before and after (the whole, and spend by model, day, session, kind,
 * repo and hypha) and the rows old enough to take, prints them with
 * the record, and ends 1 where a sum came apart by a cent or a turn.
 *
 * It ends 3 where the ledger was not shed: refused, left to a pass
 * that holds it, or ended before the ledger changed, in which case it
 * wrote up to its cap for nothing and the next run begins anew.
 *
 * `--night` is the run nobody watches, as a machine's timer starts
 * it: `node scripts/shed-ledger.ts --night [--minutes N] [--dir
 * FOLDER]`. It takes no cap and reads no sums. It begins only where
 * no try was begun in the twenty hours before, or twice as long for
 * each try in a row that left the ledger as it was, the shedding is
 * reckoned to give back 4 GiB or more, and its writes are reckoned to
 * fit its cap, which is five and a half times what the ledger is
 * reckoned to keep and 6 GB beside; it may take an hour unless told.
 * It prints what it reckoned and what it did, and ends 0 where it
 * shed the ledger or rightly began nothing, which a pass holding the
 * lease is, 3 where it was refused or began and the ledger is as it
 * was, and 1 where it threw, which says nothing of the ledger: its
 * record does.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { LEDGER_NAME } from "../extensions/spend-workflow/keeper.ts";
import {
	type NightSettled,
	nightHere,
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
	"Usage: node scripts/shed-ledger.ts --cap BYTES [--minutes N] [--dir FOLDER] [--agree]\n       node scripts/shed-ledger.ts --night [--minutes N] [--dir FOLDER]";

/** How long a run may take unless told, in minutes. */
const BY_HAND_MINUTES = 20;

/** Whether an option's value is a number that bounds something: past nought, and not without end. */
const bounds = (value: string | undefined): boolean =>
	Number.isFinite(Number(value)) && Number(value) > 0;

/** What a run by hand was asked, or what it can't take. */
export function shedArguments(
	args: readonly string[],
):
	| { minutes: number; capBytes?: number; dir?: string; agree?: true }
	| { night: true; minutes?: number; dir?: string }
	| { stray: string } {
	const night = args.includes("--night");
	if (night) {
		// A night's run reckons its own cap, and reads no sums nobody is
		// there to read.
		const barred = args.find((arg) => arg === "--cap" || arg === "--agree");
		if (barred !== undefined) return { stray: barred };
		const asked = shedArguments(args.filter((arg) => arg !== "--night"));
		if ("stray" in asked || "night" in asked) return asked;
		return {
			night: true,
			...(args.includes("--minutes") ? { minutes: asked.minutes } : {}),
			...(asked.dir === undefined ? {} : { dir: asked.dir }),
		};
	}
	let minutes = BY_HAND_MINUTES;
	let capBytes: number | undefined;
	let dir: string | undefined;
	let agree = false;
	for (let i = 0; i < args.length; i++) {
		const arg = args[i];
		const next = args[i + 1];
		if (arg === "--agree") agree = true;
		else if (arg === "--minutes" && bounds(next)) {
			minutes = Number(args[++i]);
		} else if (arg === "--cap" && bounds(next)) {
			capBytes = Number(args[++i]);
		} else if (arg === "--dir" && next !== undefined) {
			dir = args[++i];
		} else return { stray: String(arg) };
	}
	return {
		minutes,
		...(capBytes === undefined ? {} : { capBytes }),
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

/** A ledger's sums and the rows old enough to take, as read at one moment. */
interface Read {
	readonly sums: Sums;
	readonly old: Record<ShedTableName, number>;
}

/**
 * Shed the ledger in `dir` as {@link shedHere} does, reading its sums
 * and the rows old enough to take on either side, by one clock. Each
 * side is read with the keepers' lease held, so no pass writes the
 * ledger between a read and the shedding: a pass in either gap made
 * sums differ though nothing was lost. Where the run never held the
 * lease, since it was refused, a pass held it or no ledger stands,
 * both sides are one read of the ledger as it stands once it ended.
 */
export async function shedAgreeing(
	asked: Parameters<typeof shedHere>[0],
	dir = stateDir("observability"),
): Promise<ShedAgreeing> {
	const ledger = join(dir, LEDGER_NAME);
	const now = Date.now();
	// Reading the sums opens the ledger, which makes one where none is.
	const read = async (): Promise<Read> =>
		existsSync(ledger)
			? { sums: await sumsOf(dir), old: await oldRows(ledger, now) }
			: {
					sums: {},
					old: { tool_calls: 0, inner_calls: 0, dropped_calls: 0, turns: 0 },
				};
	const sides: { before?: Read; after?: Read } = {};
	const settled = await shedHere(
		{
			...asked,
			held: async (when) => {
				sides[when] = await read();
			},
		},
		dir,
	);
	const after = sides.after ?? (await read());
	const before = sides.before ?? after;
	return {
		settled,
		apart: sumsApart(before.sums, after.sums),
		whole: [before.sums.whole?.all ?? [0, 0], after.sums.whole?.all ?? [0, 0]],
		old: [before.old, after.old],
	};
}

/** Whether a run shed the ledger, which it does whole or not at all. */
const shedWhole = (settled: ShedSettled): boolean =>
	settled.kind === "shed" && settled.record.whole;

/**
 * What a night's run ends with: 0 where it shed the ledger or rightly
 * began nothing, as where a pass held the lease and the next firing
 * tries again; 3 where it was refused or began and the ledger is as
 * it was.
 */
export function nightEndsWith(settled: NightSettled): 0 | 3 {
	if (settled.kind !== "ran") return 0;
	const { kind } = settled.settled;
	if (kind === "held" || kind === "none") return 0;
	return shedWhole(settled.settled) ? 0 : 3;
}

async function main(): Promise<void> {
	const asked = shedArguments(process.argv.slice(2));
	if ("stray" in asked) {
		console.error(`Not an option this takes: ${asked.stray}\n${USAGE}`);
		process.exit(2);
	}
	if ("night" in asked) {
		const settled = await nightHere(asked, asked.dir);
		console.log(JSON.stringify(settled, null, 2));
		process.exit(nightEndsWith(settled));
	}
	const { dir, agree, ...how } = asked;
	if (!agree) {
		const settled = await shedHere(how, dir);
		console.log(JSON.stringify(settled, null, 2));
		if (!shedWhole(settled)) process.exit(3);
		return;
	}
	const agreeing = await shedAgreeing(how, dir);
	console.log(JSON.stringify(agreeing, null, 2));
	if (agreeing.apart.length > 0) process.exit(1);
	if (!shedWhole(agreeing.settled)) process.exit(3);
}

if (import.meta.main) {
	await main();
}
