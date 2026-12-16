/**
 * What holders let the idle rules take of the trees they claim, as a
 * run begins and again as its idle phase does.
 *
 * A holder claims a tree until it is spent, and of those it names two
 * kinds the idle rules may judge while it lives: the worktrees it lets
 * go (`idleMayTake`), as a quest's older ones, and the trees whose
 * claim keeps a snapshot pinned to a commit no more
 * (`idleMayTakePinned`), as those of a hypha a week with no living
 * session. The second came on 16 December, when one benched hypha's
 * list named 75 snapshots that stood on a Mac: a snapshot is cut again
 * at its commit by asking, while its repository or a remote still
 * holds that commit, so a claim nobody works under keeps none.
 * That list is named from a reading of every hypha and every session
 * record, so it counts only where the holders read every claim.
 *
 * Holders choose as the run begins, and minutes may pass before its
 * idle phase, so those that can be asked again are, and only what both
 * answers name may go.
 */

import { existsSync } from "node:fs";
import type { Exec } from "../exec/index.ts";
import type { HeldTree } from "./broker.ts";
import { resolvedPath as resolved } from "./in-use.ts";
import type { SweepClaims, SweepDeps, SweepOutcome } from "./sweep.ts";
import { madeAgain } from "./sweep-idle.ts";
import { IDLE_SESSIONLESS } from "./sweep-why.ts";

/** What holders let the idle rules take of the trees they claim. */
export interface LetGo {
	/** The trees they let those rules take, worktrees on a branch among them. */
	readonly trees: ReadonlySet<string>;
	/** The trees their claim keeps no snapshot pinned to a commit by. */
	readonly pinned: ReadonlySet<string>;
}

/**
 * What `asked`, the holders' answer, lets the idle rules take. No
 * snapshot's claim is let go where the answer says a claim went
 * unread: the hypha left out may list any of them, with a session
 * living on it.
 */
export function letGoBy(asked: SweepClaims): LetGo {
	const said = "held" in asked ? asked : undefined;
	const whole = said?.unread === undefined;
	return {
		trees: new Set(said?.idleMayTake ?? []),
		pinned: new Set((whole && said?.idleMayTakePinned) || []),
	};
}

/**
 * What idle rules may take of `first`, the trees holders let them take
 * as the run began. Holders chose before the trees above went, and
 * minutes may pass before the idle phase: a tree they kept from those
 * rules may go meanwhile, taken or stuck aside by this run, or released
 * by its own session, and leave an older tree its only one; and a
 * session may have come to a hypha that had none. So holders that can
 * be asked again always are, and only what both answers name may go,
 * since a holder judges again by what stands. Claims that are a list,
 * which can't be asked again, let no worktree go once this run took or
 * refused a tree they kept, and an ask that fails lets nothing go. The
 * snapshots a list lets go rest on no other tree standing, so they
 * stay let go.
 */
export async function stillLetGo(
	claims: SweepDeps["claims"],
	ask: () => Promise<SweepClaims>,
	untilSpent: readonly string[],
	first: LetGo,
	outcome: SweepOutcome,
): Promise<LetGo> {
	const { trees, pinned } = first;
	if (trees.size === 0 && pinned.size === 0) return first;
	if (typeof claims !== "function") {
		const keptFromIdle = new Set(
			untilSpent.filter((path) => !trees.has(path)).map(resolved),
		);
		const touched = [...outcome.taken, ...outcome.refused].some((tree) =>
			keptFromIdle.has(resolved(tree.path)),
		);
		if (trees.size === 0 || !touched) return first;
		outcome.idleLetGoNone =
			"this run took or refused a tree a list of claims kept, and a list can't be asked again";
		return { trees: new Set(), pinned };
	}
	try {
		const again = letGoBy(await ask());
		const both = (before: ReadonlySet<string>, now: ReadonlySet<string>) =>
			new Set([...before].filter((path) => now.has(path)));
		const still = {
			trees: both(trees, again.trees),
			pinned: both(pinned, again.pinned),
		};
		// Each kind that came to none is said, though the other stands: a
		// run that took no worktree its holders had let go says why.
		const none = [
			...(trees.size > 0 && still.trees.size === 0 ? ["worktree"] : []),
			...(pinned.size > 0 && still.pinned.size === 0 ? ["snapshot"] : []),
		];
		if (still.trees.size === 0 && still.pinned.size === 0) {
			outcome.idleLetGoNone = "asked again, the holders let none of them go";
		} else if (none.length > 0) {
			outcome.idleLetGoNone = `asked again, the holders let no ${none[0]} go`;
		}
		return still;
	} catch (error) {
		// Nobody answered again, so nobody let anything go again.
		const why = error instanceof Error ? error.message : String(error);
		outcome.idleLetGoNone = `asking the holders again failed: ${why}`;
		return { trees: new Set(), pinned: new Set() };
	}
}

/**
 * The trees holders claim and keep from idle rules that stand as the
 * idle phase begins. Holders let an older tree go because its quest's
 * newest stood; the phase takes one tree after another for minutes,
 * and that newest may go meanwhile, released by its own session. So
 * once any of these is gone, no tree a holder let go is taken in this
 * run, and the next run asks the holders afresh.
 */
export function keptStanding(
	untilSpent: readonly string[],
	letGo: ReadonlySet<string>,
): string[] {
	if (letGo.size === 0) return [];
	return untilSpent.filter((path) => !letGo.has(path) && existsSync(path));
}

/**
 * What the reason an idle snapshot went ends with: that its hyphae had
 * no living session, for one at or under a tree in `pinned`, whose
 * claim was all that kept it, and nothing for any other.
 */
export function saidOfPinned(
	pinned: ReadonlySet<string>,
): (tree: HeldTree) => string {
	const listed = [...pinned].map(resolved);
	return (tree) => {
		const path = resolved(tree.path);
		const named = listed.some(
			(one) =>
				one === path ||
				one.startsWith(`${path}/`) ||
				path.startsWith(`${one}/`),
		);
		return named ? IDLE_SESSIONLESS : "";
	};
}

/**
 * Whether a snapshot read clean stays all the same: one whose claim
 * `said` names as let go, holding a file git ignores that no build
 * makes again, or one marked assume-unchanged or skip-worktree, whose
 * edits the status passes over. The snapshot rule reads neither, since
 * a snapshot nobody claims was cut for a reading; but until a hypha's
 * claim was let go it kept its snapshot whole, and an ignored file may
 * be a `.env` or notes found only there, as the worktree rule says of
 * its own. A git that fails keeps. Read once, as the snapshot is
 * judged: the take reads its status again under its lock, and a file
 * git ignores written in the seconds between is not seen.
 */
export function staysForIgnored(
	exec: Exec,
	said: (tree: HeldTree) => string,
): (tree: HeldTree) => Promise<boolean> {
	return async (tree) => {
		if (said(tree) === "") return false;
		const git = (...args: string[]) =>
			exec("git", ["-C", tree.path, "--no-optional-locks", ...args]);
		const marked = await git("ls-files", "-v");
		if (
			marked.code !== 0 ||
			marked.stdout.split("\n").some((line) => /^(?:[a-z]|S) /.test(line))
		) {
			return true;
		}
		const status = await git(
			"status",
			"--porcelain=v1",
			"--untracked-files=all",
			"--ignored=matching",
		);
		return (
			status.code !== 0 ||
			status.stdout
				.split("\n")
				.some((line) => line.startsWith("!! ") && !madeAgain(tree.path, line))
		);
	};
}
