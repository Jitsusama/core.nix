/**
 * How a carry that went says which trees it left on the machine it
 * left: on the session's screen where it has one, and on standard
 * error where no screen took them or the pi is a host, whose journal
 * outlasts the session. A tree left behind is said somewhere that
 * stays, or its work is found only by reading the machine by hand.
 * A path is written with its breaks as codes and a why on one line,
 * since either may hold a file's name: each tree is one line. A tree
 * that went without some of its other local branches is said the
 * same way, with which stayed (branches-along.ts), since they stay
 * here as a tree left behind does. A tree the leaving took away
 * (harness/lib/internal/carry/given-back.ts) is said beside them, in
 * words of its own: its folder is gone from under a session that may
 * still name it, and only a state file said so.
 */

import { codesShown, oneLine } from "../../mesh/one-line.ts";
import type { SettleLine } from "./settle.ts";
import type { TreeCarried } from "./tree-away.ts";

/** A tree a carry left here, and why. */
export interface Stayed {
	readonly path: string;
	readonly why: string;
	/** Set of one that neither went nor stayed: the leaving removed it. */
	readonly letGo?: true;
}

/** Why a tree was removed at a leaving, and where its work is. */
const LET_GO =
	"This machine removed it and carried it no further, since the session released it on the machine it came back from; its branch is kept in its repository on this machine, where the work tool cuts a tree of it again.";

/** What a carry answers, as much of it as saying what stayed needs. */
export interface CarriedSaid {
	readonly trees: readonly TreeCarried[];
	/** What the settle said of each tree the session gave back. */
	readonly released?: readonly SettleLine[];
}

/**
 * What of its trees a carry left here: each it refused or skipped,
 * with why, and each that went without some of its other local
 * branches, with which; then each the leaving removed. One the
 * settle kept goes with the carry as any tree does, so it is none of
 * these.
 */
export function stayedOf({ trees, released = [] }: CarriedSaid): Stayed[] {
	const stayed = trees.flatMap((one) => {
		if (one.kind !== "carried") return [{ path: one.path, why: one.why }];
		const others = one.tree.others?.stayed;
		return others === undefined
			? []
			: [{ path: one.path, why: `It went, but ${others}` }];
	});
	const gone = released.flatMap((line) =>
		line.kind === "tree" && line.did === "let go"
			? [{ path: line.path, why: LET_GO, letGo: true as const }]
			: [],
	);
	return [...stayed, ...gone];
}

/** What the screen is told of a carry to `to` with `stayed`. */
function shown(to: string, stayed: readonly Stayed[]): string {
	const stay = stayed.filter((one) => one.letGo === undefined);
	const gone = stayed.filter((one) => one.letGo);
	const lines = stay.map(
		(one) => `${codesShown(one.path)}: ${oneLine(one.why)}`,
	);
	const first =
		stay.length === 0
			? `Carried to ${to}.`
			: `Carried to ${to}, but these trees stay here:\n${lines.join("\n")}`;
	if (gone.length === 0) return first;
	const paths = gone.map((one) => codesShown(one.path)).join("\n");
	return `${first}\nThis machine removed these trees and carried them no further, since the session released each on the machine it came back from. Each one's branch is kept in its repository on this machine, where the work tool cuts a tree of it again:\n${paths}`;
}

/** A session's screen, as much of it as saying what stayed needs. */
export interface Screen {
	readonly hasUI: boolean;
	readonly ui: {
		readonly notify: (text: string, kind: "warning") => void;
	};
}

/**
 * Tells the session's screen which trees its carry to `to` left here
 * and which its leaving removed, answering whether it took them: not where it has none, nor where it
 * throws. Its done file is written by now, so the carry went: a stale
 * screen that threw past here would report it as refused, and let a
 * second carry write its work again.
 */
export function saidOnScreen(
	screen: Screen,
	to: string,
	stayed: readonly Stayed[],
): boolean {
	try {
		if (!screen.hasUI) return false;
		screen.ui.notify(shown(to, stayed), "warning");
		return true;
	} catch {
		// The screen is gone with its context, so it took nothing.
		return false;
	}
}

/**
 * Says on standard error, as `who`, which trees `id`'s carry to `to`
 * left here or its leaving removed. A line a tree, each naming the
 * carry and the session,
 * since a journal is searched by the line; a path is written with its
 * breaks as codes and a why on one line, so neither forges a line of
 * another session's.
 */
export function saidUnseen(
	who: string,
	id: string,
	to: string,
	stayed: readonly Stayed[],
): void {
	for (const one of stayed) {
		const what = one.letGo
			? "and this tree is gone from here"
			: "but this tree stays here";
		try {
			process.stderr.write(
				`${who}: ${id}: Carried to ${oneLine(to)}, ${what}: ${codesShown(one.path)}: ${oneLine(one.why)}\n`,
			);
		} catch {
			// Standard error is closed; the carry went either way.
		}
	}
}
