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
 * And the browsers' profiles under a Linux home, each hidden whole:
 * Chrome's three channels, Chromium's, Brave's, and Firefox's in
 * both folders it keeps them in. Every site the person is signed in
 * to keeps its cookies there, beside each saved password. A Mac's
 * profile closes the same browsers' (`MAC_SECRETS` in
 * `fence-seatbelt.ts`); until 16 December 2026 this list named none,
 * and a fenced command read them whole. With them, on both systems,
 * the key pi caches to open Chrome's sealed cookies
 * (`../../core/web/cookies/setup.ts`, whose path a test holds this
 * row to). The other kind of sealed cookie opens with a password
 * built into Chrome, so only the profile's hide keeps those. pi reads
 * both in its own process, outside the fence (`extract.ts` beside
 * it), and the browser a tool drives has a profile of its own, in a
 * folder of pi's state hidden whole beside the copy of Chrome's
 * cookie file pi queries (`../../core/web/sealed.ts`, which says why
 * each lies there and what stays open): both lay in the temporary
 * folder, a loaded hypha's scratch, where every fenced command reads
 * and writes. What
 * an honest fenced command loses: a program run there to read a
 * profile finds the folder empty and sealed, with no word why; and a
 * Chrome started there, with whatever profile, dies as it starts
 * ("--database is required"), since it keeps its crash reports in
 * the person's profile folder, unless `BREAKPAD_DUMP_LOCATION` names
 * it another, as pi's own launch does (`../../core/web/chrome.ts`),
 * so a pi that itself runs fenced still drives its browser.
 *
 * Not closed by these rows. A profile not there as a command starts
 * isn't emptied for it, and no command can make one, each lying in
 * an entry kept read-only, so a browser first run while a command
 * runs is read by that command until it ends. The key is a file's
 * row, so one first cached while a command runs is read by it too,
 * though the profile it opens is emptied for it; once there it is
 * written in place, never renamed over, and its hide holds. A pi
 * begun before these rows reads the list as it was, so its commands
 * read the profiles until it ends. No row follows `XDG_CONFIG_HOME`:
 * where that names a folder elsewhere a browser keeps its profile
 * there, unhidden, and in ground a command may write. No row names a
 * browser installed with a home of its own (a snap's, a flatpak's),
 * another browser's, a profile named to one by a flag or by its
 * environment, a copy of a profile kept beside it under another name
 * (as a machine moving the folder to a volume of its own keeps one
 * for some days), or a browser's cache, which holds pages fetched
 * while signed in. A session whose own commands run
 * strict lays no hide, so one reads no profile but learns each
 * file's name and size. What Firefox keeps beside its profiles
 * stays to read.
 *
 * And the folder the person's sites' server keeps its word in,
 * hidden whole, and made before a fence as a machine's own row is
 * (`PACKAGE_ROWS_MADE_FIRST` in `fence-home.ts`, which says why and
 * what it rests on), since it lies where a command may write.
 *
 * And the folder a machine that keeps voices keeps them in, hidden
 * whole: how each person the calls' daemon was sure of sounded, as
 * numbers under their name (core's `modules/call-transcripts`). No
 * key or token, but what tells a person's voice from others, which
 * nothing an agent does reads; an honest fenced command loses that
 * folder's reading and nothing else. It is a folder's row since the
 * daemon renames each write into place, which a file's hide doesn't
 * hold past (as the Mac grant's above). It rests on what that module
 * does, which nothing here checks: it makes the folder at each
 * login, before any call, names it from the state folder, and never
 * removes or renames it. The folder above it is pinned as any above
 * a closed path is (`fence-pins.ts`), so no command moves it aside.
 * Not closed by the row: the folder lies where a command may write
 * and isn't made before a fence, so on a machine whose module hasn't
 * made it a command may make it, or a link in its place; and where
 * `XDG_STATE_HOME` names another folder the voices lie there,
 * unhidden.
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

import { readFileSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { resolve } from "node:path";
import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../config/loader.ts";
import { packageConfigPath } from "../paths.ts";
import {
	LINKS_ON_DISK,
	type LinkReader,
	type Strayed,
	strayedLink,
} from "../workplace/config-links.ts";
import {
	type HiddenPlace,
	settledHidden,
	whyUnhidden,
} from "../workplace/hidden.ts";
import { keyVariablesTold } from "./fence-gateway-key.ts";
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
 * The same reading tells `keyVariables`, the variables its `host`
 * section says the model gateway's key goes under, the config home
 * named elsewhere telling its own beside them, so a fence that hands
 * on none of them (`fence-gateway-key.ts`) reads no config again.
 */
export type MachineHidden =
	| {
			readonly places: readonly HiddenPlace[];
			readonly from: string;
			readonly keyVariables?: readonly string[];
	  }
	| { readonly refused: string; readonly read?: readonly HiddenPlace[] };

/** What reads the config at `path` at once, unless `loadPackageConfigSync`. */
export type ConfigReader = (path: string) => ConfigLoadResult;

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
	const beside = elsewhere === undefined ? undefined : load(elsewhere);
	if (elsewhere !== undefined && beside !== undefined) {
		const other = settledHidden(beside);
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
	const keyVariables = [
		...keyVariablesTold(loaded),
		...(beside === undefined ? [] : keyVariablesTold(beside)),
	];
	return {
		places: settled.places,
		from: loaded.path,
		// Said only where a config tells one, as most tell none.
		...(keyVariables.length > 0 ? { keyVariables } : {}),
	};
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
