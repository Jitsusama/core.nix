/**
 * The kinds of work a session names when it hands work to a new
 * session, and the role each folds to.
 *
 * A session says a kind and never a model: the kinds and their
 * meanings stand in the starting tool's own declaration, which a
 * session reads only once it reaches for the tool, and the machine
 * the new session lands on says what the kind's role runs on there
 * (work.ts). Eight kinds are said where seven roles are resolved,
 * since a session tells research from building more surely than it
 * tells either from the role they share.
 */

import type { WorkRole } from "./work.ts";

/** Each kind and the role it folds to. */
const KIND_ROLES = {
	build: "build",
	study: "build",
	find: "find",
	lead: "lead",
	chore: "config",
	report: "report",
	list: "list",
	watch: "watch",
} as const satisfies Record<string, WorkRole>;

/** A kind of work handed over. */
export type WorkKind = keyof typeof KIND_ROLES;

/** Whether `word` is one of the kinds. */
export function isWorkKind(word: unknown): word is WorkKind {
	return typeof word === "string" && Object.hasOwn(KIND_ROLES, word);
}

/** Every kind, in the order the declaration says them. */
export const WORK_KINDS: readonly WorkKind[] =
	Object.keys(KIND_ROLES).filter(isWorkKind);

/**
 * What each kind means, as it is said to whoever names one: a session
 * starting another, and a session asked what its own work has been
 * as its summary is written (extensions/compaction-workflow/kind.ts).
 * The words are the ones both were measured with, so they change only
 * with a new measure of each.
 */
export const KINDS_MEAN =
	"build: Change code where what to change is known, write a plan for work to come, or review a change. study: Research whose findings must be right, got by experiment, measurement, audit or comparison, and written up. find: Find the cause of a fault, even where its fix follows, or answer a question about how the code works or what a running system is doing. lead: Lead other cells: put work or questions to several, weigh what they answer, and decide. chore: Make a settings or configuration change, read a screen or page for faults, or say in a few lines where things stand. report: Write up in full what was done or found for a reader who was not there, or find out from documentation or papers how something is done. list: Work through a long list of like items (files, changes, records), each the same way, unattended. watch: Wait on something that moves by itself (a job, a change's checks or review, a channel, other cells) and, when it moves, say so or take a small step already settled; where what follows is building or finding out, say that kind. Where a piece is of two kinds, say the one most of its steps are.";

/**
 * What the starting tool says of the kinds. The words are the ones a
 * trial of starts measured, so they change only with a new measure:
 * a session reading them named the kind that lands on the right model
 * in 245 starts of 276.
 */
export const KIND_SAYS = `The kind of work handed over. It chooses what the new session runs on: this machine's own table maps each kind, so name no model. ${KINDS_MEAN}`;

/** The role `kind` folds to. */
export function roleOfKind(kind: WorkKind): WorkRole {
	return KIND_ROLES[kind];
}
