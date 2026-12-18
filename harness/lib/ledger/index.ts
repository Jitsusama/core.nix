/**
 * Reading pi's session logs into billable turns.
 *
 * This knows pi's log format: which entry types are billable, that a
 * compaction carries its usage at the top level rather than under
 * `message`, that a session header names the working directory, that
 * a quest-workflow entry names the quest, and that a log's first
 * `model_change`, or the entry of its start, names the role its
 * session was started under, and that the entry of a move up names
 * the role it was moved to. None of that is portable
 * to another harness, which is why it lives here and not in the core
 * package, where it sat until the layering was noticed.
 *
 * What is portable stays in core: the turn and its record, the store
 * that holds them, and the summaries computed over them.
 */

export { toldLedgerTools } from "../internal/workplace/ledger-tools.ts";
export { CARRY_VERSION, readCarry, writeCarry } from "./carry.ts";
export { moveSaid, roleStartedUnder } from "./role.ts";
export {
	readTurns,
	SCAN_VERSION,
	type ScanState,
	startScan,
} from "./scan.ts";
export { ledgerScope } from "./scope.ts";
export { repoOf } from "./session.ts";
