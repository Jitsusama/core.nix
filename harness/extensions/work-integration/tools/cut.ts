/**
 * Cutting a worktree at a branch, or pinning a snapshot at a commit, and
 * saying where it landed: its key, its path, what cut it and its head,
 * with a warm `target/` and the repo's rules when they apply.
 */

import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { sessionCwd } from "../../../lib/core/session/index.ts";
import { treeRequestFrom } from "../../../lib/core/work/ask.ts";
import { besideHeld } from "../../../lib/core/work/beside-held.ts";
import type { TreeBroker } from "../../../lib/core/work/broker.ts";
import { withKeptCheckout } from "../../../lib/core/work/kept-checkout.ts";
import { satisfies, treeIdentity } from "../../../lib/core/work/tree.ts";
import { repositoryHomesHere } from "../../../lib/internal/room/repository-homes.ts";
import { repoRulesNote } from "../../../lib/internal/session/repo-rules.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { treeDir } from "../broker.ts";
import { GLYPH } from "../render.ts";
import { candidatesFor, machineSeams, warmStart } from "../warm-start.ts";
import { type Answer, refuse, say } from "./shared.ts";
import { snapshotCameHome } from "./snapshot-home.ts";

/** What a cut is asked: the repo, where to cut it from, and at what. */
export interface CutAsk {
	repo?: string;
	checkout?: string;
	remote?: string;
	purpose?: string;
	branch?: string;
	from?: string;
	commit?: string;
	paths?: string[];
}

/** Cut a worktree or pin a snapshot, and name what was cut. */
export async function cutTree(
	exec: Exec,
	broker: TreeBroker,
	action: "tree" | "snapshot",
	args: CutAsk,
	ctx: ExtensionContext,
	signal: AbortSignal | undefined,
): Promise<Answer> {
	if (!args.repo) {
		return refuse(
			`${GLYPH.refused} Name the repo to cut from, as a repo key like github:owner/repo.`,
		);
	}
	// A repo named by its key alone is cut from the checkout the machine
	// keeps of it, found here rather than left to the provider so that a
	// branch that checkout holds, and its target/, are seen as they are
	// for a checkout the ask named.
	const repo = withKeptCheckout(
		{
			key: args.repo,
			...(args.checkout ? { localPath: args.checkout } : {}),
			...(args.remote ? { remoteUrl: args.remote } : {}),
		},
		repositoryHomesHere,
	);
	const outcome = treeRequestFrom({
		intent: action === "tree" ? "worktree" : "snapshot",
		repo,
		purpose: args.purpose ?? "",
		...(args.branch ? { branch: args.branch } : {}),
		...(action === "tree" && args.from ? { from: args.from } : {}),
		...(args.commit ? { commit: args.commit } : {}),
		...(args.paths ? { paths: args.paths } : {}),
	});
	if ("refusal" in outcome) {
		return refuse(`${GLYPH.refused} ${outcome.refusal}`);
	}
	// A branch another checkout holds can't be checked out twice, so the
	// tree goes on a new branch of its own from it, said first in the
	// answer, rather than to git to be refused (beside-held.ts).
	const asked = outcome.request;
	const beside =
		asked.intent === "worktree"
			? await besideHeld(exec, asked, (one) => [
					join(treeDir(), treeIdentity(one).key),
					...broker
						.held()
						.filter((tree) => satisfies(tree.identity, one))
						.map((tree) => tree.path),
				])
			: undefined;
	if (beside !== undefined && "refusal" in beside) {
		return refuse(`${GLYPH.refused} ${beside.refusal}`);
	}
	const request = beside?.request ?? outcome.request;
	const stop = signal ? { signal } : {};
	// A snapshot this machine's git could not give, on a host that
	// refuses the machine by its address, is cut from the commit the
	// person's own machine fetched for it; any other failure stands.
	let cameHome = "";
	const held = await broker.ensure(request, stop).catch(async (failed) => {
		const came = await snapshotCameHome(exec, request, signal);
		if (came === undefined) throw failed;
		if (came.kind === "refused") throw new Error(came.reason);
		cameHome = `\n   its commit fetched by the person's own machine${came.home ? ` (${came.home})` : ""}, since the host refuses this one`;
		const repo = { ...request.repo, localPath: came.store };
		return broker.ensure({ ...request, repo }, stop);
	});
	const glyph = action === "snapshot" ? GLYPH.snapshot : GLYPH.tree;
	// A worktree is where a build happens, so a Rust one starts from a
	// sibling's target/ rather than compiling every dependency again.
	// A snapshot is read, not built, and is left as cut.
	const warmedFrom =
		action === "tree"
			? await warmStart(
					held.path,
					candidatesFor(held.path, repo.localPath),
					machineSeams(exec),
				)
			: undefined;
	const warmed = warmedFrom
		? `\n   target/ cloned from ${displayPath(warmedFrom)}`
		: "";
	// pi read AGENTS.md only where this session started, so a tree
	// in another repo comes with that repo's rules, once a repo.
	const rules = repoRulesNote({
		tree: held.path,
		cwd: sessionCwd(ctx),
		session: ctx.sessionManager?.getSessionId?.() ?? "",
	});
	// Named, as a branch's start is, so a tree cut from a stale base
	// shows at once; a head that will not read is left out.
	const head = await exec("git", [
		"-C",
		held.path,
		"rev-parse",
		"--short=12",
		"HEAD",
	]);
	const at =
		head.code === 0 && head.stdout.trim() !== ""
			? ` · at ${head.stdout.trim()}`
			: "";
	return say(
		`${beside ? `${beside.said}\n` : ""}${glyph} ${held.identity.key}\n   ${displayPath(held.path)} · ${held.providerId}${at}${cameHome}${warmed}${rules ? `\n\n${rules}` : ""}`,
		// The details keep the absolute path on purpose. A tilde is a
		// courtesy for a reader, not something a caller can open, and
		// this is the value another call gets fed.
		{
			ok: true,
			path: held.path,
			key: held.identity.key,
			...(beside ? { branch: beside.request.branch, from: beside.from } : {}),
		},
	);
}
