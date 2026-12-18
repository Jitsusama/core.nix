/**
 * The `review_offer` tool as pi sees it: its schema, its words and how
 * its call and answer read. What a call does is in `offer.ts`,
 * loaded on the tool's first call, so a session that never calls it
 * never loads it.
 */

import { StringEnum } from "@earendil-works/pi-ai";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { Type } from "@sinclair/typebox";
import { MAX_TITLE_LENGTH, TITLE_AIM } from "../../../lib/core/title/index.ts";
import { loadOnce } from "../../../lib/internal/process/single-flight.ts";
import {
	NOTICE_KIND_WORDS,
	SAID_NOTICE_KINDS,
} from "../../../lib/internal/session/notice-kind.ts";
import { sectionParameters, stackSections } from "./sections.ts";
import type { Answer } from "./shared.ts";
import { renderAnswer, renderInvocation } from "./view.ts";

const offerModule = loadOnce(() => import("./offer.ts"));
const updateModule = loadOnce(() => import("./offer-update.ts"));

/** What `review_offer` takes. */
const OFFER_PARAMETERS = Type.Object({
	// An enum rather than a union of literals: the same choices, said in
	// a third of the characters every session sends every turn.
	action: StringEnum(
		[
			"propose",
			"propose-stack",
			"edit",
			"ready",
			"unready",
			"close",
			"reopen",
			"merge",
			"reviewers",
			"rerun",
			"retarget-stack",
			"update",
		] as const,
		{
			description:
				"What to do. propose: put a branch up as a change; propose-stack: several, each on the one before. edit: its title, body or base. ready: out of draft, refused outside the person's own repositories until a council of ours is started over the range (review_ask start; start it beside the checks). unready: back to a draft. reviewers: ask people to look. close, reopen, merge. rerun: CI again. retarget-stack: after a local restack, point each change at the branch it now sits on. update: bring your own open pull's branch up from its base, as the host's own update does.",
		},
	),
	change: Type.Optional(
		Type.String({
			description:
				"The hosted change: URL, short form, or a number alone, read in the checkout repo names or the session stands in. Omit to act on the attached change.",
		}),
	),
	repo: Type.Optional(
		Type.String({
			description:
				"Checkout path, for propose; for merge, where the repo's merge gate runs; for a change named by number alone, where it is read.",
		}),
	),
	base: Type.Optional(
		Type.String({
			description:
				"For propose: what it merges into, defaulting to the repo's trunk. For edit: retarget.",
		}),
	),
	head: Type.Optional(
		Type.String({
			description:
				"For propose: the branch holding the work, defaulting to the one checked out.",
		}),
	),
	heads: Type.Optional(
		Type.Array(Type.String(), {
			description:
				"For propose-stack: the branches in dependency order, root first. Each is proposed onto the one before it, the first onto base.",
		}),
	),
	bodies: Type.Optional(
		Type.Array(Type.String(), {
			description:
				"For propose-stack: one body per branch, in the order of heads, when not given as sections. Give one for every branch, or none.",
		}),
	),
	sections: Type.Optional(
		Type.Array(Type.Object(stackSections()), {
			description:
				"For propose-stack: each branch's four sections, in the order of heads, held to the same contract as propose's. Preferred over bodies.",
		}),
	),
	title: Type.Optional(
		Type.String({
			// The length is the judge's own bound, so the limit a session reads
			// here and the one a title is refused past can't come apart.
			description: `For propose and edit: the title, in Title Case and at most ${MAX_TITLE_LENGTH} characters (aim for about ${TITLE_AIM}: a length judged by eye runs a few over), naming the value the change brings; conventional commit form ('fix(auth): ...') is refused, so never give a commit's subject. Left out on propose, it is made from the last commit's subject: a conventional type and scope taken off and the rest put in Title Case.`,
		}),
	),
	...sectionParameters(),
	body: Type.Optional(
		Type.String({
			description:
				"For propose and edit: the whole description, when not given as the four sections, which are preferred. Held to the same format.",
		}),
	),
	draft: Type.Optional(
		Type.Boolean({
			description:
				"For propose: whether it opens as a draft. Required for propose, since the backends default opposite ways. False asks people to look, so outside the person's own repositories it waits on a council of ours over the range: where none has read it, propose starts one itself in the background, as review_ask start would, and goes on; true with no reviewers needs none.",
		}),
	),
	comment: Type.Optional(
		Type.String({
			description:
				"For close: why, said on the change. For ready: one line of why its tests, comments and documents outweigh its program, said on the change as a remark only where they do: five to one and 100 lines, or past 800.",
		}),
	),
	which: Type.Optional(
		Type.String({
			description:
				"For rerun: one pipeline, as the backend names it. Omit to rerun everything on the head commit.",
		}),
	),
	method: Type.Optional(
		Type.String({
			description:
				"For merge: the strategy, in the provider's vocabulary. Omit to let the repo's own policy decide.",
		}),
	),
	expectedHead: Type.Optional(
		Type.String({
			description:
				"For merge: refuse unless the head is still this commit. The only guard against merging work nobody saw.",
		}),
	),
	person: Type.Optional(
		Type.String({
			description:
				"For merge, which is refused without it: the landing's line for the session's person, kept in the landing their launcher shows. One sentence that opens with the act they do or the thing they see, e.g. 'Type /harness to read which code a session runs' or 'The status bar keeps the branch at narrow widths'; one that opens with Merged, Landed or Nothing is refused. Leave out that it merged and whether their machine runs it yet: the merge says both. Where the change alters nothing they meet, the one word nothing, and no line is kept for them. Say only what a check supports.",
		}),
	),
	noticeKind: Type.Optional(
		StringEnum([...SAID_NOTICE_KINDS], {
			description: `For merge: which of the person's kinds of notice the landing is: ${NOTICE_KIND_WORDS}. Left out, it reads as none.`,
		}),
	),
	undo: Type.Optional(
		Type.String({
			description:
				"For merge: what undoes it, in one line, only where a revert of the merge is not the whole of it, as a migration to run back or a setting to put back. Left out, the merge works out the revert itself and keeps it with the landing.",
		}),
	),
	wrong: Type.Optional(
		Type.String({
			description:
				"For merge, which is refused without it unless handed: what is known wrong with what lands, worst first, in one line of at most 600 characters: what never ran on a real machine, what no check covers, what is left undone. Where nothing is, the one word none. The mesh's note of the landing says it to the repository's network with the commit and what undoes it, so write no landing line of your own after.",
		}),
	),
	handed: Type.Optional(
		Type.Boolean({
			description:
				"For merge: true where another merges the change, as a merge queue's keeper does once its gate passes. Nothing is merged: person, noticeKind and undo are written under its description for whoever merges it and kept here, so the person is told with your line when it lands. Hand it again after an edit that rewrites the whole description.",
		}),
	),
	reviewers: Type.Optional(
		Type.Array(Type.String(), {
			description: "For reviewers: who to ask.",
		}),
	),
	labels: Type.Optional(
		Type.Array(Type.String(), {
			description:
				"For propose and edit: labels to add; an edit keeps the others unless labelMode is set.",
		}),
	),
	labelMode: Type.Optional(
		StringEnum(["add", "set"] as const, {
			description:
				"For edit: add (the default), or set to replace the labels already there.",
		}),
	),
	unlabels: Type.Optional(
		Type.Array(Type.String(), {
			description: "For edit: labels to take off the change.",
		}),
	),
	assignees: Type.Optional(
		Type.Array(Type.String(), {
			description:
				"For propose and edit: who to assign, as the backend names people (logins on GitHub, emails on some). Added, like labels.",
		}),
	),
	unassignees: Type.Optional(
		Type.Array(Type.String(), {
			description: "For edit: who to unassign.",
		}),
	),
	clear: Type.Optional(
		Type.Array(Type.String(), {
			description: "For edit: fields to empty, e.g. body, labels, assignees.",
		}),
	),
});

/** Register the `review_offer` tool. */
export function registerOfferTool(pi: ExtensionAPI): void {
	pi.registerTool({
		name: "review_offer",
		label: "Review Offer",
		description:
			"Put work up for review and move it along: propose a change from a branch, edit it, mark it ready or draft, ask reviewers, close, reopen and merge it. Reading a change is review_see. This is how a pull request is opened on any host, also when asked to cut, raise or submit one: `gh pr create` reaches GitHub only, and elsewhere opens a change on a mirror nothing reads.",
		promptSnippet:
			"Put work up for review: propose, edit, ready, draft, reviewers, close, reopen, merge.",
		promptGuidelines: [
			"Say whether a new change is a draft. It is required, because the backends disagree about what silence means and the same call otherwise produces a live change on one and an invisible one on the other.",
			"Proposing takes the head, base, title and body from the checkout when you do not name them, and the gate names everything it took. Read that line back rather than approving past it.",
			"When an action is refused, pass on what it says to do instead rather than reporting a generic failure. The refusal names the door that is open.",
			"Never retarget, ready or draft a change that is queued to merge without saying what that costs: on a queue-backed backend it ejects the change and everything batched with it.",
		],
		parameters: OFFER_PARAMETERS,

		renderCall(args, theme, context) {
			const params = args as { action?: string; change?: string };
			return renderInvocation(
				theme,
				"review_offer",
				params.action,
				params.change,
				context?.lastComponent,
			);
		},

		renderResult(result, options, theme, context) {
			return renderAnswer(result, theme, options, context?.lastComponent);
		},

		async execute(_id, params, signal, _onUpdate, ctx): Promise<Answer> {
			const { action, ...rest } = params;
			if (action === "update") {
				const { runUpdate } = await updateModule();
				return runUpdate(pi, rest, ctx, signal);
			}
			const { runOffer } = await offerModule();
			return runOffer(pi, { ...rest, action }, ctx, signal);
		},
	});
}
