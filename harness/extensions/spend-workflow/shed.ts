/**
 * The ledger's shedding as one run settles it (the library's shed.ts
 * says what is kept and what is left): by hand, in no session, and on
 * the terms every run that writes the ledger anew is held to
 * (anew.ts): a cap on what the drives may write, room beside the
 * ledger, the keepers' lease, the machine's stops, and one record of
 * what it did beside the ledger.
 *
 * Nothing sheds by itself. Writing the ledger anew is worth its bytes
 * only when enough of it is old, and where that line lies, and under
 * what cap, is not ruled yet.
 */

import {
	type ShedTable,
	shedLedger,
} from "../../lib/core/observability/ledger/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import {
	type AnewDeps,
	type AnewSettled,
	settleAnew,
	type TermsRecord,
} from "./anew.ts";
import { homeStops } from "./shed-stops.ts";

/** The record of the last shedding, beside the ledger. */
export const SHED_NAME = "ledger-shed.json";

/** What a run said of itself. */
export interface ShedRecord extends TermsRecord {
	readonly before: { readonly calls: string; readonly turns: string };
	/** Each table's rows shed; none where the run ended before the ledger changed. */
	readonly tables: readonly ShedTable[];
}

/** How a run ended. */
export type ShedSettled =
	| Exclude<AnewSettled<ShedRecord>, { kind: "ran" }>
	| { readonly kind: "shed"; readonly record: ShedRecord };

/** Shed the ledger in `dir` on those terms, and say what was done. */
export async function settleShed(
	dir: string,
	deps: AnewDeps = {},
): Promise<ShedSettled> {
	const settled = await settleAnew(dir, deps, {
		recordName: SHED_NAME,
		noun: "shedding",
		done: "shed",
		run: (ledger, now, asks) =>
			shedLedger(ledger, {
				now,
				...(deps.pieceRows === undefined ? {} : { pieceRows: deps.pieceRows }),
				...asks,
			}),
		said: (shed) => ({ before: shed.before, tables: shed.tables }),
	});
	return settled.kind === "ran"
		? { kind: "shed", record: settled.record }
		: settled;
}

/** What a run by hand is asked. */
export interface AskedByHand {
	capBytes?: number;
	minutes?: number;
	/** What the drives have written, where it is not the machine's own count. */
	drivesWrote?: () => number | undefined;
}

/** What a run on this machine is given: what was asked, and this machine's stops. */
export function depsHere(asked: AskedByHand): AnewDeps {
	const stops = homeStops();
	return {
		pause: stops.pause,
		waits: stops.waits,
		stops: stops.reads,
		...(asked.capBytes === undefined ? {} : { capBytes: asked.capBytes }),
		...(asked.drivesWrote === undefined
			? {}
			: { drivesWrote: asked.drivesWrote }),
		...(asked.minutes === undefined
			? {}
			: { atMostMs: asked.minutes * 60_000 }),
	};
}

/**
 * Shed the ledger in `dir`, the package's own unless given, under the
 * cap it is told and ending or resting as this machine's stops say.
 */
export async function shedHere(
	asked: AskedByHand = {},
	dir = stateDir("observability"),
): Promise<ShedSettled> {
	return await settleShed(dir, depsHere(asked));
}
