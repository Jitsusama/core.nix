/**
 * Where an arriving carry may put a tree. A done file names each tree's
 * place, and whoever can write one could otherwise have an arrival
 * clone a repository wherever this login may write: into a folder pi
 * loads extensions from, onto the PATH, or into another tree's own
 * settings. So a place is taken only where trees and checkouts already
 * go, and everything else is refused, since the carry can't tell which
 * other folders something loads from:
 *
 * - the work broker's trees, as a tree of its own directly within them,
 *   under a name no dot hides;
 * - a folder under home's `src`, or under the folder a place's trees
 *   are reached through from a home where its config tells one
 *   ({@link checkoutRoots}), where checkouts lie, that no dot hides at
 *   any part and that lies inside no other checkout.
 *
 * A room's home has no such folders of its own: its `src` and the link
 * to its trees lead to the room's own folders, which every session
 * seated there shares, so a place under them leads out of home.
 * An arrival on a room, which names the trees folder its sessions
 * share, takes a third place there, and makes the tree itself
 * ([`room-tree.ts`](room-tree.ts)), never writing into one that stands:
 *
 * - a tree of its own directly within that folder, or the `src` of a
 *   folder there, under a name no dot hides; and a `src` only where its
 *   folder is no checkout and holds nothing else but the mark of the
 *   hypha the carry is of (tree-mark.ts), so the tree is never laid
 *   inside another session's work or under another hypha's mark.
 *
 * A machine asking what a room would take, before a carry there ends a
 * session (room-takes.ts), names neither the folders checkouts go in
 * nor a room's shared trees, which it can't see, so it judges the
 * first as its own links lead and the third by the place's name alone
 * ({@link roomSharesPlace}).
 *
 * Each is judged as its links really lead, the place's and the trees'
 * and home's alike, and a link that leads nowhere is refused, since
 * where it would lead can't be told.
 */

import { existsSync, lstatSync, readdirSync, realpathSync } from "node:fs";
import { basename, dirname, isAbsolute, join, relative, sep } from "node:path";
import { type RoomLayout, roomLayout } from "../room/layout.ts";
import { MARK, markedFor, markRefused } from "./tree-mark.ts";

/** What of a place's layout says how its trees are reached from a home. */
type Reached = Pick<RoomLayout, "link">;

/**
 * The folders under home that checkouts lie in, where a person works:
 * this package's own, and the one a place's trees are reached through
 * from a home, where its config tells one (`../workplace/room.ts`).
 */
export function checkoutRoots(layout: Reached = roomLayout()): string[] {
	const [through] = layout.link ?? [];
	return through === undefined ? ["src"] : ["src", through];
}

/** The folders under home a room takes a tree in: none, as its links leave it. */
export const ROOM_CHECKOUT_ROOTS: readonly string[] = [];

/** The name a tree takes inside its folder in a room's shared trees. */
export const ROOM_TREE = "src";

/**
 * The link under a room's home that leads into the trees its sessions
 * share, as its parts from home; nothing where the place's config
 * tells none, and no tree is then reached so.
 */
export function roomTreesLink(
	layout: Reached = roomLayout(),
): readonly string[] | undefined {
	return layout.link;
}

/**
 * Whether `named`, a place as a done file names it under home
 * (`~/LINK/app/src`), is one a room's shared trees take by its name
 * alone: a room's home reaches those trees through the link its
 * place's config tells, and takes a tree there by its name or as its
 * `src`, under a name no dot hides. What stands there on the room,
 * which may still refuse it, can't be seen from the machine a carry
 * leaves. A place that tells no link shares none so.
 */
export function roomSharesPlace(
	named: string,
	layout: Reached = roomLayout(),
): boolean {
	const link = roomTreesLink(layout);
	if (link === undefined) return false;
	const [home, ...parts] = named.split("/");
	if (home !== "~") return false;
	if (!link.every((part, at) => parts[at] === part)) return false;
	const [name, part, ...deeper] = parts.slice(link.length);
	if (name === undefined || name === "" || hidden(name)) return false;
	return part === undefined || (part === ROOM_TREE && deeper.length === 0);
}

/**
 * Where a place that is taken lies: in the work broker's trees, in the
 * folders under home that checkouts go in, or in a room's shared trees.
 */
type Lies = "broker" | "checkouts" | "room";

/**
 * A place judged: where it lies and what it is as its links lead, or
 * why no tree is put there.
 */
type Judged =
	| { readonly lies: Lies; readonly at: string }
	| { readonly refused: string };

/**
 * Why a tree may not be put at `path`, given this machine's `home`, the
 * broker's `trees`, the folders under home checkouts go in, `roots`,
 * and, on a room, the trees folder its sessions share, `room`; nothing
 * where it may.
 */
export function placeRefused(
	path: string,
	home: string,
	trees: string,
	roots: readonly string[] = checkoutRoots(),
	room?: string,
): string | undefined {
	const judged = placeJudged(path, home, trees, roots, room);
	return "refused" in judged ? judged.refused : undefined;
}

/**
 * The place `path` judged for the carry whose handover lies at `from`,
 * on a room whose sessions share the trees at `room` or on no room:
 * as {@link placeJudged} does where checkouts go by default, a marked
 * folder taken only for the hypha that carry is of.
 */
export function placedFor(
	path: string,
	home: string,
	trees: string,
	room: string | undefined,
	from?: string,
): Judged {
	const hypha = from === undefined ? undefined : markedFor(from);
	return placeJudged(path, home, trees, undefined, room, hypha);
}

/**
 * The place `path` judged as {@link placeRefused} does, saying where
 * it lies; `hypha` is the one a room's marked folder is taken for.
 */
export function placeJudged(
	path: string,
	home: string,
	trees: string,
	roots: readonly string[] = checkoutRoots(),
	room?: string,
	hypha?: string,
): Judged {
	const at = `Its done file places it at ${path}`;
	const no = (why: string): Judged => ({
		refused: `${at}, ${why}, so it isn't put there.`,
	});
	const really = asItLeads(path);
	if (really === undefined) {
		return {
			refused: `${at}, through a link that leads nowhere, so where it would go can't be told and it isn't put there.`,
		};
	}
	const broker = asItLeads(trees) ?? trees;
	if (dirname(really) === broker) {
		return hidden(basename(really))
			? no("under a hidden name in the work broker's trees")
			: { lies: "broker", at: really };
	}
	if (liesIn(really, broker)) {
		return no(
			"inside another of the work broker's trees rather than beside them",
		);
	}
	const own = asItLeads(home) ?? home;
	const inHome = liesIn(really, own);
	const shared = room === undefined ? undefined : (asItLeads(room) ?? room);
	// A place within home is home's to judge, wherever home itself lies.
	if (shared !== undefined && !inHome && liesIn(really, shared)) {
		const why = roomRefused(relative(shared, really).split(sep), shared, hypha);
		return why === undefined ? { lies: "room", at: really } : no(why);
	}
	const parts = inHome ? relative(own, really).split(sep) : [];
	const root = parts[0];
	if (parts.length < 2 || root === undefined || !roots.includes(root)) {
		return no(
			`outside the work broker's trees at ${takenAt(trees, roots, room)}`,
		);
	}
	if (parts.some(hidden)) {
		return no(
			"in a hidden folder, where a tree may be read as settings or code to load",
		);
	}
	const holder = checkoutAbove(join(own, root), parts.slice(1, -1));
	if (holder !== undefined) return no(inCheckout(holder));
	return { lies: "checkouts", at: really };
}

/** The places a tree is taken, as a refusal names them. */
function takenAt(
	trees: string,
	roots: readonly string[],
	room: string | undefined,
): string {
	const shared =
		room === undefined
			? []
			: [`a tree or its ${ROOM_TREE} in the room's shared trees at ${room}`];
	if (roots.length === 0) {
		return shared.length === 0
			? `${trees}, the one place a room takes a tree`
			: [trees, ...shared].join(" and ");
	}
	const checkouts = `the folders checkouts go in, ${roots.map((one) => `~/${one}`).join(" and ")}`;
	return [[trees, ...shared].join(", "), checkouts].join(" and ");
}

/** Why a place lies inside the checkout at `holder`. */
function inCheckout(holder: string): string {
	return `inside the checkout at ${holder}, where a tree may be read as its settings or code`;
}

/**
 * Why a room's shared trees at `shared` take no tree at `parts` within
 * them; nothing where they do. A `src` is taken only in a folder that
 * is no checkout and holds nothing but it and the mark of `hypha`,
 * the one the carry is of: anything else there may be another
 * session's, which a tree beside it would be laid inside, and a
 * folder marked as another hypha's is that hypha's to cut in. An
 * arrival makes its clone in a folder of the room's own, so one lying
 * here is no arrival's.
 */
function roomRefused(
	parts: readonly string[],
	shared: string,
	hypha: string | undefined,
): string | undefined {
	const [name, part] = parts;
	if (name === undefined || hidden(name)) {
		return "under a hidden name in the room's shared trees";
	}
	if (parts.length === 1) return undefined;
	if (parts.length > 2 || part !== ROOM_TREE) {
		return `inside a folder of the room's shared trees, not a tree there or its ${ROOM_TREE}`;
	}
	const folder = join(shared, name);
	if (existsSync(join(folder, ".git"))) return inCheckout(folder);
	const holds = entriesOf(folder);
	if (holds === undefined) {
		return "in what can't be read as a folder, so what it holds can't be told";
	}
	const other = holds.find((entry) => entry !== ROOM_TREE && entry !== MARK);
	if (other !== undefined) {
		return `in a folder that already holds ${other}, which may be another session's`;
	}
	return holds.includes(MARK) ? markRefused(folder, hypha) : undefined;
}

/**
 * What `folder` holds, none where it isn't there yet; nothing where it
 * is no folder or can't be read.
 */
function entriesOf(folder: string): readonly string[] | undefined {
	try {
		return readdirSync(folder);
	} catch (error) {
		return (error as NodeJS.ErrnoException).code === "ENOENT" ? [] : undefined;
	}
}

/** Whether a part of a path is hidden by its leading dot. */
function hidden(part: string): boolean {
	return part.startsWith(".");
}

/** Whether `path` lies strictly inside `folder`, both as written. */
function liesIn(path: string, folder: string): boolean {
	const between = relative(folder, path);
	return !(
		between === "" ||
		between === ".." ||
		between.startsWith(`..${sep}`) ||
		isAbsolute(between)
	);
}

/**
 * The first folder below `root`, along `between`, that holds a `.git`
 * and so is a checkout or a tree already; nothing where none does.
 */
function checkoutAbove(
	root: string,
	between: readonly string[],
): string | undefined {
	let folder = root;
	for (const part of between) {
		folder = join(folder, part);
		if (existsSync(join(folder, ".git"))) return folder;
	}
	return undefined;
}

/**
 * `path` past every link in the part of it that stands, the rest as
 * written; nothing where what stands is a link that leads nowhere.
 */
function asItLeads(path: string): string | undefined {
	const rest: string[] = [];
	let at = path;
	while (!stands(at) && dirname(at) !== at) {
		rest.unshift(basename(at));
		at = dirname(at);
	}
	try {
		return join(realpathSync(at), ...rest);
	} catch {
		return undefined;
	}
}

/** Whether anything, a link that leads nowhere included, stands at `path`. */
function stands(path: string): boolean {
	try {
		lstatSync(path);
		return true;
	} catch {
		return false;
	}
}
