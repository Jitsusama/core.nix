/**
 * The links on the way to the home folder's own package config, and
 * the one rule for which of them a reading can't be trusted through.
 *
 * The fence keeps the home's settings entry read-only whole, and not
 * where a link in it leads. So a config reached through a link that
 * leaves the entry, comes back to it by a second link, climbs back out
 * of a folder it names or leads nowhere may be a file a fenced command
 * wrote, or one it can lay. Two readers hold to this rule: the fence's
 * reader of the places a machine hides (`../fence/fence-hidden.ts`),
 * which refuses every fenced run, and the reader of the change host
 * and the key's command (`own-config.ts`), which tells nothing.
 */

import { lstatSync, readlinkSync, realpathSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";

/** The home folder's entry the fence keeps read-only whole, the config in it. */
export const SETTINGS = ".config";

/** What mends a link that leads nowhere, or can't be followed. */
const LINK_OR_PLACE =
	"Take the link away, or lay a plain file or folder in its place.";

/** What mends a link a config can't be trusted through. */
const PLAIN_OR_GONE = `Make the config a plain file in plain folders under the home folder's own ${SETTINGS}, reading it first since a command may have written it, or take the config away from where the link leads, and the link with it where a switch writes this machine's settings, since it may write the config there again.`;

/** What the walk for links on the way to a config asks of a disk. */
export interface LinkReader {
	/** Where the link at `path` points, as written; nothing where no link is there. */
	readonly pointsTo: (path: string) => string | undefined;
	/** Where `path` leads through every link; it throws as `realpathSync` does. */
	readonly leads: (path: string) => string;
	/** Whether anything stands at `path`, every link followed, or that can't be told. */
	readonly stands: (path: string) => boolean;
}

/** A link on the way to a config that it can't be trusted through. */
export interface Strayed {
	/** The link itself, which is what to mend. */
	readonly at: string;
	/** What it does, as a refusal says it. */
	readonly does: string;
	/** What mends it. */
	readonly mend: string;
}

/**
 * Whether a link's target, as written, climbs back with `..` out of a
 * folder it names. Such a target reads as the place its steps cancel
 * to, but leads wherever that folder does, and the folder may be a
 * link. A climb from where the link itself lies names no folder, so
 * it is as it reads.
 */
function climbsBack(to: string): boolean {
	let named = false;
	for (const step of to.split(sep)) {
		if (step === "..") {
			if (named) return true;
		} else if (step !== "" && step !== ".") {
			named = true;
		}
	}
	return false;
}

/** Whether `path` lies in the folder `folder`, the folder itself not counted. */
function liesIn(path: string, folder: string): boolean {
	const from = relative(folder, path);
	return (
		from !== "" &&
		from !== ".." &&
		!from.startsWith(`..${sep}`) &&
		!isAbsolute(from)
	);
}

/**
 * Whether anything stands at `path`, every link followed; one that
 * can't be told stands, so it is judged rather than let by.
 */
function standsAt(path: string): boolean {
	try {
		statSync(path);
		return true;
	} catch (error) {
		const code = (error as NodeJS.ErrnoException).code;
		return code !== "ENOENT" && code !== "ENOTDIR";
	}
}

/** The links on the way to a config, as the disk itself has them. */
export const LINKS_ON_DISK: LinkReader = {
	pointsTo: (path) => {
		try {
			return lstatSync(path).isSymbolicLink() ? readlinkSync(path) : undefined;
		} catch {
			return undefined;
		}
	},
	leads: (path) => realpathSync(path),
	stands: standsAt,
};

/**
 * The first link, from the config at `path` up to `home`, that leads
 * nowhere, can't be followed, or, where a config is there, leads out
 * of the home's settings or on through a second link. The loader
 * reads a file that isn't there as a machine naming nothing, which a
 * link left behind isn't: it was meant. And the fence keeps the
 * settings entry, not where a link in it leads, so a config read
 * through a link out of it is one a command may have written; with
 * none there, nothing is read and nothing can be taken away. A link is
 * judged by each step it takes, not by its end alone: one that
 * reaches the settings again by way of a second link rests on that
 * link, which may lie where a command writes, so only a link that
 * points straight at a place in the settings passes, and one whose
 * target climbs back out of a folder it names doesn't: its steps
 * cancel as written, and not on a disk where that folder is a link.
 * Both are spelt
 * as they resolve, so a home named with a closing stroke is walked as
 * any other, and a home that is the disk's top is walked too. `stood`
 * says a config was there whatever the disk says now: one a read just
 * found may be gone again by this look.
 */
export function strayedLink(
	path: string,
	home: string,
	links: LinkReader = LINKS_ON_DISK,
	stood = false,
): Strayed | undefined {
	const root = resolve(home);
	const there = stood || links.stands(path);
	let real: string;
	try {
		real = links.leads(root);
	} catch {
		// No home folder, so no link in it.
		return undefined;
	}
	const kept = join(real, SETTINGS);
	for (let at = resolve(path); liesIn(at, root); at = dirname(at)) {
		const to = links.pointsTo(at);
		if (to === undefined) continue;
		let led: string;
		let straight: string;
		try {
			led = links.leads(at);
			straight = resolve(links.leads(dirname(at)), to);
		} catch (error) {
			const gone = (error as NodeJS.ErrnoException).code === "ENOENT";
			return {
				at,
				does: gone ? "leads nowhere" : "can't be followed",
				mend: LINK_OR_PLACE,
			};
		}
		if (!there) continue;
		if (led !== kept && !liesIn(led, kept)) {
			return {
				at,
				does: `leads out of the home folder's ${SETTINGS}, where the fence keeps nothing from a command`,
				mend: PLAIN_OR_GONE,
			};
		}
		if (climbsBack(to)) {
			return {
				at,
				does: 'climbs back with ".." out of a folder it names, which may be a link lying where the fence keeps nothing from a command',
				mend: PLAIN_OR_GONE,
			};
		}
		// A target written from the home as it is spelt names the same
		// place as one written from where the home leads.
		const spelt =
			straight === root || liesIn(straight, root)
				? join(real, relative(root, straight))
				: straight;
		if (spelt !== led) {
			return {
				at,
				does: `reaches the home folder's ${SETTINGS} through a second link, which may lie where the fence keeps nothing from a command`,
				mend: PLAIN_OR_GONE,
			};
		}
	}
	return undefined;
}
