/**
 * What in the home folder runs code as the person later, which the
 * agent fence (`fence.ts`) keeps read-only inside: the settings and
 * startup files, programs' entries whose settings name a command, the
 * caches within them it binds back writable, and the programs it gives
 * a home of their own. Kept apart from the fence's mounts, since this
 * list grows with each program found reading such a file, and the
 * mounts change only with how bubblewrap is driven.
 */

import { isAbsolute, join, relative, sep } from "node:path";
import { type RoomLayout, roomBefore, roomLayout } from "../room/layout.ts";
import { FENCE_HIDDEN, hiddenHome, machineHidden } from "./fence-hidden.ts";
import { FENCE_FOLDER, READ_ONLY } from "./fence-read-only.ts";
import {
	NAMED_HOME_DEPTH,
	namedRepositoryHomes,
} from "./fence-repository-homes.ts";

/**
 * The start of the names of the home folder's files that run code as
 * the person later and are named for the machine: zsh's completion
 * dump and its compiled copy, which every new shell's `compinit -C`
 * sources without checking.
 */
const READ_ONLY_NAMED = [".zcompdump"] as const;

/**
 * Programs' caches within a read-only entry, bound back writable: the
 * entry's settings run code, but a cache only saves a call. A folder
 * among them (a trailing `/`) is made before the fence, whose entry
 * holding it is read-only inside, when that entry is there.
 */
const CACHES_WITHIN = [
	".kube/cache/",
	".kube/http-cache/",
	".bundle/cache/",
] as const;
// Not GKE's token cache nor aws's SSO and CLI caches: each holds a token
// of the person's own cloud login, which the fence never hands in, so
// they are hidden (data/fence-hidden.json, ISXEG8, 21 November).

/**
 * The programs given a home of their own in the fence's folder
 * (`fenceFolders`) rather than theirs in the home folder, read-only inside, since they write
 * there as they work: cargo's registry and gradle's caches. The
 * person's cargo settings still apply, read as an ancestor's, and
 * cargo's home starts with copies of what the person's cargo fetched
 * (`fence-seed.ts`).
 */
export const OWN_HOMES = [
	["CARGO_HOME", "cargo"],
	["GRADLE_USER_HOME", "gradle"],
] as const;

/**
 * Where the agent fence keeps what its commands write as their own:
 * `homes`, where each of `OWN_HOMES` lives, and `gcloud`, each session's
 * settings folder. They lie apart from the strict sandbox's folders
 * (`../sandbox/strict-rules.ts`), which strict commands can write: cargo
 * reads its settings from its home and gradle runs the scripts in its
 * own, so a strict command, which reads a stranger's text, could
 * otherwise leave a program the fence's next cargo or gradle would run.
 */
export function fenceFolders(home: string): {
	homes: string;
	gcloud: string;
} {
	return {
		homes: join(home, FENCE_FOLDER, "homes"),
		gcloud: join(home, FENCE_FOLDER, "gcloud"),
	};
}

/** Each of `CACHES_WITHIN` in the home folder `home`. */
export function cachesWithin(home: string): string[] {
	return CACHES_WITHIN.map((cache) => join(home, cache.replace(/\/$/, "")));
}

/**
 * The hidden folders that lie within a deeper read-only path: what a
 * program outside every fence makes there as it first writes, as the
 * person's portal does for what he types at its line. A hidden folder
 * not there as a command starts isn't emptied for it, so one made
 * while the command runs would be read from then on. The rule is where
 * a folder lies, so the host's raw heap snapshots and any folder a
 * machine's own rows hide there ride it beside the portal's two, made
 * at a first write outside every fence as well. A
 * hidden folder under a top-level read-only entry (a key ring's, a
 * cloud tool's, a browser's profile) is left out and stays open to the
 * same late making: nothing was read of what each of those programs
 * takes an empty folder found there to mean.
 */
function hiddenWithin(hidden: readonly string[]): string[] {
	return hidden.filter(
		(entry) =>
			entry.endsWith("/") &&
			READ_ONLY.some(
				(path) => path.includes("/") && entry.startsWith(`${path}/`),
			),
	);
}

/**
 * The folders made before the fence, in the home folder `home`, where
 * their top entry is there: each deeper read-only path, each hidden
 * folder within one, and each folder among the caches. Inside, nothing
 * could make one, so a read-only path not yet there could otherwise be
 * made by a command, a hidden folder made outside meanwhile would be
 * read, and aws fails rather than skip a cache it can't write. `hidden`
 * is the fence's list, the machine's own rows with it, read from its
 * config where it isn't handed.
 */
export function foldersMadeFirst(
	home: string,
	hidden: readonly string[] = hiddenHome(machineHidden(home)),
): string[] {
	return [
		...READ_ONLY.filter((path) => path.includes("/")),
		...hiddenWithin(hidden),
		...CACHES_WITHIN.filter((cache) => cache.endsWith("/")),
	].map((path) => join(home, path.replace(/\/$/, "")));
}

/**
 * The package's own folder rows made before the fence as a machine's
 * are (`rowsMadeFirst`), each lying where a command may write: the
 * folder the person's sites' server keeps its word in. Absent as a
 * fence is laid, a command could make it, or a link in its place for
 * the server to write its word through, and a folder made after a
 * command began isn't emptied in it. Made first it is emptied and
 * sealed in each fence laid after, where no command writes, links,
 * removes or renames it. It rests on what its program does, as a machine's row
 * does (`fence-hidden.ts`): the server takes a folder found empty as
 * its own, writes every byte inside it and never removes or renames
 * it, and names it from the home folder wherever `XDG_STATE_HOME`
 * points, by its owner's word on 16 December 2026, which nothing
 * here checks. The cost is an empty folder, the person's alone, on a
 * machine no such server runs on. Not closed by the making: a file or
 * a link a command laid at its name before any fence made it stands,
 * and the row then hides nothing, or what the link leads to; unlike a
 * machine's row, no reading refuses it, so the server is left to
 * refuse what isn't a folder there. Nor is it made in a home whose
 * state, or the folder above that, is a link: there a command may
 * make it or lay a link at its name at any time, as it writes the
 * rest of that state. Only the agent fence on Linux and both kinds
 * on a Mac make it; a strict command on Linux writes no state, so
 * lays nothing there. Every other folder of the
 * package's list is left to its program: nothing was read of what
 * each takes an empty folder found there to mean.
 */
const PACKAGE_ROWS_MADE_FIRST: readonly string[] = [
	".local/state/local-sites-word/",
];

/**
 * The folder rows made before the fence, lying where a command may
 * write: the machine's own, those of `hidden` the package's list
 * doesn't name, and the package's that `PACKAGE_ROWS_MADE_FIRST`
 * names, below a hidden
 * entry of the home folder and outside every read-only path. A row at
 * the home's top, or in an entry the person browses, is left: the home
 * is read-only to a command, and a browsed entry to every session but
 * the one working in it. A row's place not yet there is otherwise a
 * command's to make: a file there, or a link, at a machine's row
 * stops every fenced session until it is taken away outside the fence
 * (`fence-hidden.ts`), and a folder made after a command began isn't
 * emptied in it. Each is made before the fence where the folder above
 * it stands, and no higher, so the person who named the row has the
 * one empty folder of it and none of a path he didn't lay. A row
 * within a read-only path is left as `hiddenWithin` leaves it: no
 * command writes there.
 */
export function rowsMadeFirst(
	home: string,
	hidden: readonly string[] = hiddenHome(machineHidden(home)),
): string[] {
	return hidden
		.filter((entry) => {
			const parts = entry.split("/");
			const top = parts[0] ?? "";
			return (
				entry.endsWith("/") &&
				parts.length > 2 &&
				top.startsWith(".") &&
				(!FENCE_HIDDEN.home.includes(entry) ||
					PACKAGE_ROWS_MADE_FIRST.includes(entry)) &&
				!readOnlyEntry(top) &&
				!READ_ONLY.some((path) => entry.startsWith(`${path}/`))
			);
		})
		.map((entry) => join(home, entry.slice(0, -1)));
}

/** Whether the home folder's entry `entry` is one `READ_ONLY` names, whole or by the start of its name. */
export function readOnlyEntry(entry: string): boolean {
	return (
		READ_ONLY.some((path) => path === entry) ||
		READ_ONLY_NAMED.some((start) => entry.startsWith(start))
	);
}

/** The read-only paths, for the home folder `home`. */
export function readOnlyPaths(home: string): string[] {
	return READ_ONLY.map((path) => join(home, path));
}

/**
 * Folders that may hold repositories, and how many levels down: the
 * home folder's own entries, `src` as deep as `src/github.com/org/repo`
 * and a level more, and the folder a place's trees are reached through
 * from a home, where its config tells a path to them
 * (`../workplace/room.ts`): the one folder beside `src` a carry lays
 * a checkout's tree in (`../carry/arrival-place.ts`), so the two read
 * one layout and can't differ. `src` and that folder are kept
 * read-only inside, so no command can make a repository there, and
 * only theirs count as guarded: a command can still make a git folder
 * in a hidden entry of the home folder, or the browsed one its session
 * works in, and write its settings before the fence ever guards them.
 */
export function ownRepositoryHomes(
	layout: Pick<RoomLayout, "link">,
): readonly OwnHome[] {
	const [through] = layout.link ?? [];
	return through === undefined
		? EVERY_PLACES
		: [...EVERY_PLACES, { where: through, depth: 1, kept: true }];
}

/** A folder under home that may hold repositories, as its name there. */
interface OwnHome {
	readonly where: string;
	readonly depth: number;
	readonly kept: boolean;
}

/** The home folder's own entries and `src`, which every place has. */
const EVERY_PLACES: readonly OwnHome[] = [
	{ where: "", depth: 1, kept: false },
	{ where: "src", depth: 4, kept: true },
];

/**
 * The folders under `home` that may hold repositories, as its own
 * config's layout has them, with the one the layout a silent config
 * falls to has as well: a config that tells a layout and leaves the
 * path to its trees out then takes no hold off the folder a machine's
 * checkouts already lie in. It costs one folder name kept read-only
 * on a place that has no such folder.
 */
export function homesKeptFor(home: string): readonly OwnHome[] {
	const told = ownRepositoryHomes(roomLayout(home));
	const before = ownRepositoryHomes(roomBefore()).filter(
		({ where }) => !told.some((one) => one.where === where),
	);
	return [...told, ...before];
}

/** The folders under home kept read-only for their repositories, as `~/NAME`. */
export function keptHomesSaid(home: string): string {
	return homesKeptFor(home)
		.filter(({ kept }) => kept)
		.map(({ where }) => `~/${where}`)
		.join(" and ");
}

/** A folder that may hold repositories, how deep, and whether it is kept read-only. */
export interface RepositoryHome {
	readonly top: string;
	readonly depth: number;
	readonly kept: boolean;
}

/**
 * Every repository home for the home folder `home`: its own, then each
 * the person's settings name outside it (`fence-repository-homes.ts`),
 * laid out as `src` is and kept read-only as it is.
 */
export function repositoryHomes(
	home: string,
	named: readonly string[] = namedRepositoryHomes(home),
): RepositoryHome[] {
	return [
		...homesKeptFor(home).map(({ where, depth, kept }) => ({
			top: join(home, where),
			depth,
			kept,
		})),
		...named.map((top) => ({ top, depth: NAMED_HOME_DEPTH, kept: true })),
	];
}

/**
 * The repository home kept read-only that `folder` lies in outside any
 * repository's work, as `src`, `src/github.com/org` or a plain folder
 * at any depth does, or inside a git folder: a command written there
 * could write the git settings of a repository below it, or make one
 * the fence would then take as guarded. Nothing where it lies in a
 * repository's work, or in no kept home. `isRepository` says whether a
 * folder is one, as a `.git` in it says. `fold` spells a path as the
 * volume compares it (lowered on a Mac), used only to compare: the
 * folders are asked about as they are spelled.
 */
export function keptHomeAbove(
	folder: string,
	home: string,
	isRepository: (folder: string) => boolean,
	fold: (path: string) => string = (path) => path,
): string | undefined {
	for (const { top, kept } of repositoryHomes(home)) {
		if (!kept) continue;
		const at = relative(fold(top), fold(folder));
		if (at.startsWith(`..${sep}`) || at === ".." || isAbsolute(at)) continue;
		const depth = at === "" ? 0 : at.split(sep).length;
		const parts = depth === 0 ? [] : folder.split(sep).slice(-depth);
		if (parts.some((part) => fold(part) === ".git")) return top;
		let each = top;
		const inRepository =
			isRepository(top) ||
			parts.some((part) => {
				each = join(each, part);
				return isRepository(each);
			});
		if (!inRepository) return top;
	}
	return undefined;
}
