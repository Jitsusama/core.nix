/**
 * How a place lays out its cloud machines, as the home folder's own
 * config tells it:
 *
 *     "room": {
 *       "root": "/ABSOLUTE/PATH",
 *       "store": "NAME.git",
 *       "repositories": ["PATH/UNDER/ROOT"],
 *       "machines": "OPENING-OF-EACH-NAME-",
 *       "link": "PATH/UNDER/HOME"
 *     }
 *
 * A cloud machine keeps what every session seated on it shares under
 * one root: a bare repository whose objects its trees borrow, which
 * marks the machine as one, each repository's checkout under `src`
 * and the trees its sessions cut under `trees`. Those two folders are
 * this package's own to name. The root, the bare repository's name and
 * any further folders whose repositories pi's git accepts there are a
 * place's, so they are told here. So is how a place names its cloud
 * machines: the opening every one's name has, by which a machine is
 * known as one from afar. A place that tells none has no machine known
 * so by its name. And so is the path under each home folder by which
 * the trees are reached: on a cloud machine a link into the trees
 * under the root, on a person's machine the folder of the same name
 * that holds such trees and, beside them, the checkouts they are cut
 * from. A place that tells none has no trees reached so from a home.
 *
 * What reads it decides where a lane's trees go, which folder every
 * fence on the machine keeps read-only and which repositories pi's git
 * runs in, so it is read from the home folder's own config alone
 * (`own-config.ts`), which no fenced command writes, and each part is
 * held to a shape that names no folder outside the root: a root is an
 * absolute path of plain parts, the store one plain name, and each
 * further folder a path of plain parts under the root. The path from a
 * home is two plain parts or more, none hidden by a dot: a carry lays a
 * tree in the folder the first names, so one part alone would name
 * home itself, and a hidden folder holds settings.
 *
 * Where the root lies is the config's writer's to say, and it is the
 * folder itself, by no link. A root fenced commands can write under
 * would let one lay the mark and have the machine read as a cloud one;
 * that gives a repository there only what a cloud machine's get, pi's
 * git with its hooks and settings off, and keeps one more folder
 * read-only. Every machine of a place tells the same layout: a start
 * asked on one machine names the folders of the cloud machine it goes
 * to by its own config.
 */

import type { ConfigLoadResult } from "../config/loader.ts";
import { isRecord } from "../record.ts";
import type { KeyRead, KeyUnread, SettledKey } from "./workplace.ts";
import { meant, settledOne, whyKeyUnread } from "./workplace.ts";

const KEY = "room";

/** A cloud machine's layout, as a config tells it. */
export interface RoomTold {
	/** The folder everything the machine's sessions share lies under. */
	readonly root: string;
	/** The bare repository under the root whose objects mark the machine. */
	readonly store: string;
	/**
	 * The folders under the root, beside this package's own two, whose
	 * repositories pi's git accepts, each as its parts from the root.
	 */
	readonly repositories: readonly (readonly string[])[];
	/** The opening every cloud machine's name has, where the place tells one. */
	readonly machines?: string;
	/**
	 * The path under each home folder by which the trees are reached, as
	 * its parts from home, where the place tells one.
	 */
	readonly link?: readonly string[];
}

/** One part of a path: a plain name, and neither of the two dot parts. */
const PART = /^(?!\.{1,2}$)[A-Za-z0-9._-]{1,64}$/;

/** The most parts a root, or a folder under it, is told in. */
const MOST_PARTS = 16;

/** The most further folders a config tells. */
const MOST_REPOSITORIES = 8;

/** The folders under a root this package names itself, which no store is. */
const OWN_FOLDERS: ReadonlySet<string> = new Set(["src", "trees"]);

/** The opening of a machine's name: lower-case, and whole to its hyphen. */
const OPENING = /^[a-z0-9][a-z0-9-]{0,62}-$/;

/** The shape the key is read in, in words a model may read. */
const ROOM_RULE = `a set holding root, an absolute path of 1 to ${MOST_PARTS} plain parts (letters, digits, dots, hyphens and underscores, none of them . or ..) with no slash at its end, store, one such part that is neither src nor trees, and at most repositories, a list of up to ${MOST_REPOSITORIES} paths of such parts with no slash at either end, none opening with the store, and at most machines, the opening every cloud machine's name has, of 2 to 64 lower-case letters, digits and hyphens, a letter or digit first and a hyphen last, and at most link, the path under each home folder by which the trees are reached, of 2 to ${MOST_PARTS} such parts, none opening with a dot, with no slash at either end`;

/** The plain parts of `path`, or nothing where it isn't made of them. */
function partsOf(path: string): readonly string[] | undefined {
	const parts = path.split("/");
	return parts.length <= MOST_PARTS && parts.every((part) => PART.test(part))
		? parts
		: undefined;
}

/** The root as it is told, or nothing where it isn't in shape. */
function rootOf(value: unknown): string | undefined {
	if (typeof value !== "string" || !value.startsWith("/")) return undefined;
	return partsOf(value.slice(1)) === undefined ? undefined : value;
}

/** The store's name as it is told, or nothing where it isn't in shape. */
function storeOf(value: unknown): string | undefined {
	return typeof value === "string" &&
		PART.test(value) &&
		!OWN_FOLDERS.has(value)
		? value
		: undefined;
}

/** The further folders as they are told, none where the key is left out. */
function repositoriesOf(
	value: unknown,
	store: string,
): readonly (readonly string[])[] | undefined {
	if (value === undefined) return [];
	if (!Array.isArray(value) || value.length > MOST_REPOSITORIES) {
		return undefined;
	}
	const folders: (readonly string[])[] = [];
	for (const each of value) {
		const parts = typeof each === "string" ? partsOf(each) : undefined;
		if (parts === undefined || parts[0] === store) return undefined;
		folders.push(parts);
	}
	return folders;
}

/** The path from a home as it is told, or nothing where it isn't in shape. */
function linkOf(value: unknown): readonly string[] | undefined {
	const parts = typeof value === "string" ? partsOf(value) : undefined;
	return parts !== undefined &&
		parts.length >= 2 &&
		parts.every((part) => !part.startsWith("."))
		? parts
		: undefined;
}

/** The key as `section` tells it. */
function roomIn(section: Record<string, unknown>): KeyRead<RoomTold> {
	if (Object.keys(section).some((key) => meant(KEY, key))) {
		return { ok: false };
	}
	const { room } = section;
	if (room === undefined) return { ok: true, value: undefined };
	if (!isRecord(room)) return { ok: false };
	const known = new Set(["root", "store", "repositories", "machines", "link"]);
	if (Object.keys(room).some((key) => !known.has(key))) return { ok: false };
	const root = rootOf(room.root);
	const store = storeOf(room.store);
	if (root === undefined || store === undefined) return { ok: false };
	const repositories = repositoriesOf(room.repositories, store);
	const { machines } = room;
	if (repositories === undefined) return { ok: false };
	if (machines !== undefined && !opens(machines)) return { ok: false };
	const link = room.link === undefined ? undefined : linkOf(room.link);
	if (room.link !== undefined && link === undefined) return { ok: false };
	return {
		ok: true,
		value: {
			root,
			store,
			repositories,
			...(machines === undefined ? {} : { machines }),
			...(link === undefined ? {} : { link }),
		},
	};
}

/** Whether `value` is an opening of machines' names, in shape. */
function opens(value: unknown): value is string {
	return typeof value === "string" && OPENING.test(value);
}

/** The layout as `loaded`, the home folder's own config, settles it. */
export function settledRoom(loaded: ConfigLoadResult): SettledKey<RoomTold> {
	return settledOne(loaded, roomIn);
}

/** Why the config left the layout unread, in fixed words. */
export function whyNoRoom(how: KeyUnread, config?: string): string {
	return whyKeyUnread(how, KEY, ROOM_RULE, config);
}
