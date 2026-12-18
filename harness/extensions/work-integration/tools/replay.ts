/**
 * Replaying a held tree's branch onto a base, and carrying on or backing
 * out of a replay that stopped, with the halt said so the next move is
 * obvious.
 */

import type { Exec } from "../../../lib/core/exec/index.ts";
import type { Ahead } from "../../../lib/core/work/ahead.ts";
import type { HeldTree } from "../../../lib/core/work/broker.ts";
import {
	FETCH_MS,
	FETCHED_LATELY_MS,
	refreshStart,
} from "../../../lib/core/work/fresh-start.ts";
import {
	createGitRebaser,
	type Settling,
	type TrunkLeft,
} from "../../../lib/core/work/rebase.ts";
import { createGitStacks } from "../../../lib/core/work/stacks.ts";
import type { LeftAlone } from "../../../lib/core/work/untracked.ts";
import { count, verb } from "../../../lib/ui/count.ts";
import { fetchExec } from "../broker.ts";
import { GLYPH } from "../render.ts";
import { aheadLines } from "./ahead.ts";
import { settlingLines } from "./settling.ts";
import { type Answer, refuse, say } from "./shared.ts";

/**
 * Replay a branch, or end a replay that stopped.
 *
 * The three verbs live together because they are one state machine, and the
 * halt is the state worth writing carefully: a caller who is told only that
 * something failed has to work out from the repository itself whether a rebase
 * is part-way through, which is exactly the knowledge the tool already had.
 * `trunk` is the caller's word of what trunk is, for a rebase in a tree
 * with no remote trunk to judge the branch's own commits by.
 */
export async function replay(
	exec: Exec,
	found: HeldTree,
	action: "rebase" | "resume" | "abandon",
	{ onto, trunk }: { onto?: string | undefined; trunk?: string | undefined },
	signal?: AbortSignal,
): Promise<Answer> {
	const rebaser = createGitRebaser({ exec });

	if (action === "resume" || action === "abandon") {
		const outcome =
			action === "resume"
				? await rebaser.resume(found.path)
				: await rebaser.abandon(found.path);
		if (outcome.kind === "refused") {
			return refuse(`${GLYPH.refused} ${outcome.reason}`);
		}
		if (outcome.kind === "halted") {
			// Said the same way the first halt is said. A stack halts more than once,
			// and the second one used to print no branch at all, which is the moment
			// a reader most needs to know which branch they are being asked about.
			return refuse(
				haltLines(outcome.conflicted, subjectOfHalt(outcome), outcome),
			);
		}
		if (outcome.kind === "abandoned") {
			return say(
				`${GLYPH.tree} Replay abandoned. ${outcome.branch} is back where it was.`,
				{ ok: true, branch: outcome.branch },
			);
		}
		// The replay landed, so the stack's record of where this branch sits is now
		// out of date, and only a restack that ran to completion used to update it. A
		// halt settled by hand is the documented way out of the commonest failure
		// here, and it left the boundary describing the branch as it was before the
		// replay: the next restack then measured from there and handed the branch
		// copies of its parent's history.
		await createGitStacks({ exec, rebaser }).settled(found.path);
		return say(
			[
				`${GLYPH.tree} ${outcome.branch} replayed.`,
				...settlingLines(outcome),
			].join("\n"),
			{ ok: true, branch: outcome.branch },
		);
	}

	if (onto === undefined) {
		return refuse(
			`${GLYPH.refused} Name what to replay onto, with onto. A rebase has no sensible default: replaying onto the wrong base rewrites every commit on the branch.`,
		);
	}

	// A remote's branch is replayed onto as the remote holds it: replayed
	// onto the last fetch's origin/main, a branch went up a merge behind and
	// its checks ran against a main that was no longer there.
	const fetching = fetchExec(signal, FETCH_MS, FETCH_MS);
	const fresh = await refreshStart(fetching, found.path, onto, signal);
	const stale = fresh.stale === undefined ? [] : [fresh.stale];
	// Which commits are trunk's is judged by the remote's trunk, so it is
	// fetched too, once the replay needs to judge: one fetched long ago
	// would take trunk's later commits on the branch for its own. One
	// fetched in the last minutes errs only towards a plain replay.
	const freshenTrunk = async (trunk: string) => {
		// The base was fetched above, under whichever name it was asked by.
		if (trunk === fresh.start || trunk === onto) return;
		const got = await refreshStart(fetching, found.path, trunk, signal, {
			fetchedWithin: FETCHED_LATELY_MS,
		});
		// The fetch's own sentence says where new work starts, which is not
		// what trunk is for here: it only judges which commits are trunk's.
		if (got.stale !== undefined) {
			const name = trunk.replace(/^refs\/remotes\//, "");
			stale.push(
				`Couldn't fetch ${name} just now, so which commits are ${name}'s was judged by its last fetch.`,
			);
		}
	};
	const named = (ref: string) => (ref === fresh.start ? onto : ref);
	const outcome = await rebaser.rebase(found.path, fresh.start, {
		freshenTrunk,
		...(trunk === undefined ? {} : { trunk }),
	});
	if (outcome.kind === "refused") {
		return refuse([`${GLYPH.refused} ${outcome.reason}`, ...stale].join("\n"));
	}
	if (outcome.kind === "already-there") {
		return say(
			[
				`${GLYPH.clean} ${outcome.branch} is already on top of ${named(outcome.onto)}. Nothing to replay.`,
				...stale,
			].join("\n"),
			{ ok: true, branch: outcome.branch, replayed: 0 },
		);
	}
	if (outcome.kind === "halted") {
		return refuse(
			[
				haltLines(
					outcome.conflicted,
					`${outcome.branch} onto ${named(outcome.onto)}${outcome.at === undefined ? "" : `, at ${outcome.at}`}`,
					outcome,
					[
						...cutLines(outcome, named(outcome.onto)),
						...leftLines(outcome, "halted"),
						...stale,
					],
				),
			].join("\n"),
		);
	}
	// A branch with no commits of its own isn't replayed but moved up to a
	// base that moved on, and "0 commits" would read as nothing happening.
	const done =
		outcome.commits === 0
			? `${outcome.branch} moved up to ${named(outcome.onto)}, with no commits of its own to replay.`
			: `${outcome.branch} replayed onto ${named(outcome.onto)}, ${outcome.commits} ${outcome.commits === 1 ? "commit" : "commits"}.`;
	return say(
		[
			`${GLYPH.tree} ${done}`,
			...cutLines(outcome, named(outcome.onto)),
			...leftLines(outcome),
			...settlingLines(outcome),
			...stale,
		].join("\n"),
		{
			ok: true,
			branch: outcome.branch,
			replayed: outcome.commits,
		},
	);
}

/**
 * How a halt names itself, when git's replay state said enough to.
 *
 * Built to read the same whether it came from starting a replay or carrying one
 * on, because to the person reading it they are the same event.
 */
function subjectOfHalt(halt: {
	branch?: string;
	onto?: string;
	at?: string;
}): string | undefined {
	if (halt.branch === undefined) return undefined;
	const onto = halt.onto ? ` onto ${halt.onto}` : "";
	const at = halt.at ? `, at ${halt.at}` : "";
	return `${halt.branch}${onto}${at}`;
}

/**
 * What a replay says of trunk: started from trunk, it left trunk's commits
 * off the branch where a plain one would have carried them; with no
 * trunk to judge by, it replayed every commit the base lacks.
 */
function cutLines(
	replay: { trunk?: TrunkLeft; unjudged?: true },
	onto: string,
): string[] {
	const { trunk } = replay;
	if (trunk !== undefined) {
		return [
			`   Replayed from ${trunk.name}, leaving off ${count(trunk.left, `commit of ${trunk.name}'s`, `commits of ${trunk.name}'s`)} that ${onto} lacks: they stay on ${trunk.name}, not carried as the branch's own.`,
		];
	}
	return replay.unjudged
		? [
				`   No remote trunk here to judge by, so every commit ${onto} lacks was replayed, any of trunk's among them included.`,
			]
		: [];
}

/**
 * What a replay says, in one line, of the untracked paths it went ahead
 * past: how many it left where they are. Nothing where the tree held none.
 * A halt says the count and not why: git may have stopped at a path
 * the judge didn't foresee, and a line saying the replay writes nowhere
 * near them would then deny the halt's own cause.
 */
function leftLines(replay: LeftAlone, halted?: "halted"): string[] {
	const left = replay.untracked ?? 0;
	if (left === 0) return [];
	const stayed = `   ${count(left, "untracked path")} ${verb(left, "was left where it is", "were left where they are")}`;
	if (halted) return [`${stayed}.`];
	const them = verb(left, "it", "them");
	return [`${stayed}: the replay writes nothing at, under or over ${them}.`];
}

/**
 * A halt, said so the next move is obvious.
 *
 * The paths are the work, and the two verbs are the only ways out, so both are
 * named. A halt is reported through the refusal path because the tree is not
 * where it was asked to be, but it is a state to act on rather than an error.
 * Under the paths it names the commits still to replay that change one of
 * them, since each may halt there again. What it says of the replay itself,
 * `about`, comes before the way out.
 */
function haltLines(
	conflicted: readonly string[],
	what?: string,
	settling?: Settling & { ahead?: Ahead },
	about: readonly string[] = [],
): string {
	const head =
		what === undefined ? "Replay halted." : `Replay halted: ${what}.`;
	const paths =
		conflicted.length === 0
			? ["   nothing is unmerged, so something else stopped it"]
			: conflicted.map((path) => `   ${GLYPH.dirty} ${path}`);
	const before = settlingLines(settling);
	return [
		`${GLYPH.refused} ${head}`,
		...paths,
		...aheadLines(settling?.ahead, conflicted),
		...about,
		...(before.length > 0 ? ["", "Settled on the way:", ...before] : []),
		"",
		"Settle these, then resume: a text file edited clean of its markers is staged by the resume itself. Or abandon, and the tree goes back to where it started.",
	].join("\n");
}
