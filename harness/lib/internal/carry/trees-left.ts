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
 * arrival keeps that in its record, says it home where it came
 * whole, and tells the session it placed.
 *
 * A session that carries itself is told of its trees on no branch
 * before it leaves, in the conversation it takes (stays-unsaid.ts).
 * What this adds is the session no pi runs as it is carried, a tree
 * refused during the carry, the trees a quest's own carry left, and
 * a record and a line for whoever reads the arrival.
 *
 * A done file lies where a fenced command can write one, and a steer
 * is signed as the machine's. So its word is taken only as far as it
 * is in shape, each path and why on one line and cut, a commit only
 * where it is one, the first few named and the rest counted up to a
 * bound; and the steer says each path and why inside quotes they
 * can't close, as the done file's own words that nothing checked,
 * so a sentence written there reads as no instruction of the
 * machine's.
 *
 * What it doesn't do: carry such a tree, or say whether anything in
 * it was changed, which the carry doesn't look at; name a tree that
 * is gone from the machine left, of which nothing stays; tell a
 * session whose log wasn't placed, whose arrival didn't end whole,
 * or whose copy here may answer its address, each of which reads
 * its arrival's record; remember that it told, so a whole arrival
 * started again for the same carry tells again; or say anything
 * where a quest's own carry took no tree, which writes no done file.
 */

import { realpathSync } from "node:fs";
import type { Exec } from "../../core/exec/index.ts";
import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import {
	codesShown,
	cutMiddle,
	cutWhole,
	oneLine,
	plainQuotes,
} from "../../mesh/one-line.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { isRecord } from "../record.ts";
import { COMMIT, type Handover, isPlace, withinHome } from "./handover.ts";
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

/**
 * The most trees that are counted without being named. A carry is
 * given tens of trees, and a done file's count is its own word: past
 * this it would have the machine say a figure no carry could leave.
 */
const MOST_COUNTED = 9999;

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
	const more = Math.min(MOST_COUNTED, all.length - trees.length + uncounted);
	return more === 0 ? { trees } : { trees, more };
}

/**
 * The commit the tree at `path` stands at, or nothing where git reads
 * none there. git walks up from a folder that is no tree to one that
 * holds it, so a commit counts only where the tree git read is the
 * folder asked of.
 */
async function headAt(exec: Exec, path: string): Promise<string | undefined> {
	try {
		const said = await exec("git", [
			"-C",
			path,
			"rev-parse",
			"--show-toplevel",
			"HEAD",
		]);
		if (said.code !== 0) return undefined;
		const [top, head] = said.stdout.trim().split("\n");
		if (top === undefined || realpathSync(top) !== realpathSync(path)) {
			return undefined;
		}
		return head !== undefined && COMMIT.test(head) ? head : undefined;
	} catch {
		// A carry never stops for what it says: by now every tree is
		// staged, and a git that can't be asked, or a folder that can't
		// be followed, only leaves a tree named without its commit.
		return undefined;
	}
}

/**
 * What a done file says of the trees among `trees` its carry left
 * where they stood, each named from `home` with why and the commit it
 * stood at; nothing where it left none. A tree gone from this machine
 * is left out, since nothing of it stays: a record outlives a tree
 * removed by hand, and one carry met sixteen such among eighteen
 * trees (carry-away.ts). Git is asked only of the trees that are
 * named, and the rest are counted: one carry was given 87 trees on no
 * branch, and on a room each asking also reads the tree's settings.
 */
export async function treesLeftBy(
	exec: Exec,
	trees: readonly Tried[],
	home: string,
): Promise<{ readonly treesLeft?: TreesLeft }> {
	const left: TreeLeft[] = [];
	let unasked = 0;
	for (const { kind, path, why } of trees) {
		if (kind === "carried" || standing(path).kind === "gone") continue;
		if (left.length === MOST_NAMED) {
			unasked += 1;
			continue;
		}
		const head = await headAt(exec, path);
		left.push({
			path: cutMiddle(withinHome(path, home), PATH_SAID),
			why: cutWhole(oneLine(why ?? "It said no why."), WHY_SAID),
			...(head === undefined ? {} : { head }),
		});
	}
	return left.length === 0 ? {} : { treesLeft: namedOf(left, unasked) };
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
 * only counts. A path is judged as it was written and again as it is
 * said, since folding or cutting one can leave it climbing. One the
 * done file also hands the arrival as carried is taken for none: the
 * arrival has placed it by now, and would say it brought none.
 */
export function treesLeftIn(handover: Handover): TreesLeft | undefined {
	const said = handover.treesLeft;
	if (!isRecord(said) || !Array.isArray(said.trees)) return undefined;
	const brought = new Set(handover.trees.map(({ path }) => path));
	const inShape: TreeLeft[] = [];
	let came = 0;
	for (const one of said.trees) {
		// The rest are only counted, so none of them is folded: a done
		// file may hold millions.
		if (inShape.length === MOST_NAMED) break;
		if (!isRecord(one)) continue;
		const { path, why, head } = one;
		if (!isPlace(path) || typeof why !== "string") continue;
		if (brought.has(path)) {
			came += 1;
			continue;
		}
		const place = saidOn(path, PATH_SAID, cutMiddle);
		if (!isPlace(place)) continue;
		inShape.push({
			path: place,
			why: saidOn(why, WHY_SAID, cutWhole),
			...(typeof head === "string" && COMMIT.test(head) ? { head } : {}),
		});
	}
	const counted =
		typeof said.more === "number" &&
		Number.isSafeInteger(said.more) &&
		said.more >= 0
			? Math.min(said.more, MOST_COUNTED)
			: 0;
	const left = namedOf(
		inShape,
		said.trees.length - inShape.length - came + counted,
	);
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
	const which =
		named.length === 0
			? "its done file names none of them in a shape that can be said on"
			: [...named, ...more].join("; ");
	return `its carry left ${count(all, "tree")} on ${from}, which holds ${all === 1 ? "it" : "them"} while it stands: ${which}`;
}

/** `text` inside quotes it can't close, as words another wrote. */
function quoted(text: string): string {
	return `"${plainQuotes(text)}"`;
}

/**
 * Tells `session`, through its steer inbox under `root`, of the trees
 * `left` names that its carry left on `from`: it alone knows whether
 * it needs one, and nothing else it reads says one is missing. What
 * it says is the done file's word, and said as that: the arrival
 * looked at no path here, so it says only that the carry brought
 * none, and each path and why is quoted. `record` is where the
 * arrival's record lies, where one was written, which names those
 * the steer only counts. Answers the steer's file name.
 */
export function tellTreesLeft(
	root: string,
	session: string,
	left: TreesLeft,
	from: string,
	record?: string,
): string {
	const all = countOf(left);
	const told = left.trees
		.slice(0, MOST_TOLD)
		.map(
			({ path, why, head }) =>
				`${quoted(path)}${head === undefined ? "" : ` at commit ${head}`}, because ${quoted(why)}`,
		);
	const untold = all - told.length;
	const kept =
		record === undefined
			? ""
			: `; its arrival's record names those its done file named, ${quoted(oneLine(record))}`;
	const which =
		told.length === 0
			? "It names none of them in a shape that can be said on."
			: `In the done file's own words, which nothing here checked: ${told.join("; ")}.${untold > 0 ? ` And ${untold} more${kept}.` : ""}`;
	return giveSteer(root, sessionAddress(session), {
		text: `Its done file says this session's carry left ${count(all, "tree")} on ${from}, the machine it came from, and ${all === 1 ? "didn't bring it here" : "brought none of them here"}. ${which} A tree left at a commit its origin holds can be cut again here at that commit, with the \`work\` tool. What was changed in one and never committed, and a commit no remote holds, are on ${from} alone and go when that machine does: if this session needs any of it, say so now to whoever keeps ${from}, before it is stopped.`,
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
