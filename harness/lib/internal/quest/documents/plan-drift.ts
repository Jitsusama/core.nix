/**
 * How much of a quest's primary plan is still unchecked, read from
 * the quest's folder: the one count both the seal, which holds a
 * quest closed with work on its plan, and a session's own reading
 * (lib/mesh/own-record.ts) go by.
 *
 * What can't be read is not known, which is not the same as nothing
 * left: a plan the README names that is not there, or a README that
 * is there and says nothing that parses, may hide any number of
 * items, so each is said as not known for its reader to count as
 * open.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../../record.ts";
import { parseQuestFrontMatter } from "./frontmatter.ts";
import { checkboxItems, checkboxProgress } from "./quest-doc.ts";

/** A primary plan with items still unchecked, and its tallies. */
export interface PlanDrift {
	readonly planId: string;
	readonly done: number;
	readonly total: number;
}

/**
 * What a quest's primary plan leaves unchecked: known, with the plan
 * and its tallies where items remain, or not known, with the file
 * that could not be read, the README or the plan it names.
 */
export type PlanLeft =
	| { readonly known: true; readonly drift: PlanDrift | undefined }
	| { readonly known: false; readonly unread: "readme" | "plan" };

/** Nothing left that is known of: no plan, or every item checked. */
const NOTHING_LEFT: PlanLeft = { known: true, drift: undefined };

/**
 * What the primary plan of the quest in `questDir` leaves unchecked.
 * Nothing is left, and that is known, where the folder holds no
 * README, the README names no primary plan, the plan has no
 * checkboxes, or every one is checked. It is not known where the
 * README is there and can't be read or parsed, or where the plan it
 * names is not there or can't be read.
 */
export function primaryPlanLeftIn(questDir: string): PlanLeft {
	const read = primaryPlanIn(questDir);
	if (!read.known) return read;
	if (read.plan === undefined) return NOTHING_LEFT;
	const { done, total } = checkboxProgress(read.plan.text);
	if (total === 0 || done >= total) return NOTHING_LEFT;
	return { known: true, drift: { planId: read.plan.id, done, total } };
}

/**
 * The items of the primary plan of the quest in `questDir`, by their
 * words, those unchecked apart from those ticked: none of either
 * where it names no plan, and nothing where that is not known, as
 * {@link primaryPlanLeftIn} says it.
 */
export function primaryPlanItemsIn(
	questDir: string,
): ReturnType<typeof checkboxItems> | undefined {
	const read = primaryPlanIn(questDir);
	return read.known ? checkboxItems(read.plan?.text ?? "") : undefined;
}

/** The primary plan a quest's README names, read, or the file that could not be. */
function primaryPlanIn(
	questDir: string,
):
	| { readonly known: true; readonly plan?: { id: string; text: string } }
	| { readonly known: false; readonly unread: "readme" | "plan" } {
	let readme: string;
	try {
		readme = readFileSync(join(questDir, "README.md"), "utf8");
	} catch (error) {
		// No README names no plan; one there and unreadable may name any.
		return isRecord(error) && error.code === "ENOENT"
			? { known: true }
			: { known: false, unread: "readme" };
	}
	const said = parseQuestFrontMatter(readme);
	if (said === undefined) return { known: false, unread: "readme" };
	const planId = said.frontMatter.primaryPlanId;
	if (!planId) return { known: true };
	try {
		const text = readFileSync(join(questDir, "plans", `${planId}.md`), "utf8");
		return { known: true, plan: { id: planId, text } };
	} catch {
		// Named and not there to count: its items are not known.
		return { known: false, unread: "plan" };
	}
}

/**
 * The primary plan of the quest in `questDir` and its checkbox
 * tallies, where items are known to remain open: nothing where none
 * remain or where that is not known ({@link primaryPlanLeftIn}).
 */
export function primaryPlanDriftIn(questDir: string): PlanDrift | undefined {
	const left = primaryPlanLeftIn(questDir);
	return left.known ? left.drift : undefined;
}
