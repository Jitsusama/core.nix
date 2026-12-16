/**
 * `review_offer merge`: landing a change behind its head guard and the
 * repo's own gate, saying enqueued apart from merged, and letting go of
 * a change once it has landed.
 *
 * Apart from `offer.ts` because merging changes with the guards a merge
 * must pass and what landing means for the session, which no other
 * action shares.
 */

import type { EventBus, ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	FAULT_ROAD_WITHIN,
	faultRoadCommand,
	hostRefused,
} from "../../../lib/core/github-cli/index.ts";
import type { BoundTarget, Change } from "../../../lib/core/review/index.ts";
import { ownerRepoFromKey } from "../../../lib/core/review/index.ts";
import {
	type BranchEnding,
	endMergedBranch,
	type MergedChange,
} from "../../../lib/core/work/merged-ending.ts";
import { loadPackageConfig } from "../../../lib/internal/config/loader.ts";
import { coAuthorTrailer } from "../../../lib/internal/guardian/commit-trailer.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { areasOf } from "../../../lib/internal/session/changed-areas.ts";
import { sayDid } from "../../../lib/internal/session/events.ts";
import {
	saysNothing,
	statusOpening,
} from "../../../lib/internal/session/landing-line.ts";
import { undoOf } from "../../../lib/internal/session/landing-undo.ts";
import { sayLanded } from "../../../lib/internal/session/landings.ts";
import { sayMergeFaulted } from "../../../lib/internal/session/merge-faults.ts";
import {
	ownChangesBeside,
	proposedOnThisMachine,
} from "../../../lib/mesh/looks/own-changes.ts";
import { repositoryOf } from "../../../lib/mesh/looks/own-landed.ts";
import { runsYetSaid } from "../../../lib/mesh/looks/runs-yet.ts";
import { changedPaths } from "../changed-paths.ts";
import { branchEndExec } from "../commands.ts";
import { REVIEW_SLUG } from "../config.ts";
import { attachments } from "../engine.ts";
import {
	baseTip,
	type Gate,
	gateFor,
	gateMethodRefusal,
	gateRefusal,
	missingCheckout,
	type RunGate,
} from "../merge-gate.ts";
import { forgetQueued, noteQueued } from "../queued.ts";
import { GLYPH } from "../render.ts";
import {
	fencedFromRepoGate,
	type RepoGate,
	repoGate,
	unearnedStatus,
} from "../repo-gate.ts";
import type { AwaitingAsk } from "../runs-yet.ts";
import { cautioned, confirmWrite } from "./offer-gates.ts";
import { handOver } from "./offer-handed.ts";
import type { OfferParams } from "./offer-request.ts";
import {
	type Answer,
	declined,
	type hostedChange,
	messageOf,
	refuse,
	say,
} from "./shared.ts";

/** The shortest prefix of a head taken as an expectation, as git abbreviates. */
const SHORTEST_HEAD_PREFIX = 7;

/**
 * The head to hand the backend as the merge guard, or why this merge
 * should not happen.
 *
 * A refusal says both heads, because the useful fact is which one the
 * change is at and that is what the backend's own refusal leaves out. A
 * prefix is accepted, so the short form a commit prints is a valid
 * expectation rather than a guaranteed mismatch, but it has to be a prefix
 * of the real head and not merely look like one, and the full head it
 * matched is what travels on.
 *
 * The head is undefined when nothing was expected, and the expectation as
 * given when the provider does not report where the head is, in which case
 * the guard still travels to the backend and this adds nothing.
 */
async function headGuard(
	bound: BoundTarget,
	label: string,
	expected: string | undefined,
): Promise<{ refusal: string } | { head: string | undefined }> {
	if (!expected) return { head: undefined };
	if (expected.length < SHORTEST_HEAD_PREFIX) {
		return {
			refusal: `expectedHead ${expected} is too short to guard anything: give at least ${SHORTEST_HEAD_PREFIX} characters of the head, or all of it.`,
		};
	}
	const at = (await bound.proposal())?.headCommit;
	// A prefix is how people read a commit, so one that matches is taken,
	// and the head it matched is what goes to the backend: GitHub refuses
	// anything but the whole sha, and 23 merges failed on that alone.
	if (!at) return { head: expected };
	if (at === expected || at.startsWith(expected)) return { head: at };
	return {
		refusal: [
			`${label} is at ${at}, not ${expected}, so it was not merged.`,
			"That is the head guard doing its job, and it does not mean somebody pushed:",
			"an expectation typed from memory or completed from a short prefix fails the",
			"same way. Read the head, then merge with what it says.",
		].join("\n"),
	};
}

/**
 * Say on the bus that a change landed, so the mesh keeps it in this
 * session's presence for an orchestrator to read rather than be told
 * (lib/internal/session/landings.ts). Named as `repo#number`, without
 * the owner, as people write it, so its web page goes beside it for the
 * launcher to open; `carried` is the line the merge was asked to carry
 * for the person and the kind of notice it said the landing is,
 * and `commit` the one it landed as, on the branch `onto`, by which the
 * launcher tells when a switch has brought it to the machine. What
 * undoes it goes with it, and is answered for the merge to say too:
 * the session's own words where it gave some, else what the commit
 * and how the host made it work out to (landing-undo.ts). The read
 * back runs once, straight after the merge: a host that answers it late
 * or not at all leaves the landing without the commit it would have
 * offered, and the launcher draws no line for it. `areas` are the
 * areas its diff touched, by which the mesh says what its quest works
 * on, read beside the read back and waited on for a bounded time
 * (changed-paths.ts): a diff that can't be read in that time leaves the
 * landing without them rather than holding up the merge's answer.
 */
async function sayMerged(
	bus: EventBus,
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	carried: Pick<OfferParams, "person" | "noticeKind" | "undo">,
	made: { commit?: string; how?: "merge" | "squash" | "rebase" },
	readBack: Promise<Change | null>,
): Promise<string | undefined> {
	const { person, noticeKind } = carried;
	const { commit, how } = made;
	const pathsRead = changedPaths(bound);
	const read = await readBack;
	const areas = areasOf(await pathsRead);
	const ref = change.label.slice(change.label.lastIndexOf("/") + 1);
	// The merge's own answer first; a host that didn't give one may say
	// it on the change read back.
	const landedAs = commit?.trim() || read?.mergeCommit;
	const undo =
		carried.undo?.trim() || undoOf({ commit: landedAs, onto: read?.base, how });
	sayDid(bus, {
		kind: "merge",
		where: change.repo.key,
		title: read?.title ?? change.label,
	});
	sayLanded(bus, {
		ref,
		what: read?.title ?? `${change.label} merged`,
		...(read?.url ? { url: read.url } : {}),
		...(person ? { person } : {}),
		...(noticeKind ? { noticeKind } : {}),
		undo,
		...(landedAs ? { commit: landedAs } : {}),
		...(read?.base ? { onto: read.base } : {}),
		...(areas.length > 0 ? { areas } : {}),
	});
	return undo;
}

/**
 * The line that passes, which each refusal of a merge's line ends on:
 * what it opens with, what it leaves to the merge, and the one word
 * for a change that alters nothing the person meets
 * (lib/internal/session/landing-line.ts).
 */
export const LINE_THAT_PASSES =
	"Call merge again with person as one sentence that opens with the act they do or the thing they see, as 'Type /harness to read which code a session runs' or 'The status bar keeps the branch at narrow widths'. Leave out that it merged and whether their machine runs it yet: the merge says both. Where the change alters nothing they meet, give person as the one word nothing, and no line is kept for them.";

/**
 * What a merge that gives no line for the person is refused with. A
 * session merges what it can undo without asking (Joel, 8 December,
 * to one holding a merge for his word: "stop blocking on me"), so
 * whether he is told after can't rest on the session remembering to:
 * a merge he never hears of is the one that would make him take that
 * back. Every merge is held to it, his own asks included, so the rule
 * has no edge to argue, and a change that alters nothing he meets
 * says so in one word.
 */
export const MERGE_NEEDS_PERSON = `A merge says what changes for the person, kept with the landing so they are told after. Nothing was merged. ${LINE_THAT_PASSES}`;

/**
 * What a merge whose line opens with the status word `word` is
 * refused with: the person reads the line in a list of what landed,
 * so it tells them first what the list already has.
 */
export function lineOpensOnStatus(word: string): string {
	return `A landing's line opens with what the person sees or does, and this one opens with '${word}', which its place among what landed already says. Nothing was merged. ${LINE_THAT_PASSES}`;
}

/**
 * Why a merge's line for the person is refused, or nothing where it
 * passes: none given, or one that opens with a status word.
 */
function lineRefusal(params: OfferParams): string | undefined {
	const line = params.person?.trim();
	if (!line) return MERGE_NEEDS_PERSON;
	const word = statusOpening(line);
	return word === undefined ? undefined : lineOpensOnStatus(word);
}

/**
 * What the merge's answer says beside the line it kept: whether the
 * person's machine runs the change yet, asked of `awaiting` once the
 * change has merged, for the reply that ends the run to tell. For a
 * merge that said the change alters nothing they meet, that no line
 * is kept; and nothing where no ask is wired.
 */
async function lineSaid(
	params: OfferParams,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	read: Change | null,
	awaiting: AwaitingAsk | undefined,
): Promise<string> {
	if (saysNothing(params.person)) {
		return " No line is kept for the person, since the change alters nothing they meet.";
	}
	if (!awaiting) return "";
	const repo = change.label.slice(0, change.label.lastIndexOf("#"));
	const said = runsYetSaid(
		repo,
		await awaiting({
			repository: read?.url ? repositoryOf(read.url) : "",
			trunk: read?.base ?? "",
		}),
	);
	return ` Whether their machine runs it yet, to tell them beside anything they could type or press: ${said}`;
}

/**
 * What the merge's answer says of undoing it, for the reply that ends
 * the run to tell the person: the line kept with the landing, or that
 * none could be worked out and the reply must say it.
 */
function undoSaid(undo: string | undefined): string {
	return undo
		? ` What undoes it, to tell the person with what changed: ${undo}.`
		: " What undoes it couldn't be worked out, since its host named no commit: work it out from the landed commit and say it in the reply that ends the run.";
}

/**
 * The merged change read back once, for the landing said of it and for
 * the ending of its branch: nothing where it can't be read now, since
 * it landed all the same.
 */
async function readAgain(bound: BoundTarget): Promise<Change | null> {
	try {
		return await bound.proposal();
	} catch {
		// A change that can't be read now still landed; it is named alone.
		return null;
	}
}

/**
 * End the branch the merged change proposed, on origin and in
 * `checkout` (lib/core/work/merged-ending.ts), or nothing where its
 * provider doesn't say a merged branch is the merge's to end, or the
 * change couldn't be read back to name it. It goes only for a change
 * this machine's record says a tool here proposed, with no open change
 * based on it or proposing it too, asked of the forge both ways; a
 * forge that can't be asked leaves it. The record is the one kept as a
 * change is proposed (lib/mesh/looks/own-changes.ts), so a session
 * with nothing keeping it ends no branch, and says so.
 */
async function endBranchOf(
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	read: Change | null,
	checkout: string | undefined,
): Promise<BranchEnding | undefined> {
	if (bound.capabilities.authoring?.endsMergedBranch !== true) return undefined;
	if (!read?.head) {
		// Not silence, which is for a host that ends no branch: this one
		// stays, and the line is what sends its reader back for it.
		return {
			remote: false,
			local: false,
			said: "Its branch stays, since the change couldn't be read again to name it.",
		};
	}
	return await endMergedBranch(
		branchEndExec,
		checkout,
		endedChange(bound, change, read),
	);
}

/**
 * A change whose work has ended, merged or closed, as the act that
 * ended it knows it, read back as `read`: its branch, the head it
 * ended at, and what its forge is asked of what still stands on the
 * branch and of whether it is kept beyond this change.
 */
export function endedChange(
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	read: Change,
): MergedChange {
	const branch = read.head;
	const changes = bound.provider.changes;
	return {
		branch,
		head: read.headCommit,
		base: read.base,
		repo: change.repo.key.slice(change.repo.key.indexOf(":") + 1),
		proposedHere:
			!!read.url &&
			proposedOnThisMachine(ownChangesBeside(stateDir("looks")), read.url),
		holding: async () => {
			if (!changes?.list) return undefined;
			try {
				const [based, proposing] = await Promise.all([
					changes.list(change.repo, { state: "open", base: branch }),
					changes.list(change.repo, { state: "open", head: branch }),
				]);
				return based.length + proposing.length;
			} catch {
				// Unread, so the branch stays: a change may stand on it.
				return undefined;
			}
		},
		kept: async () => {
			if (!changes?.list) return undefined;
			try {
				// One based on it is enough; of two proposing it, one is this.
				const [based, proposed] = await Promise.all([
					changes.list(change.repo, {
						state: "merged",
						base: branch,
						limit: 1,
					}),
					changes.list(change.repo, {
						state: "merged",
						head: branch,
						limit: 2,
					}),
				]);
				return (
					based.length > 0 || proposed.some((other) => other.url !== read.url)
				);
			} catch {
				// Unread, so the branch stays: it may be one that is kept.
				return undefined;
			}
		},
	};
}

/**
 * The package config's `review` section, or why the config couldn't be
 * read: a file that doesn't parse is not one naming no gate, or a stray
 * comma would turn every repo's gate off without a word. Nor is one
 * that holds the section at its root, beside `sections` rather than in
 * it, where the loader drops it: a gate written there would never run.
 * With the section comes the file it was read from, for a refusal of
 * its shape to name.
 */
export async function reviewSection(): Promise<{
	review?: unknown;
	path?: string;
	unread?: string;
}> {
	const loaded = await loadPackageConfig();
	if (!loaded.ok) return { unread: loaded.error };
	if (loaded.strays?.includes(REVIEW_SLUG)) {
		return {
			unread: `The package config at ${loaded.path} holds "${REVIEW_SLUG}" at its root, where nothing reads it: a section is read from under "sections".`,
		};
	}
	return { review: loaded.config.sections[REVIEW_SLUG], path: loaded.path };
}

/**
 * What a merge asks of the repo's own gate: its config, or why that
 * couldn't be read, and where and how to run it.
 */
export interface MergeGating {
	readonly review?: unknown;
	/** The file `review` was read from, named where its shape is refused. */
	readonly path?: string;
	readonly unread?: string;
	readonly cwd: string;
	readonly run: RunGate;
	/**
	 * The sandbox this session's commands run in, where they do: a gate
	 * the repository names is then neither read nor run (repo-gate.ts).
	 */
	readonly sandbox?: string;
}

/**
 * Why the repo's gate refuses this merge, or the head it let through;
 * or, when neither this machine's config (merge-gate.ts) nor the
 * repository itself (repo-gate.ts) names a gate, that none is named
 * and why the repository's couldn't be read, so the merge can say no
 * gate read it. The machine's entry is read first, so a machine may
 * name another gate than the repository's. The gate is handed
 * the head as the backend reports it, always the full sha, and a backend
 * that reports none can't be gated. Once it passes, the head and where
 * the base is on origin are read again, so a push or another merge
 * landing while the gate ran is refused here whether or not the backend
 * keeps the guard. A push during the confirmation that follows is left to
 * the backend's guard, which the head is handed to; the base, which no
 * backend guards, is handed back to be read once more after it. A gate
 * whose base is queued has its head read again alone, as `queuedGate`
 * says, and hands back no base.
 */
async function gated(
	gating: MergeGating | undefined,
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	expectedHead: string | undefined,
	method: string | undefined,
): Promise<
	| { refused: string }
	| {
			passed?: string;
			base?: { name: string; at: string };
			unnamed?: string;
			ran?: Gate;
	  }
> {
	if (!gating) return {};
	if (gating.unread !== undefined) {
		return {
			refused: `${gating.unread.replace(/\.$/, "")}. So whether ${change.repo.key} names a merge gate can't be known, and nothing was merged; mend the file, then merge again.`,
		};
	}
	const here = gateFor(gating.review, change.repo.key);
	if (here.kind === "malformed") {
		// A refusal with no file named leaves a session nobody watches
		// with nothing to mend, and every merge on the machine stopped.
		const where =
			gating.path === undefined
				? ""
				: ` It is read from sections.${REVIEW_SLUG} in ${gating.path}: mend it there, then merge again.`;
		return { refused: `${here.problem}${where} Not merged.` };
	}
	// Read here whether or not an expectation was given: one the backend
	// couldn't check is a typed prefix, and a head nothing can read again
	// after the gate would refuse only once the gate had spent its time.
	const read = await bound.proposal();
	const head = read?.headCommit;
	const base = read?.base ?? "";
	const fromRepo = async (): Promise<RepoGate> =>
		gating.sandbox === undefined
			? repoGate(change.repo.key, base, gating.cwd, gating.run)
			: { kind: "none", why: fencedFromRepoGate(gating.sandbox) };
	const gate = here.kind === "gate" ? here : await fromRepo();
	if (gate.kind === "none") return { unnamed: gate.why };
	if (gate.kind === "malformed") {
		return { refused: `${gate.problem} Not merged.` };
	}
	const unreadable = gateMethodRefusal(method, change.repo.key);
	if (unreadable !== undefined) return { refused: unreadable };
	if (!head) {
		return {
			refused: `${change.repo.key} has a merge gate, \`${gate.command}\`, but ${bound.provider.id} doesn't report the head of ${change.label}, so no gate can be held to one. Not merged.`,
		};
	}
	if (expectedHead !== undefined && !head.startsWith(expectedHead)) {
		return {
			refused: `${change.label} moved to ${head.slice(0, 12)} before its merge gate ran, not ${expectedHead.slice(0, 12)}. Not merged; read the head, then merge with what it says.`,
		};
	}
	const missing = await missingCheckout(gate, gating.cwd);
	if (missing !== undefined) return { refused: missing };
	if (gate.queued) {
		return await queuedGate(gate, head, base, bound, change, gating, method);
	}
	const before = await baseTip(base, gating.cwd, gating.run);
	if ("unread" in before) {
		return {
			refused: `Where ${change.label}'s base is on origin couldn't be read in ${gating.cwd} (${before.unread}), so a merge landing while the gate ran couldn't be told. Not merged; ${before.fix}.`,
		};
	}
	const refused = await gateRefusal(gate, head, gating.cwd, gating.run, method);
	if (refused !== undefined) return { refused };
	const moved = await headMovedWhileGated(head, bound, change);
	if (moved !== undefined) return { refused: moved };
	const passed = `The merge gate passed ${head.slice(0, 12)}`;
	const after = await baseTip(base, gating.cwd, gating.run);
	if ("unread" in after) {
		return {
			refused: `${passed}, but where ${change.label}'s base is on origin couldn't be read again (${after.unread}), so a merge landing while it ran couldn't be ruled out. Not merged; ${after.fix}.`,
		};
	}
	if (after.at !== before.at) {
		return {
			refused: `${base} moved on origin from ${before.at.slice(0, 12)} to ${after.at.slice(0, 12)} while the merge gate read ${head.slice(0, 12)}, so what would merge onto it is a pair nothing built. Not merged; rebase onto it and merge again.`,
		};
	}
	return { passed: head, base: { name: base, at: after.at }, ran: gate };
}

/**
 * A gate on a forge whose queue lands the change on main's newest tip:
 * the head is held to what the gate read, as every gate's is, but the
 * base is neither read nor handed on to be read after approval, since
 * the queue, not this merge, chooses what the change lands on. A change
 * that names no base is still refused, as an unqueued gate refuses it.
 */
async function queuedGate(
	gate: Gate,
	head: string,
	base: string,
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	gating: MergeGating,
	method: string | undefined,
): Promise<{ refused: string } | { passed: string; ran: Gate }> {
	if (base === "") {
		return {
			refused: `${change.label} names no base, so the queue it would join can't be told. Not merged; a gated merge needs the base it lands on.`,
		};
	}
	const refused = await gateRefusal(gate, head, gating.cwd, gating.run, method);
	if (refused !== undefined) return { refused };
	const moved = await headMovedWhileGated(head, bound, change);
	return moved === undefined ? { passed: head, ran: gate } : { refused: moved };
}

/**
 * Why the change's head, read again once its gate passed, is not the
 * one the gate read, or nothing when it still is.
 */
async function headMovedWhileGated(
	head: string,
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
): Promise<string | undefined> {
	const passed = `The merge gate passed ${head.slice(0, 12)}`;
	let now: string | undefined;
	try {
		now = (await bound.proposal())?.headCommit;
	} catch (error) {
		return `${passed}, but reading the head of ${change.label} again failed: ${error instanceof Error ? error.message : String(error)}. Not merged; merge again once it can be read.`;
	}
	if (!now) {
		return `${passed}, but the head of ${change.label} couldn't be read again afterwards to show nothing landed while it ran. Not merged.`;
	}
	if (now !== head) {
		return `${change.label} moved to ${now.slice(0, 12)} while its merge gate read ${head.slice(0, 12)}, so what would merge is not what the gate passed. Not merged; merge again to gate the new head.`;
	}
	return undefined;
}

/**
 * Why a merge the person approved is refused now, or nothing: the base
 * is read once more, since a merge landing while they were asked would
 * put a pair nothing built onto it, and no backend guards the base.
 */
async function baseMovedWhileAsked(
	gating: MergeGating | undefined,
	base: { name: string; at: string } | undefined,
	change: NonNullable<ReturnType<typeof hostedChange>>,
): Promise<string | undefined> {
	if (!gating || !base) return undefined;
	const now = await baseTip(base.name, gating.cwd, gating.run);
	if ("unread" in now) {
		return `Where ${change.label}'s base is on origin couldn't be read again after the merge was approved (${now.unread}), so a merge landing meanwhile couldn't be ruled out. Not merged; ${now.fix}.`;
	}
	if (now.at === base.at) return undefined;
	return `${base.name} moved on origin from ${base.at.slice(0, 12)} to ${now.at.slice(0, 12)} while the merge was being approved, so what would merge onto it is a pair nothing built. Not merged; rebase onto it and merge again.`;
}

/**
 * What a merge that failed as the host was asked for it is thrown
 * as: `error` itself where the host refused it, a merge queue's no
 * among them, which a merge typed in the shell would be refused
 * too, or where the shell's rule
 * couldn't hold a merge to what this one passed. Otherwise the fault
 * is said on `bus`, which lets this session type that one merge in
 * the shell (lib/internal/session/merge-faults.ts), and the error
 * says the command. By here the head, the line for the person, the
 * repository's gate and the person's own say have all passed, and
 * the shell's merge is held to the same head. It is held to no base:
 * what it skips is a move of the base between the fault and the
 * typed merge, which this tool refuses, so the road closes
 * FAULT_ROAD_MS after the fault.
 */
function faulted(
	error: unknown,
	bus: EventBus | undefined,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	head: string | undefined,
	method: string | undefined,
): unknown {
	const said = messageOf(error);
	const pull = ownerRepoFromKey(change.repo.key);
	const number = Number(change.id);
	if (!bus || !pull || !head || hostRefused(said)) return error;
	const fault = { ...pull, number, head };
	if (!sayMergeFaulted(bus, fault)) return error;
	return new Error(
		`${said} Not merged: the merge failed in the tool, a fault and not a refusal, after its head, its line for the person and the repository's gate had passed. It goes through in the shell once, ${FAULT_ROAD_WITHIN}, typed exactly so and alone: ${faultRoadCommand(fault, method)} The person is then told of it as a merge that told them nothing, so say in the reply that ends the run what it changes for them and that you revert it at their word.`,
	);
}

/** Land the change. */
export async function merge(
	ctx: Parameters<Parameters<ExtensionAPI["registerTool"]>[0]["execute"]>[4],
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	authoring: NonNullable<BoundTarget["provider"]["authoring"]>,
	params: OfferParams,
	bus?: EventBus,
	gating?: MergeGating,
	awaiting?: AwaitingAsk,
): Promise<Answer> {
	// Checked here, before the gate, rather than left to the backend. Two
	// reasons. The backend that has this guard answers "Head branch was
	// modified", which names a cause that is false whenever the expectation
	// was stale or mistyped rather than the branch having moved, and it sends
	// the reader hunting a push nobody made. And not every backend enforces
	// it at all, so a guard the caller asked for would otherwise be silently
	// optional. The head this change is at is already in hand.
	const guard = await headGuard(bound, change.label, params.expectedHead);
	if ("refusal" in guard) return refuse(guard.refusal);
	// Before anything merges, so no landing is ever said without it:
	// nothing merges unless the person can be told what changed for
	// them, and so nothing reaches their important without it either.
	// The line is held to how it opens here too, where it can still be
	// said again.
	const unkept = lineRefusal(params);
	if (unkept !== undefined) return refuse(unkept);
	// Another merges it: the line is left for them, and no gate of a
	// merge is run for a merge this doesn't make.
	if (params.handed) return handOver(ctx, bound, change, authoring, params);
	// A blank method asks for none, the same to the gate, the person and
	// the backend, rather than reading as asked to one and not the other.
	const method = params.method?.trim() || undefined;
	// The repo's own say comes before the person is asked, so a head its
	// gate refuses never reaches a confirmation.
	const said = await gated(gating, bound, change, guard.head, method);
	if ("refused" in said) return refuse(said.refused);
	const expectedHead = guard.head ?? said.passed;
	// A repo no gate is named for merged with a gated merge's own words,
	// so a machine laid without the entry let every merge through unread
	// and said nothing of it. It is said on top of what the person is
	// asked, who can still stop it, and in the answer, which is all a
	// session with nobody watching reads.
	const noGate =
		gating !== undefined && said.unnamed !== undefined
			? `No merge gate is named for ${change.repo.key} in this machine's config, and none was read from the repository (${said.unnamed}), so none ran.`
			: undefined;
	const noGateSaid = noGate ? ` ${noGate}` : "";
	const ungated = noGate ? { mergeGate: "none" } : {};

	const decision = await confirmWrite(
		ctx,
		`Merge ${change.label}`,
		cautioned(
			[
				`${GLYPH.target} ${change.label}`,
				method ? `   ${method}` : "   the repo's own merge policy",
				expectedHead
					? `   only if the head is still ${expectedHead}`
					: `   ${GLYPH.refused} unguarded: this merges whatever the head is now, including work pushed since you last looked`,
			].join("\n"),
			noGate,
		),
	);
	if (!decision.approved) return declined(decision, "Not merged.");
	const moved = await baseMovedWhileAsked(
		gating,
		"base" in said ? said.base : undefined,
		change,
	);
	if (moved !== undefined) return refuse(moved);

	// Every commit an agent writes names the model and pi, the merge's
	// own included (Joel, 2 December).
	const outcome = await authoring
		.merge(change, {
			...(method === undefined ? {} : { method }),
			...(expectedHead === undefined ? {} : { expectedHead }),
			trailer: coAuthorTrailer(ctx.model?.id ?? null),
		})
		.catch(async (error: unknown) => {
			// A host that wants a status no gate here earned says only its
			// name: eight merges were refused so, each left to find the gate.
			const unearned =
				gating === undefined
					? undefined
					: await unearnedStatus(messageOf(error), {
							label: change.label,
							head: async () =>
								expectedHead ?? (await readAgain(bound))?.headCommit,
							cwd: gating.cwd,
							ran: said.ran,
							why: said.unnamed,
							run: gating.run,
						});
			if (unearned !== undefined) throw new Error(unearned);
			throw faulted(error, bus, change, expectedHead, method);
		});

	// This used to say `merged` whatever came back, which is true on a backend
	// that merges when asked and a lie on one fronted by a queue, where the
	// change has been accepted for a batch that may still fail CI. The reader
	// of that sentence goes on to prune the branch and call the work done.
	if (outcome.kind === "enqueued") {
		// It lands when the queue reaches it, which is when it is said
		// landed. The queue has it either way, so a note that can't be
		// written is said after that, never in place of it.
		let unnoted = "";
		try {
			noteQueued(change, params);
		} catch (error) {
			unnoted = ` It couldn't be noted as queued here (${messageOf(error)}), so nothing here says when it lands: read the change to see.`;
		}
		return say(
			`${GLYPH.queued} ${change.label} enqueued${outcome.detail ? `: ${outcome.detail}` : ""}.${noGateSaid} It lands when the queue reaches it, and not at all if its checks fail, so do not prune the branch on the strength of this.${unnoted === "" ? " The person is told when it lands, with your line and what undoes it." : unnoted}`,
			{
				ok: true,
				merged: false,
				enqueued: true,
				...(unnoted === "" ? {} : { noted: false }),
				...ungated,
			},
		);
	}
	// Landing is the moment a change stops being in play, and nothing
	// used to say so, so the attachment outlived the change it named
	// and every later call still preferred it. A session that had
	// shipped eight changes carried eight of them, and each one
	// hijacked the calls whose subject is a repo rather than a change:
	// naming a checkout was answered with "the change in play is on
	// ...", once per pop, eight times over.
	//
	// Only here, and not for a change the queue has merely accepted.
	// That one lands when the queue reaches it and not at all if its
	// checks fail, which is exactly the state in which it is still
	// yours to watch.
	//
	// The change has merged by now, whatever the attachment's folder
	// allows: one that can't be let go is said after that, with what
	// to do, so the answer never reads as a merge that failed.
	try {
		// A line handed earlier was noted for a merge another makes: this
		// merge says its own landing, so the note would say it twice.
		forgetQueued(change);
	} catch {
		// The note stays, and its landing is said once more: never lost.
	}
	let letGo = false;
	let stillAttached = "";
	try {
		letGo = await attachments().detach(change.label);
	} catch (error) {
		stillAttached = ` It is still attached here, since letting go of it failed (${messageOf(error)}): detach it, or later calls take it for the change in play.`;
	}
	const readBack = readAgain(bound);
	// With no bus nothing is said landed, so nothing is said of undoing
	// a landing nobody was told of.
	const undo = bus
		? await sayMerged(bus, bound, change, params, outcome, readBack)
		: undefined;
	const undone = bus ? undoSaid(undo) : "";
	const beside = bus
		? await lineSaid(params, change, await readBack, awaiting)
		: "";
	// The tool that ends a branch's work takes the branch away as it
	// does, rather than leave it for a sweep that reads no remote. After
	// the landing is said, so a slow remote holds only this answer.
	const ended = await endBranchOf(bound, change, await readBack, gating?.cwd);
	const endedSaid = ended ? ` ${ended.said}` : "";
	return say(
		`${GLYPH.lands} ${change.label} merged${outcome.commit ? ` at ${outcome.commit.slice(0, 12)}` : ""}.${noGateSaid}${undone}${beside}${endedSaid}${letGo ? " Detached, since it is no longer what you are working on." : ""}${stillAttached}`,
		{
			ok: true,
			merged: true,
			detached: letGo,
			...(stillAttached === "" ? {} : { stillAttached: true }),
			...(outcome.commit === undefined ? {} : { commit: outcome.commit }),
			...(undo === undefined ? {} : { undo }),
			...(ended === undefined
				? {}
				: { branchEnded: { remote: ended.remote, local: ended.local } }),
			...ungated,
		},
	);
}
