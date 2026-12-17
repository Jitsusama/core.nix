/**
 * The words the spend tool's groupings are said by.
 *
 * The ledger, the run store and spend-watch each keep a hypha under
 * the column and the cut `quest`, which a query's SQL and
 * spend-watch's own command still take. The tool's `by` and its
 * headings say hypha, and a call that says the older word groups the
 * same, so a resumed session or a habit is answered and not refused.
 */

import type { CostDimension } from "../../lib/core/observability/index.ts";
import { isRecord } from "../../lib/internal/record.ts";

/** Dimensions the tool will group by, in the ledger's own vocabulary. */
export const DIMENSIONS: readonly CostDimension[] = [
	"repo",
	"quest",
	"document",
	"model",
	"day",
	"session",
	"kind",
	"thinking",
	"role",
];

/** The heading each of the ledger's groupings is answered under. */
export const HEADINGS: Readonly<Record<CostDimension, string>> = {
	repo: "Cost by repo",
	quest: "Cost by hypha",
	document: "Cost by document",
	model: "Cost by model",
	day: "Cost by day",
	session: "Cost by session",
	kind: "Cost by kind",
	thinking: "Cost by thinking level",
	role: "Cost by role",
};

/**
 * The heading of the section that follows spend by role: each role
 * with each model that answered under it, which the role's own slice
 * can't say.
 */
export const ROLE_AND_MODEL = "Cost by role and model";

/**
 * The grouping only spend-watch's bill answers: pi's ledger holds no
 * budget, so asked by budget the answer is the bill's cut alone.
 */
export const BUDGET = "budget";

/** A grouping the tool takes: the ledger's, or budget. */
export type Grouping = CostDimension | typeof BUDGET;

/** Every grouping the tool takes, as the ledger and the bill keep it. */
const KEPT: readonly Grouping[] = [...DIMENSIONS, BUDGET];

/** The one grouping said by another word than it is kept under. */
const SAID: Readonly<Record<string, string>> = { quest: "hypha" };

/** A grouping as the tool says it: the kept word where no other is said. */
export function saidGrouping(kept: string): string {
	return SAID[kept] ?? kept;
}

/** The groupings the tool's `by` offers, each as it is said. */
export const SAID_GROUPINGS: readonly string[] = KEPT.map(saidGrouping);

/**
 * The grouping a call's `by` names, said the new way or the old, as
 * the ledger keeps it; nothing where the call names none.
 */
export function groupingOf(by: string | undefined): Grouping | undefined {
	return KEPT.find((kept) => kept === by || saidGrouping(kept) === by);
}

/**
 * A call's arguments with an older `by` given the word the tool says
 * now, so the schema, which shows only the new word, takes it. A call
 * that says no older word comes back as it was.
 */
export function withGroupingSaid(args: unknown): unknown {
	if (!isRecord(args) || typeof args.by !== "string") return args;
	return { ...args, by: saidGrouping(args.by) };
}
