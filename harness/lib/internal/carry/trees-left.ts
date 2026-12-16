/**
 * The trees a carry was given and left where they stood, as its done
 * file names them and the machine it lands on says them on.
 *
 * A carry skips a tree on no branch and goes on without one it must
 * refuse, as one with no origin, and says so where it leaves: on
 * streams that end with the hold that ran it, on a machine that may
 * be stopped once the session is gone. On 16 December a session
 * arrived without a tree it had held on no branch, clean, and no line
 * of its arrival said so. So the done file names each such tree that
 * still stands there, with why and the commit it stood at, and the
 * arrival keeps that in its record, says it home, and tells the
 * session it placed.
 *
 * A done file lies where a fenced command can write one, and what it
 * names is said to a session as the machine's words: its word is
 * taken only as far as it is in shape, each path and why on one line
 * and cut, a commit only where it is one, the first few named and
 * the rest counted.
 *
 * What it doesn't do: carry such a tree, or say whether anything in
 * it was changed, which the carry doesn't look at; name a tree that
 * is gone from the machine left, of which nothing stays; or tell a
 * session whose log wasn't placed, which reads its arrival's record.
 */

import { realpathSync } from "node:fs";
import type { Exec } from "../../core/exec/index.ts";
import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import {
	codesShown,
	cutMiddle,
	cutWhole,
	oneLine,
} from "../../mesh/one-line.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { isRecord } from "../record.ts";
import { COMMIT, type Handover, withinHome } from "./handover.ts";
import { PI_CARRY } from "./ordered.ts";
import { standing } from "./stays-here.ts";

/** One tree a carry left where it stood. */
export interface TreeLeft {
	/** Where it is on the machine left, within home: `~/src/...`. */
	readonly path: string;
	/** Why it didn't go, as the carry said it there. */
	readonly why: string;
	/** The commit it stood at, where git read one in it. */
	readonly head?: string;
}

/** The trees a carry left: the first named, the rest counted. */
export interface TreesLeft {
	readonly trees: readonly TreeLeft[];
	readonly more?: number;
}

/** How many trees left are named; the rest are counted. */
const MOST_NAMED = 12;

/** The most of one tree's path, and of its why, that is said. */
const PATH_SAID = 200;
const WHY_SAID = 240;

/**
 * The most bytes the trees named take as a record writes them: home
 * reads 64 KiB of an arrival's word at most (arrival-home.ts), and
 * the two lists of what stayed of a scratch may take 48 of them
 * (scratch-goes.ts).
 */
const NAMED_BYTES = 8 * 1024;

/** How many trees left a steer names; the record names the rest. */
const MOST_TOLD = 5;

/** One tree a carry tried: what became of it, and why where it stayed. */
interface Tried {
	readonly kind: string;
	readonly path: string;
	readonly why?: string;
}

/** `all` as a record has room to name them, `uncounted` more counted. */
function namedOf(all: readonly TreeLeft[], uncounted = 0): TreesLeft {
	const trees = all.slice(0, MOST_NAMED);
	while (Buffer.byteLength(JSON.stringify(trees)) > NAMED_BYTES) trees.pop();
	const more = all.length - trees.length + uncounted;
	return more === 0 ? { trees } : { trees, more };
}

/**
 * The commit the tree at `path` stands at, or nothing where git reads
 * none there. git walks up from a folder that is no tree to one that
 * holds it, so a commit counts only where the tree git read is the
 * folder asked of.
 */
async function headAt(exec: Exec, path: string): Promise<string | undefined> {
	const said = await exec("git", [
		"-C",
		path,
		"rev-parse",
		"--show-toplevel",
		"HEAD",
	]);
	if (said.code !== 0) return undefined;
	const [top, head] = said.stdout.trim().split("\n");
	try {
		if (top === undefined || realpathSync(top) !== realpathSync(path)) {
			return undefined;
		}
	} catch {
		// A folder that can't be followed is not known to be the tree read.
		return undefined;
	}
	return head !== undefined && COMMIT.test(head) ? head : undefined;
}

/**
 * What a done file says of the trees among `trees` its carry left
 * where they stood, each named from `home` with why and the commit it
 * stood at; nothing where it left none. A tree gone from this machine
 * is left out, since nothing of it stays: a record outlives a tree
 * removed by hand, and one carry met sixteen such among eighteen
 * trees (carry-away.ts).
 */
export async function treesLeftBy(
	exec: Exec,
	trees: readonly Tried[],
	home: string,
): Promise<{ readonly treesLeft?: TreesLeft }> {
	const left: TreeLeft[] = [];
	for (const { kind, path, why } of trees) {
		if (kind === "carried" || standing(path).kind === "gone") continue;
		const head = await headAt(exec, path);
		left.push({
			path: cutMiddle(withinHome(path, home), PATH_SAID),
			why: cutWhole(oneLine(why ?? "It said no why."), WHY_SAID),
			...(head === undefined ? {} : { head }),
		});
	}
	return left.length === 0 ? {} : { treesLeft: namedOf(left) };
}

/** `value` where it names a folder within home, or whole, climbing nowhere. */
function isPlace(value: unknown): value is string {
	return (
		typeof value === "string" &&
		(value === "~" || value.startsWith("~/") || value.startsWith("/")) &&
		!value.split("/").includes("..")
	);
}

/** `text` on one line, cut to `most` by `cut`, its codes shown. */
function saidOn(
	text: string,
	most: number,
	cut: (text: string, most: number) => string,
): string {
	// Cut before it is folded: a done file may hold 64 MiB of it.
	return codesShown(cut(oneLine(text.slice(0, 4 * most)), most));
}

/**
 * What `handover` says of the trees its carry left, as an arrival
 * says it on, or nothing where it names none. Each tree in shape is
 * taken in the done file's order, its path and why cut and on one
 * line and its commit only where it is one, as many as a record has
 * room to name; one out of shape is counted with those the done file
 * only counts.
 */
export function treesLeftIn(handover: Handover): TreesLeft | undefined {
	const said = handover.treesLeft;
	if (!isRecord(said) || !Array.isArray(said.trees)) return undefined;
	const inShape: TreeLeft[] = [];
	for (const one of said.trees) {
		if (!isRecord(one)) continue;
		const { path, why, head } = one;
		if (!isPlace(path) || typeof why !== "string") continue;
		inShape.push({
			path: saidOn(path, PATH_SAID, cutMiddle),
			why: saidOn(why, WHY_SAID, cutWhole),
			...(typeof head === "string" && COMMIT.test(head) ? { head } : {}),
		});
	}
	const counted =
		typeof said.more === "number" &&
		Number.isSafeInteger(said.more) &&
		said.more >= 0
			? said.more
			: 0;
	const left = namedOf(inShape, said.trees.length - inShape.length + counted);
	return left.trees.length === 0 && left.more === undefined ? undefined : left;
}

/** How many trees `left` says were left, named or only counted. */
function countOf(left: TreesLeft): number {
	return left.trees.length + (left.more ?? 0);
}

/**
 * What an arrival says on its own streams of the trees `left` names,
 * which stay on `from`, the machine that carried it, while that
 * machine stands.
 */
export function treesLeftSaid(left: TreesLeft, from: string): string {
	const all = countOf(left);
	const named = left.trees.map(
		({ path, why, head }) =>
			`${path}${head === undefined ? "" : ` at ${head.slice(0, 12)}`} (${why})`,
	);
	const more = left.more === undefined ? [] : [`and ${left.more} more`];
	return `its carry left ${count(all, "tree")} on ${from}, which holds ${all === 1 ? "it" : "them"} while it stands: ${[...named, ...more].join("; ")}`;
}

/**
 * Tells `session`, through its steer inbox under `root`, of the trees
 * `left` names that its carry left on `from`: it alone knows whether
 * it needs one, and nothing else it reads says one is missing.
 * Answers the steer's file name.
 */
export function tellTreesLeft(
	root: string,
	session: string,
	left: TreesLeft,
	from: string,
): string {
	const all = countOf(left);
	const told = left.trees
		.slice(0, MOST_TOLD)
		.map(
			({ path, why, head }) =>
				`${path}${head === undefined ? "" : `, at commit ${head}`}: ${why}`,
		);
	const untold = all - told.length;
	const rest =
		untold > 0
			? ` And ${untold} more; its arrival's record in its quest's scratch names those its done file named (arrivals/${session}.json).`
			: "";
	return giveSteer(root, sessionAddress(session), {
		text: `This session's carry left ${count(all, "tree")} on ${from}, the machine it came from: ${all === 1 ? "it is not" : "none of them is"} on this machine. ${told.join(" ")}${rest} A tree left at a commit its origin holds is cut again here at that commit, with the \`work\` tool. What was changed in one and never committed, and a commit no remote holds, are on ${from} alone and go when that machine does: if this session needs any of it, say so now to whoever keeps ${from}, before it is stopped.`,
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
