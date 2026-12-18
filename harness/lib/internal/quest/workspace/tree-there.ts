/**
 * `tree-release` asked of the machine a session was carried from: what
 * the session is told of the trees its carry left there.
 *
 * A release acts on this machine's trees alone, and a tree on another
 * machine was refused with nothing a session could do about it. For
 * the machine a session left there is now a way: its own node asks
 * that machine to settle the carry, and that machine judges each tree
 * by its own records (../../../mesh/settled-there.ts). So a release
 * that names a machine asks, and says what came of it in that
 * machine's words, one line a tree.
 *
 * Nothing on this machine changes: no folder is touched and no record
 * of the hypha's is dropped, since a hypha's record of a tree there is
 * that machine's to end. So the ask reads and writes nothing the hypha
 * tool's shared turn guards, and is made outside it: a node may take
 * two and a half minutes, which must hold no other conversation's
 * calls.
 *
 * A tree that stays is no failure of the ask, and is said as refused
 * only where nothing at all was let go. What was let go is counted
 * from the rows that machine sent, never taken on its word alone, and
 * a row this harness can't read is said as one, so trees still there
 * never read as none.
 */

import type { QuestResult } from "../../../core/quest/verbs/shared.ts";
import { ok, refuse } from "../../../core/quest/verbs/shared.ts";
import { codesShown } from "../../../mesh/one-line.ts";
import {
	SETTLE_PATIENCE_MS,
	type SettledRow,
	type SettledThere,
	type SettleThere,
	settleAskedAt,
	settleSocket,
} from "../../../mesh/settled-there.ts";
import { count } from "../../../ui/count.ts";

/** What a release asked of another machine names, as the hypha tool takes it. */
export interface ReleasingThere {
	readonly action?: string | undefined;
	/** The machine this session was carried from. */
	readonly machine?: string | undefined;
	/** The one tree to let go, by its whole path there; left out, every tree. */
	readonly cwd?: string | undefined;
	/** Older names for `cwd`, as a release on this machine takes them. */
	readonly target?: string | undefined;
	readonly ref?: string | undefined;
}

/**
 * The most rows said of the trees, and of the folders, one answer
 * names: a carry leaves a handful, and another machine wrote these.
 */
const MOST_ROWS = 20;

/** What a row says was done to a tree that is there no more. */
const LET_GO = "let go";
const GONE = "gone";

/** How a release asks the machine left; a test names its own. */
export type AsksThere = (
	asked: SettleThere,
	signal?: AbortSignal,
) => Promise<SettledThere>;

/** Asks this machine's node, at the socket a session reaches it by. */
const asksNode: AsksThere = (asked, signal) =>
	settleAskedAt(settleSocket(), asked, SETTLE_PATIENCE_MS, signal);

/** The rows as lines, a path with what became of it and why, the first of them. */
function lines(rows: readonly SettledRow[]): string[] {
	const said = rows.slice(0, MOST_ROWS).map((row) => {
		const why = row.why === undefined ? "" : ` (${row.why})`;
		return `  ${row.path}: ${row.did}${why}`;
	});
	const more = rows.length - said.length;
	return more > 0 ? [...said, `  and ${more} more, not said here.`] : said;
}

/**
 * What `machine` settled, said whole; refused where it let nothing go
 * and a tree stands there yet, or may by a row that can't be read.
 */
function settledSaid(
	machine: string,
	settled: Extract<SettledThere, { kind: "settled" }>,
): QuestResult {
	const { trees, scratch, unread } = settled;
	const letGo = trees.filter((tree) => tree.did === LET_GO).length;
	const there = trees.filter(({ did }) => did !== LET_GO && did !== GONE);
	const gone = trees.length - letGo - there.length;
	const tally = [
		`${letGo} let go`,
		...(there.length > 0 ? [`${there.length} still there`] : []),
		...(gone > 0 ? [`${gone} gone before`] : []),
	].join(", ");
	const said = [
		`${machine} judged ${count(trees.length, "tree")} this session's carry left there: ${tally}.`,
		...lines(trees),
		...lines(scratch),
	];
	if (settled.let !== letGo) {
		said.push(
			`${machine} counts ${settled.let} let go and its rows show ${letGo}, so read the rows.`,
		);
	}
	if (unread > 0) {
		said.push(
			`Its answer held ${count(unread, "more row")} this harness can't read, so more may stand there than is said; ask again, which says what became of each tree.`,
		);
	}
	if (there.some((tree) => tree.did === "kept")) {
		said.push(
			`Carried back to ${machine}, this session can record what a kept tree holds and release it there.`,
		);
	}
	const stands = there.length > 0 || unread > 0;
	return letGo === 0 && stands ? refuse(said.join("\n")) : ok(said.join("\n"));
}

/** The one tree `releasing` names, by the first of its names that says one. */
function treeNamed(releasing: ReleasingThere): string | undefined {
	return [releasing.cwd, releasing.target, releasing.ref]
		.map((name) => name?.trim())
		.find((name) => name);
}

/**
 * What a `tree-release` that names a machine comes to, asked of that
 * machine; nothing for any other call, which acts on this machine.
 */
export function releasedThere(
	releasing: ReleasingThere,
	signal?: AbortSignal,
	asks?: AsksThere,
): Promise<QuestResult> | undefined {
	if (releasing.action !== "tree-release") return undefined;
	if (!releasing.machine?.trim()) return undefined;
	return treeReleasedThere(releasing, signal, asks);
}

/**
 * Asks the machine `releasing` names, which this session was carried
 * from, to let go the trees its carry left there, or the one at its
 * `cwd`, and answers what it said. The node and that machine refuse
 * what is asked wrongly in their own words, so nothing of the ask is
 * judged here, and a path is passed on as it was written.
 */
export async function treeReleasedThere(
	releasing: ReleasingThere,
	signal?: AbortSignal,
	asks: AsksThere = asksNode,
): Promise<QuestResult> {
	const named = (releasing.machine ?? "").trim();
	const machine = codesShown(named);
	const asked = { machine: named, tree: treeNamed(releasing) };
	const answer = await asks(asked, signal);
	const yet = `so ${machine} may be settling yet; ask again, which says what became of each tree.`;
	switch (answer.kind) {
		case "settled":
			return settledSaid(machine, answer);
		case "refused":
			return refuse(
				`${machine} let no tree go: this machine's node or ${machine} refused the ask, saying: ${answer.why}`,
			);
		case "before":
			return refuse(
				`This machine's node is from before this ask, so ${machine} was asked nothing and let no tree go; ask again once this machine runs a node that takes it.`,
			);
		case "unread":
			return refuse(
				`This machine's node answered what this harness can't read (${answer.text}), so what ${machine} let go is not known; ask again, which says what became of each tree.`,
			);
		case "silent":
			return refuse(
				answer.hungUp
					? `This machine's node took the ask and hung up with no answer, ${yet}`
					: `This machine's node took the ask and gave no answer in ${SETTLE_PATIENCE_MS / 1000} seconds, ${yet}`,
			);
		case "stopped":
			return refuse(
				answer.sent
					? `This ask was stopped after this machine's node took it, ${yet}`
					: `This ask was stopped before this machine's node took it, so ${machine} was asked nothing and let no tree go; ask again to have it asked.`,
			);
		case "unreached":
			return refuse(
				`No node answered on this machine, so ${machine} was asked nothing and let no tree go; ask again once one answers.`,
			);
	}
}
