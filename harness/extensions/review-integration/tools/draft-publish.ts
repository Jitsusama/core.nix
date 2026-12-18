/**
 * Landing a `review_draft`: planning what publishing would do, then
 * publishing one draft, or every draft across a stack, behind the
 * review-publish gate, and noting where the change stood once it landed.
 *
 * Apart from `draft.ts` because it changes with the gate, the prose
 * held to before anything is sent and what is said about what landed,
 * none of which composing a draft touches.
 */

import type {
	ExtensionAPI,
	ExtensionToolContext,
} from "@earendil-works/pi-coding-agent";
import { saidMachineRefused } from "../../../lib/core/exec/machine-refused.ts";
import {
	type BoundTarget,
	createVisitLog,
	type DiffModel,
	type DraftState,
	type DraftStore,
	type OpOutcome,
	type PublishPlan,
	publishAcross,
	type ReviewDraft,
	type ReviewTarget,
	type StackPublishEntry,
} from "../../../lib/core/review/index.ts";
import { queuesMerge } from "../../../lib/core/review/posting/merge-command.ts";
import {
	keepPosted,
	type Posted,
} from "../../../lib/core/review/posting/posted.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { count } from "../../../lib/ui/count.ts";
import { reviewEngine, visitDir } from "../engine.ts";
import { confirmBatch } from "../gate.ts";
import {
	cellAddresses,
	dependenciesAsked,
	workingsComplaint,
} from "../in-his-name.ts";
import { keepingFor, keepsHome, keptSaid } from "../kept-home.ts";
import { notPosted, postedFacts, postingFor, postRefused } from "../posting.ts";
import {
	bodiesIn,
	GLYPH,
	outcomeNarration,
	planNarration,
	proseComplaint,
} from "../render.ts";
import {
	type Approving,
	approving,
	type Says,
	sayApproved,
} from "./draft-approved.ts";
import { boundHome, GOES_HOME } from "./draft-at-home.ts";
import { shownOnRow, spentBy } from "./draft-shown.ts";
import { sayPosted } from "./posted-said.ts";
import { publishTabs } from "./publish-gate.ts";
import { type Answer, hostedChange, messageOf, refuse, say } from "./shared.ts";

/**
 * Plan the draft against its target, and for `publish` send it behind
 * the gate. `head` is the commit the review read, which a publish
 * names where the change's host refuses this machine.
 */
export async function planOrPublish(
	pi: Says,
	bound: BoundTarget | undefined,
	draft: ReviewDraft,
	action: string,
	ctx: ExtensionToolContext,
	signal: AbortSignal | undefined,
	head?: string,
): Promise<Answer> {
	// Planning and publishing both need the provider's
	// capabilities, and the diff to judge anchors against.
	if (!bound) {
		return refuse(
			"Planning needs the target's provider, and this draft's target could not be found again. Name the change on this call.",
		);
	}
	// Before the plan is read or anything gated: what may not be posted
	// is not planned either, and the draft stays whole for a render.
	// A plan asks as a publish does, and tries no send, so it leaves the
	// person's word whole; only a publish refused is counted.
	const posts = action !== "plan";
	const label = hostedChange(bound)?.label ?? "this target";
	const merges = saysMerge(draft.state);
	if (merges.length > 0) {
		return posts
			? postRefused(GUARDS.reviewPublish.name, label, noMerge(merges))
			: refuse(noMerge(merges));
	}
	const posting = await postingFor(bound, ctx, { draft: draft.state }).catch(
		(error: unknown) => {
			// A host that refuses this machine says nothing of the change
			// here, so the person's own machine judges the post and sends it.
			if (saidMachineRefused(messageOf(error))) return undefined;
			throw error;
		},
	);
	if (posting === undefined) {
		return viaHome(pi, bound, draft, { posts, label, head }, ctx, signal);
	}
	if (!posting.may) {
		if (!posts) return refuse(posting.why);
		// What waits on their say is shown to them, on a row they press.
		// A node yet to answer names no row, and the call is made again.
		const shown =
			posting.row === undefined
				? undefined
				: await shownOnRow(pi, posting.row, label, draft, ctx, signal);
		return notPosted(
			GUARDS.reviewPublish.name,
			label,
			posting,
			shown ?? posting.why,
		);
	}
	// What lands is written down for the person, whatever let it go.
	// The approval is read now, since what lands leaves the draft.
	const approved = approving(
		posting,
		draft.state.verdict,
		label,
		ctx.sessionManager.getEntries(),
	);
	const went = (count: number, outcomes: readonly OpOutcome[]) => {
		const post: Posted = {
			change: label,
			landed: count,
			...postedFacts(posting),
			...landedAs(outcomes),
		};
		keepPosted(ctx.sessionManager.getSessionId(), post);
		sayPosted(pi, ctx.sessionManager.getEntries(), post);
		// A press is spent by what it let go, whatever of it landed.
		spentBy(pi, post, draft);
		// An approval past the list is said where the person reads it.
		sayApproved(pi, approved, outcomes);
	};
	return planned(bound, draft, action, ctx, signal, went);
}

/**
 * {@link planOrPublish} on a change whose host refuses this machine:
 * the plan is compiled here without the change's diff, held to the
 * same gates, and its review is sent to the person's own machine,
 * which judges whether it is posted (`draft-at-home.ts`).
 */
async function viaHome(
	pi: Says,
	bound: BoundTarget,
	draft: ReviewDraft,
	{
		posts,
		label,
		head,
	}: { posts: boolean; label: string; head: string | undefined },
	ctx: ExtensionToolContext,
	signal: AbortSignal | undefined,
): Promise<Answer> {
	const home = boundHome(
		bound,
		head,
		posts,
		signal,
		undefined,
		undefined,
		(asks) => keepsHome(keepingFor(pi, () => ctx.sessionManager, asks)),
	);
	if ("refusal" in home) return refuse(home.refusal);
	const went = (count: number, outcomes: readonly OpOutcome[]) => {
		const kept = home.kept();
		if (kept !== undefined) {
			// Kept, not posted: its job says the post as that machine makes
			// it, and nothing is said as landed before then.
			const rest = outcomes.filter(
				(entry) => !(entry.ok && entry.op.kind === "review"),
			);
			const ok = rest.every((entry) => entry.ok);
			return say(
				rest.length === 0
					? keptSaid(kept)
					: `${keptSaid(kept)}\n${outcomeNarration({ ok, outcomes: rest })}`,
				{ ok, landed: count - 1, kept: 1 },
			);
		}
		const posted = home.posted();
		if (posted === undefined) return undefined;
		const post: Posted = {
			change: label,
			landed: count,
			on: posted.on,
			author: posted.author,
			url: home.page,
			...landedAs(outcomes),
		};
		keepPosted(ctx.sessionManager.getSessionId(), post);
		sayPosted(pi, ctx.sessionManager.getEntries(), post);
		return undefined;
	};
	const answer = await planned(
		home.bound,
		draft,
		posts ? "publish" : "plan",
		ctx,
		signal,
		went,
	);
	if (posts) return answer;
	return {
		...answer,
		content: [...answer.content, { type: "text", text: GOES_HOME }],
	};
}

/** What the record keeps of a review beside its change and count. */
type Kept = Pick<Posted, "on" | "author" | "url">;

/**
 * What `outcomes` say landed, as the record keeps it: a review under
 * the verdict it was sent with; a review with none where its host
 * takes it as a comment; a remark where no review landed, as where
 * its host refused the review and took a remark sent beside it.
 */
function landedAs(
	outcomes: readonly OpOutcome[],
): Pick<Posted, "what" | "verdict"> {
	for (const { ok, op } of outcomes) {
		if (ok && op.kind === "review") {
			return { what: "review", verdict: op.verdict };
		}
		if (ok && op.kind === "comment") return { what: "review" };
	}
	return { what: "remark" };
}

/**
 * The parts of `draft` that open with the command that queues a
 * merge, where the queue reads one: its summary, which opens the
 * review's own words, and each line remark and reply, by its id.
 * None where none does.
 *
 * The queue reads its command from the first line of a review and
 * of each remark a review carries, as from a comment. A comment that
 * opens with it goes to the merge's own gate (`say.ts`); a review
 * goes unshown on the person's ask for one, on their earlier word
 * and on a listed author's change, so one that opened with the
 * command would queue a merge no gate of the merge's saw. The draft
 * is read, not the plan: a plan sends each body as written, and a
 * summary that is sent opens the review.
 */
function saysMerge(draft: DraftState): string[] {
	const parts = queuesMerge(draft.summary ?? "") ? ["summary"] : [];
	for (const item of draft.items) {
		if (item.kind !== "finding" && item.kind !== "reply") continue;
		if (!queuesMerge(item.body)) continue;
		parts.push(`${item.kind === "reply" ? "reply" : "remark"} ${item.id}`);
	}
	return parts;
}

/** Parts said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/**
 * What a publish, or a plan of one, is refused with where `parts`
 * of its review open with that command: every part at once, and how
 * each is written again, since a draft has no action that edits one.
 */
const noMerge = (parts: readonly string[]): string =>
	`A review says no merge, and this one would queue its change to merge as it posts: its ${SAID_TOGETHER.format(parts)} ${parts.length === 1 ? "opens" : "open"} with the command that queues a merge. Nothing was sent. Say the summary again with verdict, or drop the remark or reply and write it again, without the command, then publish; where the person asked for the merge, say the command alone with review_say, which on a change not their own goes on a line they typed asking for that merge, or their yes.`;

/**
 * {@link planOrPublish}, once the change may be posted on. `went` is
 * told what landed, and may answer in the place of what is said of
 * it, as for a review kept and not yet posted.
 */
async function planned(
	bound: BoundTarget,
	draft: ReviewDraft,
	action: string,
	ctx: ExtensionToolContext,
	signal: AbortSignal | undefined,
	went: (
		count: number,
		outcomes: readonly OpOutcome[],
	) => Answer | undefined | void,
): Promise<Answer> {
	const diff = await bound.diffModel().catch(() => undefined);
	const plan = draft.plan({
		capabilities: bound.capabilities,
		...(diff ? { diff } : {}),
	});

	if (action === "plan") {
		return say(planNarration(plan), {
			ok: true,
			ops: plan.ops.length,
			degraded: plan.degraded.length,
			refused: plan.refused.length,
		});
	}

	if (plan.ops.length === 0) {
		return refuse(
			"There is nothing in this draft that can be published. Plan it to see why.",
		);
	}
	// Before the gate, not after: the text about to go on
	// somebody else's change is mostly written by models, and
	// models emit emdashes and curly quotes by default.
	const prose = proseComplaint(plan);
	if (prose) return refuse(prose);
	const workings = workingsComplaint(bodiesIn(plan), cellAddresses());
	if (workings) return refuse(workings);

	const destination = `${hostedChange(bound)?.label ?? "this target"} \u00b7 ${bound.provider.id}`;
	const tabs = publishTabs(plan, destination, diff, await askedOf(bound, plan));
	const decision = await confirmBatch(
		ctx,
		"Publish This Review",
		tabs.map((tab) => tab.item),
		GUARDS.reviewPublish.name,
	);
	if (!decision.proceed) {
		return decision.redirect
			? refuse(decision.redirect)
			: say("Left in the draft. Nothing was sent.");
	}

	// A tab is a draft item, not a request: rejecting one drops what
	// it came from and the plan is compiled again without it. That is
	// what makes the gate the last chance to drop a remark, rather
	// than something you run review_draft drop for beforehand and
	// then cannot see what you dropped.
	const dropped = tabs
		.filter((_tab, at) => decision.rejected.includes(at))
		.flatMap((tab) => tab.itemIds);
	let sending = plan;
	if (dropped.length > 0) {
		for (const id of dropped) await draft.remove(id);
		sending = draft.plan({
			capabilities: bound.capabilities,
			...(diff ? { diff } : {}),
		});
		if (sending.ops.length === 0) {
			return say(
				`${GLYPH.refused} everything in the draft was dropped at the gate. Nothing was sent.`,
			);
		}
	}
	// Stopped between operations, it sends nothing more, and what
	// it did not send stays in the draft.
	const outcome = await draft.publish(
		sending,
		bound.provider,
		signal ? { signal } : {},
	);
	// Record where the change stood, so coming back to it later can say
	// whether it has moved. Recorded after publishing rather than
	// before: a review that failed to land is not a review of anything,
	// and claiming otherwise would mark work as seen that nobody said.
	if (outcome.ok) await noteVisit(bound);
	const landed = outcome.outcomes.filter((entry) => entry.ok).length;
	return (
		went(landed, outcome.outcomes) ??
		say(outcomeNarration(outcome), { ok: outcome.ok, landed })
	);
}

/**
 * The gate's question about changes the description names and the
 * review never mentions, or nothing.
 *
 * Quietly: a description that can't be read leaves the question unasked,
 * never the review unsent.
 */
async function askedOf(
	bound: BoundTarget,
	plan: PublishPlan,
): Promise<string | undefined> {
	const proposal = await bound.proposal().catch(() => null);
	if (!proposal) return undefined;
	return dependenciesAsked(
		proposal.body,
		bodiesIn(plan),
		hostedChange(bound)?.label,
	);
}

/**
 * Record that a review of this change landed, and where it stood.
 *
 * Quietly. A failure here loses a convenience and must not cost a review that
 * has already been posted: the remarks are on the change either way, and
 * throwing now would report a publish that worked as one that did not.
 */
async function noteVisit(bound: BoundTarget): Promise<void> {
	try {
		const change = hostedChange(bound);
		if (change === undefined) return;
		const proposal = await bound.proposal();
		if (!proposal) return;
		createVisitLog(visitDir()).record(change, {
			at: new Date().toISOString(),
			...(proposal.headCommit === undefined
				? {}
				: { commit: proposal.headCommit }),
		});
	} catch {
		// Nothing to do about it and nothing worth interrupting for. The next
		// visit simply reads as the first one.
	}
}

/**
 * Publish every draft in the stack, in the order the stack applies.
 *
 * A draft is about one change, so a review of a stack is several
 * drafts, and publishing them one at a time by hand loses the only
 * thing worth knowing afterwards: which changes now carry a review.
 *
 * Only changes that actually have a draft are published. A stack of
 * six where two drew remarks should send two reviews, not four empty
 * ones, and an empty review posted to a change nobody had anything to
 * say about is noise on somebody else's notifications.
 */
export async function publishStack(
	pi: ExtensionAPI,
	bound: BoundTarget,
	store: DraftStore,
	ctx: ExtensionToolContext,
	signal: AbortSignal | undefined,
): Promise<Answer> {
	const stack = await bound.stack();
	if (!stack) {
		return refuse(
			`The ${bound.provider.id} provider does not read stacks, so there is no stack to publish across. Publish this one change with publish.`,
		);
	}

	const { engine } = await reviewEngine(pi);
	const entries: StackPublishEntry[] = [];
	const skipped: string[] = [];
	// Kept so the gate can show each remark against the code it points at,
	// using the diff already fetched to plan with rather than a second one.
	const diffs = new Map<string, DiffModel | undefined>();
	// What each change's review goes on, for the record of what landed.
	const on = new Map<string, Kept>();
	// Each approval past the list, said as its review lands.
	const approved = new Map<string, Approving>();

	for (const node of stack.nodes) {
		if (node.change === undefined) continue;
		const change = node.change.ref;
		const target: ReviewTarget = { kind: "change", change };

		const held = await store.forTarget(target);
		if (held.length === 0) {
			skipped.push(node.ref);
			continue;
		}

		const one = await engine.openDraft(target);
		const at = await engine.bound(change);
		const diff = await at.diffModel().catch(() => undefined);
		const plan = one.plan({
			capabilities: at.capabilities,
			...(diff ? { diff } : {}),
		});
		if (plan.ops.length === 0) {
			skipped.push(node.ref);
			continue;
		}
		const merges = saysMerge(one.state);
		if (merges.length > 0) {
			return postRefused(
				GUARDS.reviewPublish.name,
				change.label,
				`${node.ref}: ${noMerge(merges)}`,
			);
		}
		// Asked of each change with something to send, before any is
		// gated or sent: a stack's changes can be by different authors.
		const posting = await postingFor(at, ctx, { draft: one.state });
		if (!posting.may) {
			const shown =
				posting.row === undefined
					? undefined
					: await shownOnRow(pi, posting.row, change.label, one, ctx, signal);
			// A node yet to answer refused nothing, so the whole publish is
			// made again and no change is sent apart.
			const apart = posting.again
				? ""
				: " Publish the stack's other changes one at a time.";
			return notPosted(
				GUARDS.reviewPublish.name,
				change.label,
				posting,
				`${node.ref}: ${shown ?? posting.why}${apart}`,
			);
		}
		on.set(node.ref, postedFacts(posting));
		const approval = approving(
			posting,
			one.state.verdict,
			change.label,
			ctx.sessionManager.getEntries(),
		);
		if (approval) approved.set(node.ref, approval);
		// Handed over with its plan, so what lands leaves the draft and
		// publishing the stack again sends only what is left.
		entries.push({ ref: node.ref, change, plan, draft: one });
		diffs.set(node.ref, diff);
	}

	if (entries.length === 0) {
		return refuse(
			"No change in this stack has a draft with anything publishable in it. Plan one to see why.",
		);
	}

	// Every change, before any of them. Publishing across a stack is
	// sequential and keeps what landed, so letting the first two
	// through and refusing the third would leave a review half sent
	// over a habit that is the same in all three.
	const addresses = cellAddresses();
	for (const entry of entries) {
		const prose = proseComplaint(entry.plan);
		if (prose) return refuse(`${entry.ref}: ${prose}`);
		const workings = workingsComplaint(bodiesIn(entry.plan), addresses);
		if (workings) return refuse(`${entry.ref}: ${workings}`);
	}

	// Grouped by change: every tab is prefixed with the ref it belongs to,
	// so a stack of three reviews reads as three groups rather than one
	// undifferentiated run of remarks.
	const grouped = entries.flatMap((entry) =>
		publishTabs(
			entry.plan,
			`${entry.change.label} \u00b7 ${bound.provider.id}`,
			diffs.get(entry.ref),
		).map((tab) => ({
			ref: entry.ref,
			tab: {
				...tab,
				item: { ...tab.item, label: `${entry.ref} ${tab.item.label}` },
			},
		})),
	);

	const decision = await confirmBatch(
		ctx,
		`Publish ${count(entries.length, "Review", "Reviews")} Across This Stack`,
		grouped.map((one) => one.tab.item),
		GUARDS.reviewPublish.name,
	);
	if (!decision.proceed) {
		return decision.redirect
			? refuse(decision.redirect)
			: say("Left in the drafts. Nothing was sent.");
	}

	// Rejecting a change's Plan tab drops that whole change from the run.
	// Rejecting one of its other tabs is not honoured here, since the plans
	// were compiled against drafts this function does not hold open.
	const dropped = new Set(
		grouped
			.filter((one, at) => one.tab.summary && decision.rejected.includes(at))
			.map((one) => one.ref),
	);
	const sending = entries.filter((entry) => !dropped.has(entry.ref));
	if (sending.length === 0) {
		return say("Every change was dropped at the gate. Nothing was sent.");
	}

	return sendAcross(bound, ctx, signal, { on, approved, pi }, sending, skipped);
}

/** {@link publishStack}, once the gate let `sending` through. */
async function sendAcross(
	bound: BoundTarget,
	ctx: ExtensionToolContext,
	signal: AbortSignal | undefined,
	{
		on,
		approved,
		pi,
	}: {
		on: ReadonlyMap<string, Kept>;
		approved: ReadonlyMap<string, Approving>;
		pi: Says;
	},
	sending: readonly StackPublishEntry[],
	skipped: readonly string[],
): Promise<Answer> {
	const outcome = await publishAcross(
		sending,
		bound.provider,
		signal ? { signal } : {},
	);
	// The time the last approval was named by, so the next takes a later.
	let said = 0;
	return say(
		[
			...outcome.changes.flatMap((one) => {
				const landed = one.outcome.outcomes.filter((entry) => entry.ok).length;
				const sent = sending.find((entry) => entry.ref === one.ref);
				const post: Posted = {
					change: sent?.change.label ?? one.ref,
					landed,
					...(on.get(one.ref) ?? { on: { by: "list" } }),
					...landedAs(one.outcome.outcomes),
				};
				keepPosted(ctx.sessionManager.getSessionId(), post);
				sayPosted(pi, ctx.sessionManager.getEntries(), post);
				if (sent?.draft) spentBy(pi, post, sent.draft);
				said = sayApproved(
					pi,
					approved.get(one.ref),
					one.outcome.outcomes,
					said,
				);
				return [`${one.ref}: ${outcomeNarration(one.outcome)}`];
			}),
			...(skipped.length === 0
				? []
				: [
						`\nNothing to say about ${skipped.join(", ")}, so nothing was sent there.`,
					]),
			...(outcome.remaining.length === 0
				? []
				: [
						`\nStill unsent: ${outcome.remaining.join(", ")}. Publishing again sends only those, since what landed is kept out of the drafts.`,
					]),
		].join("\n"),
		{
			ok: outcome.ok,
			landed: outcome.landed,
			remaining: outcome.remaining,
			skipped,
		},
	);
}
