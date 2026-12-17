/**
 * Changes the shape of the spend ledger, once, with no pi session: its
 * sessions kept as numbers, a dropped call's mark on its call's row
 * and the serving account as a number, on the terms
 * `extensions/spend-workflow/number.ts` says. It writes the ledger
 * anew into a file beside it and puts that in the ledger's place, so a
 * run changes the ledger whole or leaves it as it was, and sheds no
 * row.
 *
 * Nothing runs this by itself: no session, start or timer changes a
 * ledger's shape. No session runs it on a machine the person works
 * at, the laptop or the Mac, at any cap, until that machine's disk
 * owner has given a cap for it by the sha it runs. It is for a ledger
 * that a whole shedding still leaves over its bound.
 *
 * It is run by hand and prints the record it left:
 *
 *   node scripts/number-ledger.ts --cap BYTES [--minutes N]
 *                                  [--dir FOLDER] [--agree] [--back]
 *
 * `--cap` is how many bytes the machine's drives may write while it
 * runs; the run ends itself past that with the ledger as it was, and
 * is refused without one. `--minutes` is how long it may take, twenty
 * unless given. Run it where its memory is bound and its work waits
 * behind the person's, as a scope of the background slice does, and
 * once the machine's sessions run a harness that holds this: one from
 * before reads a numbered ledger true but is refused every write to
 * it, and can't open it anew.
 *
 * The ledger is as it was until the new file sums to the same cost
 * over the same turns, holds as many calls and marks, and passes its
 * own check. `--agree` also reads the ledger's sums before and after
 * (the whole, and spend by model, day, session, kind, repo and hypha),
 * prints them with the record, and ends 1 where a sum came apart by a
 * cent or a turn. `--dir` changes the ledger in another folder than
 * the package's own, as a copy of a ledger is changed.
 *
 * `--back` puts it back: it writes a numbered ledger anew in the first
 * shape, row for row, on the same terms and under a cap of its own.
 * The run prints that command when it has numbered a ledger.
 *
 * It ends 3 where the ledger was not changed: refused, left to a pass
 * that holds it, or ended before the ledger changed, in which case it
 * wrote up to its cap for nothing and the next run begins anew.
 */

import {
	type NumberedSettled,
	numberHere,
} from "../extensions/spend-workflow/number.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { shedArguments, sumsApart, sumsOf } from "./shed-ledger.ts";

const USAGE =
	"Usage: node scripts/number-ledger.ts --cap BYTES [--minutes N] [--dir FOLDER] [--agree] [--back]";

/** What a run by hand was asked, or what it can't take. */
export function numberArguments(
	args: readonly string[],
): (ReturnType<typeof shedArguments> & { back?: true }) | { stray: string } {
	const back = args.includes("--back");
	const asked = shedArguments(args.filter((arg) => arg !== "--back"));
	return "stray" in asked || !back ? asked : { ...asked, back: true };
}

/** A change of shape with what was read on either side of it. */
export interface NumberedAgreeing {
	readonly settled: NumberedSettled;
	/** The sums that came apart, where they were read; none where the change kept them. */
	readonly apart?: readonly string[];
	/** The command that puts a ledger this run numbered back in the first shape. */
	readonly putBack?: string;
}

/** Whether a run changed the ledger, which it does whole or not at all. */
const changedWhole = (settled: NumberedSettled): boolean =>
	settled.kind === "ran" && settled.record.whole;

/**
 * Change the shape of the ledger in `dir` as {@link numberHere} does,
 * with `agree` reading its sums on either side, and say how a ledger
 * it numbered is put back.
 */
export async function numberAgreeing(
	asked: Parameters<typeof numberHere>[0] & { agree?: true },
	dir = stateDir("observability"),
): Promise<NumberedAgreeing> {
	const { agree, ...how } = asked;
	const before = agree ? await sumsOf(dir) : undefined;
	const settled = await numberHere(how, dir);
	const numbered = changedWhole(settled) && how.back !== true;
	return {
		settled,
		...(before === undefined
			? {}
			: { apart: sumsApart(before, await sumsOf(dir)) }),
		...(numbered
			? {
					putBack: `node scripts/number-ledger.ts --back --cap BYTES --dir ${dir}`,
				}
			: {}),
	};
}

async function main(): Promise<void> {
	const asked = numberArguments(process.argv.slice(2));
	if ("stray" in asked) {
		console.error(`Not an option this takes: ${asked.stray}\n${USAGE}`);
		process.exit(2);
	}
	const { dir, ...how } = asked;
	const agreeing = await numberAgreeing(how, dir);
	console.log(JSON.stringify(agreeing, null, 2));
	if ((agreeing.apart?.length ?? 0) > 0) process.exit(1);
	if (!changedWhole(agreeing.settled)) process.exit(3);
}

if (import.meta.main) {
	await main();
}
