/**
 * The one change of the ledger's shape as one run settles it (the
 * library's number.ts says what changes and what stays): by hand, in
 * no session, and on the terms every run that writes the ledger anew
 * is held to (anew.ts): a cap on what the drives may write, room
 * beside the ledger, the keepers' lease, the machine's stops, and one
 * record of what it did beside the ledger.
 *
 * Nothing numbers a ledger by itself: no session, start or timer.
 * `scripts/number-ledger.ts` is the one command that does.
 */

import {
	NUMBERED_SUFFIX,
	numberLedger,
} from "../../lib/core/observability/ledger/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import {
	type AnewDeps,
	type AnewSettled,
	settleAnew,
	type TermsRecord,
} from "./anew.ts";
import { type AskedByHand, depsHere } from "./shed.ts";

/**
 * How many times a numbered ledger's size its first shape may come
 * to, for the room a way back asks: a made ledger came to 1.7 times,
 * and the ledger at home is reckoned at 2.4.
 */
const BACK_GROWS = 3;

/** The record of the last change of shape, beside the ledger. */
export const NUMBERED_NAME = "ledger-numbered.json";

/** What a run said of itself. */
export interface NumberedRecord extends TermsRecord {
	/** The shape the ledger stands in after the run: nought as first made, one numbered. */
	readonly shape: number;
	/** Whether the run was to take a numbered ledger back. */
	readonly back: boolean;
	/** How many rows of each kind were written anew; none where the ledger is as it was. */
	readonly rows?: Readonly<Record<string, number>>;
}

/** How a run ended. */
export type NumberedSettled = AnewSettled<NumberedRecord>;

/**
 * Number the ledger in `dir` on those terms, or with `back` take a
 * numbered one to the first shape again, and say what was done.
 */
export async function settleNumbered(
	dir: string,
	deps: AnewDeps = {},
	back = false,
): Promise<NumberedSettled> {
	return await settleAnew(dir, deps, {
		recordName: NUMBERED_NAME,
		noun: "change of shape",
		done: back ? "taken back" : "numbered",
		suffix: NUMBERED_SUFFIX,
		...(back ? { grows: BACK_GROWS } : {}),
		run: (ledger, _now, asks) =>
			numberLedger(ledger, {
				back,
				...(deps.pieceRows === undefined ? {} : { pieceRows: deps.pieceRows }),
				...asks,
			}),
		said: (numbered) => ({
			shape: numbered.shape,
			back,
			...(numbered.rows === undefined ? {} : { rows: numbered.rows }),
		}),
	});
}

/**
 * Change the shape of the ledger in `dir`, the package's own unless
 * given, under the cap it is told and ending or resting as this
 * machine's stops say.
 */
export async function numberHere(
	asked: AskedByHand & { back?: boolean } = {},
	dir = stateDir("observability"),
): Promise<NumberedSettled> {
	return await settleNumbered(dir, depsHere(asked), asked.back === true);
}
