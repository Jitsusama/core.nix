/**
 * Publishing a held tree's branch, once whoever hosts it has said whether
 * it may go, and saying a push with nothing new as that rather than as a
 * publish.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { Exec } from "../../../lib/core/exec/index.ts";
import {
	parseUnifiedDiff,
	sizeOf,
	sizeSaid,
} from "../../../lib/core/review/diff.ts";
import { pushingHome } from "../../../lib/core/review/posting/home/push.ts";
import type { HeldTree } from "../../../lib/core/work/broker.ts";
import { fetchesMayBeRuled } from "../../../lib/core/work/fetch-rule-config.ts";
import type { WorkHistory } from "../../../lib/core/work/history.ts";
import { cautionsFrom, refusalFrom } from "../../../lib/core/work/objection.ts";
import { createGitPublisher } from "../../../lib/core/work/publish.ts";
import { configuredPushCheck } from "../../../lib/core/work/push-checks.ts";
import {
	configuredPushRoad,
	createPushRoad,
} from "../../../lib/core/work/push-road.ts";
import { createTrunkBringer } from "../../../lib/core/work/trunk-held.ts";
import { reachedLate } from "../../../lib/core/work/unreached.ts";
import {
	gitRules,
	SANDBOX_VARIABLE,
} from "../../../lib/internal/sandbox/sandbox.ts";
import { sayDid } from "../../../lib/internal/session/events.ts";
import { homeRoad } from "../../../lib/internal/web/home.ts";
import { repositoryKey } from "../../../lib/mesh/scope.ts";
import { objectionsTo } from "../broker.ts";
import { GLYPH } from "../render.ts";
import { type Answer, refuse, say } from "./shared.ts";

/** Why a fenced session's push runs no push check. */
const FENCED_NO_CHECK =
	"this session's commands are fenced, and a push check would run the tree's code outside that fence";

/** Why a fenced session's push takes no road, said in its answer. */
const FENCED_NO_ROAD =
	"this session's commands are fenced and can write the tree's git settings, by which a road's own git would run outside that fence";

/**
 * What git answers in the tree at `path`, or nothing where it fails:
 * a push's size is said beside the push and never holds it.
 */
async function read(
	exec: Exec,
	path: string,
	args: string[],
): Promise<string | undefined> {
	try {
		const result = await exec("git", ["-C", path, ...args]);
		return result.code === 0 ? result.stdout : undefined;
	} catch {
		// No git, or no such ref: nothing is said of the push's size.
		return undefined;
	}
}

/**
 * What the commits `branch` holds past `before`, the tip this tree
 * kept for it where the push went, add by what their lines are, as the
 * line a push says it in: the branch's own commits alone, so a merge
 * of its trunk brings none of the trunk's lines. Nothing where no tip
 * was kept before; that it went unread where git can't say, since a
 * size left out reads as one too small to say.
 */
async function pushSaid(
	exec: Exec,
	path: string,
	before: string | undefined,
	branch: string,
): Promise<string | undefined> {
	if (before === undefined) return undefined;
	const patches = await read(exec, path, [
		"log",
		"--first-parent",
		"--no-merges",
		"--no-color",
		"--no-ext-diff",
		"--no-textconv",
		"--format=",
		"-p",
		`${before}..refs/heads/${branch}`,
	]);
	return `   this push: ${patches === undefined ? "size not read: git couldn't list its commits" : sizeSaid(sizeOf(parseUnifiedDiff(patches)))}`;
}

/** Push a tree's branch, replacing what the remote has when asked. */
export async function publish(
	pi: ExtensionAPI,
	exec: Exec,
	history: WorkHistory,
	found: HeldTree,
	replace: boolean | undefined,
): Promise<Answer> {
	// Ask before publishing, because the reason not to is often a
	// fact this layer cannot see. On a backend with a merge queue,
	// pushing to an enqueued branch ejects it and everything batched
	// with it, and that is knowledge the hosting layer holds.
	const head = await history.head(found.path);
	let cautions: readonly string[] = [];
	if (head.branch !== undefined) {
		const objected = await objectionsTo(pi, {
			repoKey: found.identity.key,
			branch: head.branch,
			treePath: found.path,
			replacing: replace === true,
		});
		const blocked = refusalFrom(objected);
		if (blocked !== undefined) {
			return refuse(`${GLYPH.refused} ${blocked}`);
		}
		// Kept for after the push. A caution decorates what
		// happened rather than becoming what happened.
		cautions = cautionsFrom(objected);
	}
	// The checkout's push check, read from the config at each push, so
	// an entry taken out stops it at once. A fenced session runs none: the
	// check runs what the tree holds, which its commands can write, and
	// this runs outside its fence. Read as the git guard reads this
	// session's own fence; an unfenced session still checks a tree its
	// fenced subagent wrote, as its own bash would run that tree's tests.
	// The checkout's push road is read from the config at each push too.
	// A fenced session's push takes none, and git pushes as it did before
	// roads, said in the answer: the road is the config's command, but it
	// runs git of its own in the tree, and the tree's git settings are
	// the session's commands' to write, where pi's own git there is held
	// (the road's council, its one critical finding).
	const fenced = gitRules().fenced;
	const publisher = createGitPublisher({
		exec,
		checks: configuredPushCheck,
		road: createPushRoad({
			exec,
			roads: configuredPushRoad,
			...(fenced ? { withheld: FENCED_NO_ROAD } : {}),
		}),
		...(fenced ? { unrunnable: FENCED_NO_CHECK } : {}),
		// Where the remote's host refuses this machine by its address, the
		// person's own machine pushes, judging it from what the host says.
		home: pushingHome({
			exec,
			road: homeRoad(),
			strict: process.env[SANDBOX_VARIABLE]?.trim() === "strict",
		}),
		// Where a hook stops the push on this machine and the tree lacks
		// the tip of the remote's trunk, the trunk is fetched and
		// the push tried once more; never in a checkout whose fetches are
		// ruled or may be, whose trunk is too heavy to fetch for a refusal.
		trunk: createTrunkBringer({ exec, ruled: fetchesMayBeRuled }),
	});
	// The tip this tree keeps for the branch on each remote, read before
	// the push moves the one it goes to, which only its outcome names.
	const kept =
		head.branch === undefined
			? undefined
			: await read(exec, found.path, [
					"for-each-ref",
					"--format=%(refname) %(objectname)",
					`refs/remotes/*/${head.branch}`,
				]);
	const outcome = await publisher.push(
		found.path,
		replace ? { replace: true } : undefined,
	);
	if (outcome.kind === "refused") {
		return refuse(`${GLYPH.refused} ${outcome.reason}`);
	}
	if (outcome.kind === "already-there") {
		// Said rather than dressed as a push, because "published"
		// about a no-op is how somebody concludes their commit went
		// up when it did not.
		return say(
			[
				`${GLYPH.clean} ${outcome.remote}/${outcome.branch} already has this. Nothing to publish${outcome.untracked !== undefined ? `, and not tracking it: ${outcome.untracked}` : ""}.`,
				...(outcome.roadFailed !== undefined
					? [
							`   ${GLYPH.dirty} Git found it there itself, after ${outcome.roadFailed}`,
						]
					: []),
			].join("\n"),
			{
				ok: true,
				branch: outcome.branch,
				published: false,
				...(outcome.roadFailed !== undefined
					? { roadFailed: outcome.roadFailed }
					: {}),
			},
		);
	}
	sayDid(pi.events, {
		kind: "push",
		where: repositoryKey(found.path) ?? "",
		title: outcome.branch,
	});
	// A push that replaced what was there added nothing to it.
	const tip = `refs/remotes/${outcome.remote}/${outcome.branch} `;
	const added = outcome.replaced
		? undefined
		: await pushSaid(
				exec,
				found.path,
				kept
					?.split("\n")
					.find((line) => line.startsWith(tip))
					?.slice(tip.length),
				outcome.branch,
			);
	const notes = [
		outcome.tracked ? "tracking it from now on" : undefined,
		outcome.untracked !== undefined
			? `but not tracking it: ${outcome.untracked}`
			: undefined,
		outcome.replaced ? "replacing what was there" : undefined,
		outcome.checkedOverChanges === "unread"
			? "its check ran over a working tree git status couldn't read, so it may not hold for what was pushed"
			: outcome.checkedOverChanges !== undefined
				? `its check read ${outcome.checkedOverChanges} tracked ${outcome.checkedOverChanges === 1 ? "file" : "files"} changed since the commit, so it may not hold for what was pushed`
				: undefined,
		outcome.unchecked !== undefined
			? `its push check not run: ${outcome.unchecked}`
			: undefined,
		outcome.trunkBrought !== undefined
			? `at a second try: the first was stopped on this machine, so ${outcome.remote}'s ${outcome.trunkBrought}, whose tip this tree lacked, was fetched`
			: undefined,
		outcome.turnedAway !== undefined
			? reachedLate(outcome.turnedAway)
			: undefined,
	].filter((note) => note !== undefined);
	return say(
		[
			`${GLYPH.tree} ${outcome.branch} published to ${outcome.remote}${outcome.byRoad !== undefined ? ` by its push road (${outcome.byRoad})` : ""}${outcome.byHome !== undefined ? ` from the person's own machine, since the host refuses this one (${outcome.byHome})` : ""}${outcome.checked !== undefined ? ` after its push check passed (${outcome.checked})` : ""}${notes.length > 0 ? `, ${notes.join(", ")}` : ""}.`,
			...(outcome.roadFailed !== undefined
				? [
						`   ${GLYPH.dirty} Git pushed it itself, since ${outcome.roadFailed}`,
					]
				: []),
			...cautions.map((caution) => `   ${GLYPH.dirty} ${caution}`),
			...(added === undefined ? [] : [added]),
		].join("\n"),
		{
			ok: true,
			branch: outcome.branch,
			published: true,
			...(outcome.checked !== undefined ? { checked: outcome.checked } : {}),
			...(outcome.unchecked !== undefined
				? { unchecked: outcome.unchecked }
				: {}),
			...(outcome.byRoad !== undefined ? { byRoad: outcome.byRoad } : {}),
			...(outcome.byHome !== undefined ? { byHome: outcome.byHome } : {}),
			...(outcome.trunkBrought !== undefined
				? { trunkBrought: outcome.trunkBrought }
				: {}),
			...(outcome.turnedAway !== undefined
				? { turnedAway: outcome.turnedAway }
				: {}),
			...(outcome.roadFailed !== undefined
				? { roadFailed: outcome.roadFailed }
				: {}),
			...(cautions.length > 0 ? { cautions } : {}),
		},
	);
}
