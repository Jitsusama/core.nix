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
 *
 * `--shrink` ends a shedding that took everything old enough with one
 * shrink of the file, whatever share of it is free. `--minutes` is how
 * long it sheds before it leaves the rest to the next run, twenty
 * unless given. Run it where its memory is bound and its work waits
 * behind the person's, as a scope of the background slice does.
 *
 * Once that record stands, the daily measure sheds after its report
 * (`measure.ts`), five minutes at the most, and never shrinks.
 */

import {
	type ShedSettled,
	settleShed,
} from "../extensions/spend-workflow/shed.ts";
import { homeStops } from "../extensions/spend-workflow/shed-stops.ts";
import { stateDir } from "../lib/internal/paths.ts";

const USAGE = "Usage: node scripts/shed-ledger.ts [--shrink] [--minutes N]";

/** How long a run by hand sheds unless told, in minutes. */
const BY_HAND_MINUTES = 20;

/** What a run by hand was asked, or what it can't take. */
export function shedArguments(
	args: readonly string[],
): { shrink: boolean; minutes: number } | { stray: string } {
	let shrink = false;
	let minutes = BY_HAND_MINUTES;
	for (let i = 0; i < args.length; i++) {
		const arg = args[i];
		if (arg === "--shrink") shrink = true;
		else if (arg === "--minutes" && Number(args[i + 1]) > 0) {
			minutes = Number(args[++i]);
		} else return { stray: String(arg) };
	}
	return { shrink, minutes };
}

/**
 * Shed the ledger in `dir`, the package's own unless given, pausing as
 * this machine's stops say. By itself it takes nothing before a first
 * run by hand has left its record.
 */
export async function shedHere(
	asked: { byHand?: boolean; shrink?: boolean; minutes?: number } = {},
	dir = stateDir("observability"),
): Promise<ShedSettled> {
	const stops = homeStops();
	return await settleShed(dir, {
		pause: stops.pause,
		stops: stops.reads,
		appsStallUs: stops.stallUs,
		...(asked.byHand ? { byHand: true } : {}),
		...(asked.shrink ? { shrink: true } : {}),
		...(asked.minutes === undefined
			? {}
			: { atMostMs: asked.minutes * 60_000 }),
	});
}

async function main(): Promise<void> {
	const asked = shedArguments(process.argv.slice(2));
	if ("stray" in asked) {
		console.error(`Not an option this takes: ${asked.stray}\n${USAGE}`);
		process.exit(2);
	}
	const settled = await shedHere({ byHand: true, ...asked });
	console.log(JSON.stringify(settled, null, 2));
}

if (import.meta.main) {
	await main();
}
