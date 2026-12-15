/**
 * How much of a quest's primary plan is still unchecked, read from
 * the quest's folder: the one count both the seal, which holds a
 * quest closed with work on its plan, and a session's own reading
 * (lib/mesh/own-record.ts) go by.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseQuestFrontMatter } from "./frontmatter.ts";
import { checkboxProgress } from "./quest-doc.ts";

/**
 * The primary plan of the quest in `questDir` and its checkbox
 * tallies, where items remain open. Nothing where the quest names no
 * primary plan, the README or the plan can't be read, the plan has no
 * checkboxes, or every one is checked.
 */
export function primaryPlanDriftIn(
	questDir: string,
): { planId: string; done: number; total: number } | undefined {
	let readme: string;
	try {
		readme = readFileSync(join(questDir, "README.md"), "utf8");
	} catch {
		// No README to name a plan: nothing of one is open.
		return undefined;
	}
	const planId = parseQuestFrontMatter(readme)?.frontMatter.primaryPlanId;
	if (!planId) return undefined;
	let planText: string;
	try {
		planText = readFileSync(join(questDir, "plans", `${planId}.md`), "utf8");
	} catch {
		// The plan it names is not there to count.
		return undefined;
	}
	const { done, total } = checkboxProgress(planText);
	if (total === 0 || done >= total) return undefined;
	return { planId, done, total };
}
