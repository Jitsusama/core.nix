/**
 * What the agent fence keeps from every command, read from the
 * package's `data/fence-hidden.json`, so core's secret asks can hide the
 * same paths from a released command's bubblewrap from the one list
 * (5GLTPH and ISXEG8, 14 November).
 *
 * The home paths are private keys and tokens outside `~/.ssh`, emptied
 * inside: nix-offload's login to the lent builders, which ssh takes from
 * its file through the relay on this machine's loopback, so a command
 * holding it could run anything there, past the exemption's rules, and
 * its grant of a Mac run, a bearer key any run of the person's that holds
 * it may spend while it stands, at most two hours (80ECO2's
 * `mac-grant.sh`; ISXEG8's R-mac-grant-bearer-same-user, 1 December),
 * which is renamed into place, so, as with a history file below, only a
 * command started after a grant was written has it hidden, until the
 * grant moves into a folder of its own that nix-offload's home module
 * makes on every activation, hidden whole, which a rename inside can't
 * undo (80ECO2, by 1 December; the file's entry goes once it has); the
 * logins pi's own tools read in pi's process, outside the fence, which no
 * command needs (Google's, Slack's and Vault's, and Tuple's sign-in); the
 * person's own cloud login, which fenced gcloud never reads, since it is
 * pointed at an empty settings folder of its own and handed no token
 * (`NO_CLOUD_IN_THE_FENCE` in `../sandbox/sandbox.ts`); and the login keyring with what
 * systemd sealed for the person (its password, eero's session), which
 * Landlock already keeps from systemd's credential service, so no copy
 * leaves for an offline guess either (IDEGAT, 13 November); and the pi
 * host's raw heap snapshots, each
 * holding every string its process held, its environment's secrets
 * among them, whose figures-only summaries beside that folder stay
 * readable for `scripts/host-memory.ts` (`host/service/heap-snapshot.ts`,
 * ISXEG8's R-host-heap-snapshot-readable, 28 November): named under
 * `~/.local/state`, since the list holds paths from the home folder and
 * nothing that reads it follows `XDG_STATE_HOME`, so a host whose state
 * lies elsewhere keeps them unhidden; and the default history files of the
 * person's shells (zsh's, the Mac Terminal's per-window sessions,
 * bash's and fish's) and of six consoles (Python, node, psql, mysql,
 * sqlite and irb), where a pasted token lingers and which no agent's
 * work reads (ISXEG8, 22 November); and what the person typed at his
 * portal's line and what he sought there, a file a realm in two
 * folders of the portal's state, hidden whole and made before a fence
 * (`foldersMadeFirst`), since the portal makes them at his first line,
 * outside every fence, and a folder made after a command began isn't
 * emptied in it. The rest of that state, where the portal was and its
 * buffers, holds nothing typed and stays to read (11 December). What
 * hiding them is for: a token pasted at that line is kept there as in
 * a shell's history, and nothing an agent does reads it; an honest
 * fenced command loses those two folders' reading and nothing else.
 *
 * A machine hides more of its own, which a list published for every
 * machine can't name: what one place of work keeps under the home
 * folder, a tool's logins or work it saved aside. Its config names
 * those (`../workplace/hidden.ts`), each in this list's form, and
 * `hiddenHome` lays them after the file's, so everything that reads
 * the list takes both: the commands' hides, what pi's file tools
 * refuse, the folders made before a fence, strict's closed paths, the
 * census and the preflight. They are read when a fence is asked for,
 * each time, never as a module loads, so a row added is in force for
 * the next command started and a test hands rows of its own; a
 * command already running in a fence keeps the hides it was laid
 * with, and the census counts it unfenced from then. A folder row
 * within a read-only entry is made before a fence as the portal's two
 * are; a row may say the way back to what it holds, which pi's read
 * tool tells a refused read (`readRoute` in
 * `../sandbox/sandbox-files.ts`). Such a hide rests on what the
 * place's own program does, which nothing here checks: that it names
 * the folder from the home folder whatever `XDG_STATE_HOME` says,
 * writes every byte inside it, with no staging beside it, and never
 * removes or renames the folder itself, since a folder made again
 * while a command runs is read in it. Nor does a row hold against a
 * command that renames a folder above its place, where that folder is
 * one a command may write: the place is hidden by its name, so the
 * next command reads it under the new one. A row within an entry the
 * fence keeps read-only (`READ_ONLY` in `fence-read-only.ts`) has no such
 * folder above it; the package's own rows under `~/.local/state` and
 * `~/.local/share` rest on the same. A config that tried to name
 * rows and can't be read hides nothing it can be trusted for, so
 * nothing fenced runs until it is mended (`machineHidden`): a refusal
 * is loud and bounded, where a hide that lapsed would say nothing.
 * That costs what it says: a slip anywhere in that file, in any
 * extension's section, stops every fenced command and file tool on
 * the machine until a session outside the fence mends it, on a
 * machine that names no row as on one that does, since a file that
 * doesn't parse can't say whether it tried to; and a reading made
 * while a hand's save is half written refuses that one command.
 * What mends it is the file itself, or the declaration where Nix
 * lays the config: a declared list is the file's list from the next
 * switch, whole, so a row taken out of a declaration leaves the file
 * and one added to the file by hand leaves at that switch too; only
 * a generation that declares no list leaves the file's as it was.
 *
 * The rows are read from the home folder's own config alone,
 * `~/.config/pi/agentic-harness.pi/config.json`, as the repository
 * homes are (`fence-repository-homes.ts`): the fence keeps that file
 * read-only to every command on both systems, where a config home
 * named by `XDG_CONFIG_HOME` is kept only as far as
 * `fence-config-home.ts` says, and a pi started with another would
 * otherwise read a file that isn't there and hide the package's list
 * alone, saying nothing. Rows named in such a config home are read by
 * nothing, so a pi started with one that names some refuses, as it
 * does for a section written beside `sections`; a config home that
 * leads to the home's own file under another spelling is that file,
 * told by where each leads. The home's own config reached through a
 * link that leads nowhere is refused too, since it was meant and
 * can't be read, and so is one reached through a link that leads out
 * of the home folder's `.config`, or on through a second link: the
 * fence keeps that entry and not where a link in it leads, so a
 * command could rewrite the rows there, or the link between
 * (`../../core/work/node-frees-config.ts` holds its switch to a link
 * out, by where it ends). A config past such a link is refused
 * unopened: it may be any file a command laid there, one that never
 * ends among them. Each such refusal ends by what mends it. A home
 * whose settings are a link, with no config where it
 * leads, names no rows as any home with none does: a Mac's seatbelt
 * closes its secrets where such a link leads, and no rows are there
 * for a command to take away. A row is laid by its
 * form and its spelling, so one the disk doesn't bear out would hide
 * nothing and no probe would say so: it refuses too, judged against
 * the disk at each reading, by its closing stroke, a link at its
 * place and its spelling (`fence-hidden-rows.ts`, which says what
 * that costs). A row that is, or lies above, a place the fence lays
 * itself refuses before that: the fence would empty what it bound
 * there, a session's tree or its scratch among them
 * (`fence-hidden-broad.ts`).
 * A history kept under another name
 * (a moved `HISTFILE`, `ZDOTDIR`, other consoles) is not hidden.
 * On both systems a history file missing as the command starts is not
 * hidden, though a Mac's rule could name it. A shell saving by copy
 * writes the whole history to a sibling file first (zsh's `.new`),
 * which no entry names. On Linux the hide binds `/dev/null` over the
 * file, which holds only while that file stays: once the person's
 * shell renames a new file over the old, as zsh, bash and fish can, a
 * fenced command still running reads the new one, and the census
 * calls it unfenced. Each is recorded with ISXEG8 (22 November), to
 * close by hiding history folders whole and naming missing paths.
 * A path ending in `/` is a folder, emptied
 * whole, and no fenced run may start inside it. In `~/.ssh` only what
 * names hosts and keys is kept: public keys, settings and known hosts.
 */

import {
	lstatSync,
	readFileSync,
	readlinkSync,
	realpathSync,
	statSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../config/loader.ts";
import { packageConfigPath } from "../paths.ts";
import {
	type HiddenPlace,
	settledHidden,
	whyUnhidden,
} from "../workplace/hidden.ts";
import { broadRow, fencesOwn, type OwnPlace } from "./fence-hidden-broad.ts";
import {
	type FollowedReader,
	followedOnDisk,
	type KindReader,
	kindOnDisk,
	partedFromDisk,
	type SpeltReader,
	speltOnDisk,
} from "./fence-hidden-rows.ts";

/** The list's file, at the package's root. */
export const FENCE_HIDDEN_FILE = new URL(
	"../../../data/fence-hidden.json",
	import.meta.url,
);

/** The one version of the file this code reads. */
const VERSION = 1;

/** What the file says. */
export interface FenceHidden {
	/** Paths from the home folder emptied inside; a trailing `/` is a folder. */
	readonly home: readonly string[];
	/** What in `~/.ssh` a command may read, every other file being emptied. */
	readonly sshKept: RegExp;
	/** npm's settings, from the home folder, read inside only as a copy. */
	readonly npmrc: string;
}

/**
 * The list, read and checked. A file this code can't read is a broken
 * install, so it throws rather than fencing with nothing hidden.
 */
export function readFenceHidden(text: string): FenceHidden {
	const said: unknown = JSON.parse(text);
	if (typeof said !== "object" || said === null) {
		throw new Error("fence-hidden.json holds no object");
	}
	const { version, home, sshKept, npmrc } = Object.fromEntries(
		Object.entries(said),
	);
	if (version !== VERSION) {
		throw new Error(
			`fence-hidden.json is version ${String(version)}, not ${VERSION}`,
		);
	}
	if (!isStrings(home) || !isStrings(sshKept) || typeof npmrc !== "string") {
		throw new Error("fence-hidden.json needs home, sshKept and npmrc");
	}
	return {
		home,
		sshKept: new RegExp(sshKept.map((source) => `(?:${source})`).join("|")),
		npmrc,
	};
}

function isStrings(value: unknown): value is string[] {
	return (
		Array.isArray(value) && value.every((entry) => typeof entry === "string")
	);
}

/** The list the fence keeps, from the package's file. */
export const FENCE_HIDDEN = readFenceHidden(
	readFileSync(FENCE_HIDDEN_FILE, "utf8"),
);

/**
 * What a machine's config told of the places it hides of its own and
 * the file that told it, or why nothing fenced runs there. A refusal
 * made after the home's rows were read carries them as `read`, for
 * the one caller that judges by them all the same
 * (`../sandbox/session-file-fence.ts`); a link's refusal carries
 * none, since rows read through such a link may be a command's own.
 */
export type MachineHidden =
	| { readonly places: readonly HiddenPlace[]; readonly from: string }
	| { readonly refused: string; readonly read?: readonly HiddenPlace[] };

/** What reads the config at `path` at once, unless `loadPackageConfigSync`. */
export type ConfigReader = (path: string) => ConfigLoadResult;

/** What the walk for links on the way to a config asks of a disk. */
export interface LinkReader {
	/** Where the link at `path` points, as written; nothing where no link is there. */
	readonly pointsTo: (path: string) => string | undefined;
	/** Where `path` leads through every link; it throws as `realpathSync` does. */
	readonly leads: (path: string) => string;
	/** Whether anything stands at `path`, every link followed, or that can't be told. */
	readonly stands: (path: string) => boolean;
}

/** What a reading of a machine's hidden places is told beside its home. */
export interface MachineAsk {
	/** What reads a config, unless the process's own reader. */
	readonly load?: ConfigReader;
	/** What tells a row's place on the disk, unless the disk itself. */
	readonly kind?: KindReader;
	/** What tells how the disk spells a place, unless the disk itself. */
	readonly spelt?: SpeltReader;
	/** What tells a place with its links followed and its names as written, unless the disk itself. */
	readonly followed?: FollowedReader;
	/** What tells the links on the way to the config, unless the disk itself. */
	readonly links?: LinkReader;
	/** The settings a config home is named in, unless the process's. */
	readonly env?: NodeJS.ProcessEnv;
	/** What the fence lays under a home itself, unless its own list. */
	readonly own?: (home: string) => readonly OwnPlace[];
}

/** What ends every refusal: who mends `what`, and who it doesn't stop. */
const mendedOutside = (what: string): string =>
	`No fenced session can mend that ${what}: a session outside the fence does. Sessions outside the fence run as they did.`;

/** What ends a refusal that names a file. */
const MENDED_OUTSIDE = mendedOutside("file");

/** What mends a link that leads nowhere, or can't be followed. */
const LINK_OR_PLACE =
	"Take the link away, or lay a plain file or folder in its place.";

/** The home folder's entry the fence keeps read-only whole, the config in it. */
const SETTINGS = ".config";

/** What mends a link the rows can't be trusted through. */
const PLAIN_OR_GONE = `Make the config a plain file in plain folders under the home folder's own ${SETTINGS}, reading it first since a command may have written it, or take the config away from where the link leads, and the link with it where a switch writes this machine's settings, since it may write the config there again.`;

/** What a refusal says the reading comes to. */
const NOTHING_RUNS =
	"so what this machine hides of its own can't be told and nothing fenced runs";

/**
 * How a config that didn't load failed, as a clause: which step, and
 * the system's own code where opening it failed. Nothing of the file's
 * text, which the loader's own words may quote.
 */
function howFailed(loaded: ConfigLoadResult): string {
	if (loaded.ok) return "";
	switch (loaded.how) {
		case "read":
			return loaded.code !== undefined && /^E[A-Z0-9]+$/u.test(loaded.code)
				? `: it couldn't be opened (${loaded.code})`
				: ": it couldn't be opened";
		case "kind":
			return ": it isn't a plain file";
		case "empty":
			return ": it holds nothing, where a config that names nothing holds {}";
		case "parse":
			return ": it isn't JSON";
		case "envelope":
			return ": its root, its version or its sections isn't in the shape read";
		case undefined:
			return "";
	}
}

/** Where `path` leads through its links, or the path itself where nothing is there. */
function ledTo(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		return resolve(path);
	}
}

/**
 * The config a pi started with another config home would read, where
 * its settings name one that isn't the home folder's own. Each is
 * told by where it leads: a config home that is the home's own under
 * another spelling, through a link or past one, names the same file.
 */
function otherConfig(home: string, env: NodeJS.ProcessEnv): string | undefined {
	const named = packageConfigPath(env, home);
	const own = packageConfigPath({}, home);
	return named === own || ledTo(named) === ledTo(own) ? undefined : named;
}

/** A link on the way to a config that its rows can't be trusted through. */
interface Strayed {
	/** The link itself, which is what to mend. */
	readonly at: string;
	/** What it does, as the refusal says it. */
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

/** The links on the way to a config, as the disk itself has them. */
const LINKS_ON_DISK: LinkReader = {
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
 * none there, no rows are read and none can be taken away. A link is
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
function strayedLink(
	path: string,
	home: string,
	links: LinkReader,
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

/**
 * The places the machine whose home folder is `home` hides of its own,
 * as the home's own config says now. A config that names none, or isn't
 * there, hides none. Every fenced run is refused, in fixed words naming
 * the file, the way it failed and who mends it, since no fenced session
 * can, where: the config tried to name rows and can't be read, or is
 * reached through a link that leads nowhere or can't be followed, or,
 * to a config that is there, out of the home's settings, on through a
 * second link or back out of a folder its target names, the link
 * named; a row is, or lies above, a place the fence lays itself
 * (`fence-hidden-broad.ts`), which it would empty; a row and
 * the disk part, by its closing stroke, a link at its place or its
 * spelling, since the fence would hide nothing sure there; or the
 * config home this pi was started with
 * names rows too, where nothing reads them. A row is said by its
 * number, and nothing of a file's own text is in the words but one
 * thing: where the wrong kind or a link lies at a row's place, that
 * place, in the command that takes it away or, past a folder that is
 * a link, alone (`rowOrDisk` in `fence-hidden-rows.ts`). It was read
 * in the list's shape by then, one line with no control or format
 * character in it, as a row's route is before a refused read is told
 * it; a character that only looks like another is not among those.
 */
export function machineHidden(
	home: string = homedir(),
	ask: MachineAsk = {},
): MachineHidden {
	const load = ask.load ?? loadPackageConfigSync;
	const links = ask.links ?? LINKS_ON_DISK;
	const own = packageConfigPath({}, home);
	// Refused unopened: what lies past such a link may be any file a
	// command laid there, and its rows a command's own.
	const before = strayedLink(own, home, links);
	if (before !== undefined) return linkRefused(before);
	const loaded = load(own);
	const settled = settledHidden(loaded);
	// Judged again once the file is read: a config made, or a link
	// moved, while it was read is one the first look didn't judge. A
	// read that found anything said found a config, so it is judged as
	// standing though a command took it away since; one that names
	// nothing reads as none does, and leaves nothing to take. A file
	// that couldn't be opened said nothing: it is refused below as
	// unread, in words that don't send the person after a config that
	// may not be there. The rows just read ride no such refusal: the
	// links passed at the first look, so what was read past one refused
	// now is what a command made or moved since, and its rows are that
	// command's own.
	const opened = loaded.ok || loaded.how !== "read";
	const said =
		settled.unread !== undefined ? opened : settled.places.length > 0;
	const strayed = strayedLink(own, home, links, said);
	if (strayed !== undefined) return linkRefused(strayed);
	if (settled.unread !== undefined) {
		return {
			refused: `${whyUnhidden(settled.unread)}${howFailed(loaded)} (${loaded.path}), ${NOTHING_RUNS}. ${MENDED_OUTSIDE}`,
		};
	}
	const elsewhere = otherConfig(home, ask.env ?? process.env);
	if (elsewhere !== undefined) {
		const other = settledHidden(load(elsewhere));
		const names =
			other.unread === undefined
				? other.places.length > 0
				: other.unread !== "config";
		if (names) {
			// How it slipped is said, since a slipped name holds no row to
			// be found by whoever opens the file.
			const tells =
				other.unread === undefined
					? "names places for this machine to hide"
					: `tries to name places for this machine to hide, since ${whyUnhidden(other.unread, "the config there")}`;
			return {
				refused: `the config home this pi was started with ${tells} (${elsewhere}), where nothing reads them: they are read from the home folder's own config alone (${loaded.path}), which the fence keeps from every command, ${NOTHING_RUNS}. ${MENDED_OUTSIDE}`,
				read: settled.places,
			};
		}
	}
	const followed = ask.followed ?? followedOnDisk;
	// Before the disk is held against the rows: what lies at a row
	// named so is the fence's own, and the disk's refusal may name a
	// command that takes a place away. The place said is the fence's own
	// list's, never the row's text. A machine that names no rows asks
	// nothing of where the fence's folders lie, which reads the disk.
	const broad =
		settled.places.length === 0
			? undefined
			: broadRow(
					settled.places,
					[...new Set([home, followed(home)])],
					(ask.own ?? fencesOwn)(home),
				);
	if (broad !== undefined) {
		const { at, what, set } = broad.place;
		const mend =
			set === undefined
				? "Take the row out, and where something below it is to be hidden, name that place in a row of its own."
				: `Take the row out, or start pi with ${set} naming a folder outside the row's place, and where something below the row is to be hidden, name that place in a row of its own.`;
		return {
			refused: `row ${broad.row} of the places this machine hides of its own ${broad.above ? "lies above" : "names"} ${at}, ${what} (${loaded.path}), so the fence would empty what it keeps or lays there itself and nothing fenced runs. ${mend} ${mendedOutside("row")}`,
			read: settled.places,
		};
	}
	const parted = partedFromDisk(settled.places, home, {
		kind: ask.kind ?? kindOnDisk,
		spelt: ask.spelt ?? speltOnDisk,
		followed,
	});
	if (parted !== undefined) {
		return {
			refused: `row ${parted.row} of the places this machine hides of its own ${parted.does} (${loaded.path}), ${parted.so} and nothing fenced runs. ${parted.mend} ${mendedOutside(parted.mends)}`,
			read: settled.places,
		};
	}
	return { places: settled.places, from: loaded.path };
}

/**
 * The refusal for a link the rows can't be trusted through, ending by
 * what mends it. It carries no rows, read or not: none read through
 * such a link judges anything.
 */
function linkRefused(strayed: Strayed): MachineHidden {
	return {
		refused: `a link on the way to this machine's package config ${strayed.does} (${strayed.at}), ${NOTHING_RUNS}. ${strayed.mend} ${mendedOutside("link")}`,
	};
}

/** A config whose hidden places couldn't be told, where no refusal could be handed back. */
export class HiddenUntold extends Error {
	override readonly name = "HiddenUntold";
}

/**
 * Every path from the home folder the fence hides: the file's, then
 * the machine's own that the file doesn't name already. It throws where
 * the machine's couldn't be read, so no caller lays a fence, or judges
 * a read, by the file's alone; whoever can refuse in words asks
 * `machineHidden` first and hands what it got. The reading is always
 * handed, never made here, so each caller says whose home it read.
 */
export function hiddenHome(machine: MachineHidden): readonly string[] {
	if ("refused" in machine) throw new HiddenUntold(machine.refused);
	const own = machine.places
		.map((place) => place.home)
		.filter((home) => !FENCE_HIDDEN.home.includes(home));
	return [...FENCE_HIDDEN.home, ...own];
}
