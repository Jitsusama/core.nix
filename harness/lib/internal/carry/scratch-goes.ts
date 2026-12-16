/**
 * What of a quest's scratch goes with a session that is carried, and
 * what stays, by the rules both machines hold to.
 *
 * A session's labs, runs and notes lie in its quest's scratch, and a
 * cloud machine is turned down once its sessions are carried, so what
 * of a scratch stays there is lost. So the session that leaves puts
 * the scratch in one archive beside its trees' bundles
 * (scratch-packed.ts) and the arrival lays it where it lands
 * (scratch-laid.ts).
 *
 * Not all of it goes. What stays is named, once at its top, with why
 * and with whether it is needed ({@link StayedNamed}), since a
 * machine is turned down on a count of what it alone still holds:
 *
 * - build output, which is made again: a `target` or `node_modules`,
 *   and a `result` or `result-NAME`, as nix names its links; of it
 *   and of a tagged folder a session takes what it names in its
 *   list, `KEEP` (scratch-keep.ts);
 * - a path its session names in its other list, `LEAVE`, which it
 *   says is made again;
 * - a folder a cache's tag marks, whatever it is named, which is
 *   made again too (scratch-tagged.ts);
 * - a hidden name right in the scratch, and a git checkout, by the
 *   `.git` it holds: a file nobody sees and a checkout's hooks are
 *   how a laid file is run later without anyone asking. Below the
 *   top a hidden name goes as any other does, for a machine whose
 *   harness lays one, and goes last (scratch-going.ts): a copy of a
 *   source tree is not whole without its `.gitignore`, and the
 *   scratch is one session's on both machines. What git reads as
 *   its own folder stays wherever it lies ({@link isGits});
 * - a file named for a secret, by the names a node refuses to hand a
 *   worker and the hidden names that commonly hold a sign-in
 *   ({@link namesASecret}), or by the folder a tool keeps its
 *   sign-in in ({@link staysByFolder}): an archive shows a node one
 *   name, its own, so what it holds is judged here;
 * - a link, a pipe, a socket or a device, which in the quest's
 *   temporary folder is a run's leaving and not needed
 *   ({@link isTmpLeaving});
 * - in that folder, a file or a folder its owner alone may read,
 *   as mktemp makes one and a tool makes a sign-in for one run: an
 *   archive opens every file to its group, and where it lands lays
 *   it so, so it stays as a run's leaving unless a list names it
 *   ({@link isTmpPrivate});
 * - in that folder, a command's saved output too large to have been
 *   scrubbed of credentials (secrets/saved-output.ts), which parts
 *   would else take as it was written;
 * - a file past 64 MiB, and the largest files past 448 MiB in all,
 *   the archive's own bytes: a share takes one file of a scratch up
 *   to 512 MiB ({@link BOUNDS}).
 *
 * The quest's temporary folder, `tmp`, is where a session's commands
 * write, and what they wrote there is lost with the machine as
 * anything else is. So it goes, by the rules above, for a machine
 * whose harness lays it, and it goes last: where an archive's bytes
 * or entries run out, what stays is the temporary folder's first
 * (scratch-packed.ts). For a machine whose harness is from before
 * this it stays whole and named, less what a list keeps, and is
 * needed where a session wrote in it what no list took: such a
 * harness ends its laying at the first path under it.
 *
 * What the harness keeps in a scratch (its handover, its records of
 * arrivals and of workers' runs, Go's caches, its note of writes
 * outside the quest's trees, the parts of a carry under `bulk`) is no
 * session's, so it neither goes nor is named; anything else under
 * one of those names stays, and is. Under `bulk` nothing goes, and
 * a folder there that holds anything but parts where parts lie is
 * named as staying (scratch-bulk.ts), a session's own folder of
 * that name with it. Whoever takes a carry's parts away there takes
 * files of a part's own name, never the folder whole. What the
 * harness itself keeps in `tmp` is its own on every machine too,
 * whatever a session's list keeps of that folder ({@link isTmpOwn}).
 *
 * The machine it lands on judges every name again by these rules: the
 * archive is the leaving session's word, and a fenced command can
 * write one. A name is judged in lower case on both machines, since
 * a disk that folds case lays `Handover` into the harness's own
 * `handover`.
 */

import { codesShown, cutWhole, oneLine } from "../../mesh/one-line.ts";
import { isRecord } from "../record.ts";
import { ARRIVALS } from "./arrival-record.ts";
import { HANDOVER } from "./handover.ts";
import { TAKEN_FROM } from "./runs-outbox.ts";

/** How much of a scratch one archive holds. */
export interface Bounds {
	/** The most an archive holds, in its own bytes. */
	readonly archiveBytes: number;
	/** The largest file that goes. */
	readonly fileBytes: number;
	/** The most entries, files and folders, an archive holds. */
	readonly entries: number;
}

/** The bounds both machines hold an archive to; a test names smaller. */
export const BOUNDS: Bounds = {
	archiveBytes: 448 * 1024 * 1024,
	fileBytes: 64 * 1024 * 1024,
	entries: 16_384,
};

/** How many paths that stayed are named; the rest are counted. */
export const STAYED_NAMED = 64;

/** The most of one path that stayed that is said. */
const PATH_SAID = 200;

/**
 * The most of a path a done file wrote that an arrival says on:
 * {@link PATH_SAID} of a name written as codes, eight characters to
 * each at most, and the dots of a cut.
 */
const PATH_WRITTEN = 8 * PATH_SAID + 3;

/** The most of a done file's why that an arrival says on. */
const WHY_SAID = 120;

/**
 * The most bytes the names that stayed take as a record writes them.
 * An arrival's word holds two such lists, what its laying left and
 * what its packing did, and home reads 64 KiB of it at most
 * (arrival-home.ts): a name of control characters is written as
 * codes, five bytes to each, so sixty-four such pass that alone.
 */
const NAMES_BYTES = 24 * 1024;

/**
 * A path of the scratch that stayed, a folder's ending `/`, and why.
 * Its packing says whether it is needed ({@link isMadeAgain}); one
 * of which nothing is said is needed. A folder left as made again
 * says the bytes it holds where its packing weighed it, so a session
 * told of it knows what a tag or a name cost it. A folder a landing
 * passed over for a tag an archive brought says the bytes that came
 * of it and were not laid: its tag and each file after it.
 */
export interface Stayed {
	readonly path: string;
	readonly why: string;
	readonly needed?: boolean;
	readonly bytes?: number;
}

/**
 * One that stayed, as a record names it. It is needed unless it is
 * build output or a tagged cache, and a folder or a link as such a
 * name stands for, or its session's list leaves it: those are made
 * again, and anything else is lost with the machine that holds it.
 */
export interface StayedNamed extends Stayed {
	readonly needed: boolean;
}

/** Those that stayed, as a record names them: the first, the rest counted. */
export interface StayedNames {
	readonly stayed: readonly StayedNamed[];
	readonly more?: number;
}

/**
 * What stayed, as a record says it: the needed named first, and
 * `stayedNeeded` how many are needed, those only counted among them.
 */
export interface StayedSaid extends StayedNames {
	readonly stayedNeeded: number;
}

/** Why each kind stays, as a record says it. */
export const WHY = {
	tmp: "the quest's temporary folder",
	built: "build output",
	cache: "a cache its tag marks",
	hidden: "a hidden name",
	checkout: "a git checkout",
	left: "a tree its carry left",
	leave: "its session's list leaves it",
	link: "a link",
	noFolder: "not a folder",
	other: "neither a plain file nor a folder",
	large: (bounds: Bounds) => `larger than ${sizeSaid(bounds.fileBytes)}`,
	pastBytes: (bounds: Bounds) => `past ${sizeSaid(bounds.archiveBytes)} in all`,
	pastEntries: (bounds: Bounds) => `past ${bounds.entries} entries in all`,
	longPath: "a path longer than an archive can name",
	kept: "a name the harness keeps",
	secret: "named for a secret",
	unscrubbed: "a saved output too large to be scrubbed",
	alone: "its owner's alone to read",
	moved: "not where the walk found it",
	twice: "a name the scratch holds too",
	newer: "newer here",
	ahead: "dated ahead of this clock",
} as const;

/** `bytes` as a bound is said: in whole MiB where it is, else in bytes. */
function sizeSaid(bytes: number): string {
	const mib = bytes / (1024 * 1024);
	return Number.isInteger(mib) ? `${mib} MiB` : `${bytes} bytes`;
}

const TMP = "tmp";
const CACHE = "cache";
/** The harness's folder, right in a scratch, of what the node brings. */
export const BULK = "bulk";
const OUTSIDE_WRITES = "outside-writes.jsonl";
const BUILT = ["target", "node_modules"];
const NIX_LINK = /^result(-.*)?$/;

/** Whether `name`, as it is spelled, is one of the harness's own. */
function isOwn(name: string): boolean {
	return (
		name === HANDOVER ||
		name === ARRIVALS ||
		name === CACHE ||
		name === BULK ||
		name === OUTSIDE_WRITES ||
		name.startsWith(TAKEN_FROM)
	);
}

/**
 * Whether an entry right in a scratch under one of the harness's
 * names is what the harness keeps there: it is spelled as the harness
 * spells it, and its note of outside writes is a file, the rest are
 * folders.
 */
export function isKeptAs(name: string, folder: boolean): boolean {
	return isOwn(name) && folder !== (name === OUTSIDE_WRITES);
}

/**
 * Whether the entry named `name` right in a scratch has one of the
 * harness's own names in whatever case, under which nothing goes.
 */
export function isHarnessOwn(name: string): boolean {
	return isOwn(name.toLowerCase());
}

/**
 * What the harness itself keeps right in the quest's temporary
 * folder: the cache it compiles into and one it set aside to take
 * away, the folder an arriving session's log is unzipped in
 * (place-session.ts), and the profile of a fenced session's browser,
 * which holds what that browser signed in to.
 */
const TMP_OWN = /^tmp\/(jiti(\.old-[^/]*)?|arriving-[^/]*|pi-web-chrome)$/i;

/**
 * Whether `path` is one the harness itself keeps in the quest's
 * temporary folder: its own on every machine, so it neither goes
 * nor is laid, and is never named, whatever a list keeps of that
 * folder.
 */
export function isTmpOwn(path: string): boolean {
	return TMP_OWN.test(path);
}

const PRIVATE_KEYS = ["id_rsa", "id_ecdsa", "id_ed25519", "id_dsa"];
const KEY_ENDS = [".pem", ".key", ".p12", ".pfx", ".tpm"];
const SECRET_WORDS = ["token", "tokens", "credential", "credentials"];
const CARRIED_ENDS = [".bundle", ".patch", ".jsonl", ".done.json"];

/**
 * The hidden names that commonly hold a sign-in: a tool's settings
 * with its token in them, or the folder a tool keeps its keys in.
 */
const SIGN_INS = [
	".netrc",
	".npmrc",
	".yarnrc",
	".yarnrc.yml",
	".pypirc",
	".envrc",
	".pgpass",
	".my.cnf",
	".htpasswd",
	".dockercfg",
	".boto",
	".s3cfg",
	".terraformrc",
	".sentryclirc",
	".databrickscfg",
	".aws",
	".azure",
	".ssh",
	".docker",
	".kube",
	".gnupg",
];

/** The plain names a tool keeps a sign-in under, wherever they lie. */
const SIGN_IN_FILES = ["auth.json", "rclone.conf"];

/**
 * The files a tool keeps its sign-in in under a name that says
 * nothing alone, by the name of the folder it keeps them in.
 */
const SIGNED_IN = new Map<string, readonly string[]>([
	["gh", ["hosts.yml", "config.yml"]],
	["hub", ["hosts.yml", "config.yml"]],
	["glab-cli", ["hosts.yml", "config.yml"]],
	[".m2", ["settings.xml"]],
]);

/**
 * Why an entry named `name` stays by the folder it lies in, `under`
 * that folder's path: a tool's sign-in, as GitHub's program keeps
 * one in `gh/hosts.yml`. Nothing where the two names say none; the
 * same name in another folder is a tree's own and goes.
 */
export function staysByFolder(under: string, name: string): string | undefined {
	const folder = under.slice(under.lastIndexOf("/") + 1).toLowerCase();
	const held = SIGNED_IN.get(folder)?.includes(name.toLowerCase());
	return held === true ? WHY.secret : undefined;
}

/** A file of a program's environment, whatever follows its name. */
const ENV_FILE = /^\.env([._-].*)?$/;

/**
 * Whether a file or folder named `name` holds a secret, as its name
 * says: a harness's login, a private key, a certificate's or a TPM's
 * key, one with the word token or credentials in its name that
 * doesn't end as a carry's own files do, which are the names a node
 * refuses to hand a worker; or a hidden name that commonly holds a
 * sign-in, a file of a program's environment among them.
 */
export function namesASecret(name: string): boolean {
	const lower = name.toLowerCase();
	const ends = (end: string) => lower.endsWith(end);
	const privateKey =
		PRIVATE_KEYS.some((key) => lower.startsWith(key)) && !ends(".pub");
	const worded = lower
		.split(/[^a-z0-9]+/)
		.some((word) => SECRET_WORDS.includes(word));
	return (
		privateKey ||
		KEY_ENDS.some(ends) ||
		SIGN_IN_FILES.includes(lower) ||
		SIGN_INS.includes(lower) ||
		ENV_FILE.test(lower) ||
		(worded && !CARRIED_ENDS.some(ends))
	);
}

/**
 * What of a scratch goes only for a machine whose harness lays it,
 * as that machine's own word says (arrival-takes.ts).
 */
export interface AlsoGoes {
	/** Whether it lays the quest's temporary folder. */
	readonly tmpGoes?: boolean | undefined;
	/** Whether it lays a hidden name below a scratch's top. */
	readonly hiddenGoes?: boolean | undefined;
}

/** What a machine that judges an archive's paths lays: both. */
const LAID: AlsoGoes = { tmpGoes: true, hiddenGoes: true };

/** `.git`, and what a disk that drops a name's last dots reads as it. */
const GITS = /^\.git[. ]*$/;

/**
 * Whether some disk reads `name` as git's own folder or file: `.git`
 * in whatever case, past the characters outside ASCII a Mac's disk
 * passes over in a name and the dots and spaces another drops from
 * its end. Under that name lie a checkout's hooks and settings,
 * which git runs unasked.
 */
export function isGits(name: string): boolean {
	return GITS.test(name.toLowerCase().replace(/[^ -~]/g, ""));
}

/**
 * Why an entry named `name` stays whatever it is, `top` saying it
 * lies right in the scratch; nothing where its name keeps it from
 * nothing. Its session's list takes a path it names out of the
 * names made again and no others (scratch-keep.ts), which `kept`
 * says of this one. The quest's temporary folder, and a hidden name
 * below the top, stay by their names unless `lays` says the machine
 * it goes to lays them.
 */
export function staysByName(
	name: string,
	top: boolean,
	kept = false,
	lays: AlsoGoes = {},
): string | undefined {
	const lower = name.toLowerCase();
	const hidden = name.startsWith(".") && (top || lays.hiddenGoes !== true);
	if (hidden || isGits(name)) return WHY.hidden;
	if (!kept && lays.tmpGoes !== true && top && lower === TMP) return WHY.tmp;
	if (!kept && (BUILT.includes(lower) || NIX_LINK.test(lower))) {
		return WHY.built;
	}
	if (namesASecret(name)) return WHY.secret;
	return undefined;
}

/**
 * Why the path `path` of an archive may not be laid in a scratch, or
 * nothing where it may: every part is held to the names that stay and
 * to the harness's own, and a path from the root, one that climbs
 * and one with an empty name in it are refused. A path its session's
 * list names, as `kept` says, is held to all but the names made
 * again. The quest's temporary folder is laid as any other, and so
 * is a hidden name below the top: a machine that packs asks by
 * what `lays` says the machine it goes to lays.
 */
export function whyNotLaid(
	path: string,
	kept = false,
	lays: AlsoGoes = LAID,
): string | undefined {
	const parts = path.split("/");
	for (const [at, part] of parts.entries()) {
		if (part === "") return "a path from the root, or with an empty name";
		if (part === "." || part === "..") return "a path that climbs";
		if (at === 0 && isHarnessOwn(part)) return WHY.kept;
		if (at === 1 && isTmpOwn(`${parts[0]}/${part}`)) return WHY.kept;
		const stays =
			staysByName(part, at === 0, kept, lays) ??
			staysByFolder(parts[at - 1] ?? "", part);
		if (stays !== undefined) return stays;
	}
	return undefined;
}

/**
 * Whether what stays for `why` is made again, so not needed: build
 * output or a cache its tag marks, where `folderOrLink` says it is
 * what such a name stands for. A plain file under such a name is a
 * session's own, and so is what has one of the harness's names: what
 * the harness keeps there is never named.
 */
export function isMadeAgain(why: string, folderOrLink: boolean): boolean {
	return folderOrLink && (why === WHY.built || why === WHY.cache);
}

/**
 * Whether what stays at `path` for `why` is a leaving of a run in
 * the quest's temporary folder, so not needed: a link there, or a
 * pipe, a socket or a device, which a program that ran left and none
 * reads on another machine, or what a run closed to every account
 * but its own.
 */
export function isTmpLeaving(path: string, why: string): boolean {
	return (
		path.toLowerCase().startsWith(`${TMP}/`) &&
		(why === WHY.link || why === WHY.other || why === WHY.alone)
	);
}

/**
 * Whether what stands at `path` with the mode `mode` lies in the
 * quest's temporary folder and is its owner's alone: its group and
 * every other account may neither read, write nor enter it.
 */
export function isTmpPrivate(path: string, mode: number): boolean {
	return path.toLowerCase().startsWith(`${TMP}/`) && (mode & 0o077) === 0;
}

/** `path` as a record says it: cut, and on one line whatever it holds. */
function pathSaid(path: string): string {
	return codesShown(
		path.length <= PATH_SAID ? path : `${path.slice(0, PATH_SAID)}...`,
	);
}

/**
 * `path` of a done file as an arrival says it on: cut, and on one
 * line. A harness wrote it as codes already ({@link pathSaid}), so
 * its backslashes stand as they are written; codes are shown for the
 * rest, since a fenced command can write a done file too.
 */
function pathSaidOn(path: string): string {
	return codesShown(
		path.length <= PATH_WRITTEN ? path : `${path.slice(0, PATH_WRITTEN)}...`,
	).replaceAll("\\\\", "\\");
}

/**
 * The first of `all` a record has room to name, `uncounted` more
 * counted with those it has none for: {@link STAYED_NAMED} at most,
 * and fewer where their names would take more than
 * {@link NAMES_BYTES} as they are written.
 */
function namesOf(all: readonly StayedNamed[], uncounted = 0): StayedNames {
	const stayed = all.slice(0, STAYED_NAMED);
	while (Buffer.byteLength(JSON.stringify(stayed)) > NAMES_BYTES) stayed.pop();
	const more = all.length - stayed.length + uncounted;
	return more === 0 ? { stayed } : { stayed, more };
}

/**
 * `stayed` as a record says it: the needed first, then by path, each
 * path cut and said on one line, whatever its name holds, as many
 * named as {@link namesOf} has room for and the rest counted.
 */
export function saidOf(stayed: readonly Stayed[]): StayedSaid {
	const all = stayed
		.map(({ path, why, needed, bytes }) => ({
			path,
			why,
			needed: needed !== false,
			...(bytes === undefined ? {} : { bytes }),
		}))
		.sort((a, b) =>
			a.needed === b.needed ? (a.path < b.path ? -1 : 1) : a.needed ? -1 : 1,
		);
	return {
		...namesOf(all.map((one) => ({ ...one, path: pathSaid(one.path) }))),
		stayedNeeded: all.filter(({ needed }) => needed).length,
	};
}

/** `value` where it is a count, a whole number from none up. */
function countIn(value: unknown): number | undefined {
	return typeof value === "number" && Number.isSafeInteger(value) && value >= 0
		? value
		: undefined;
}

/**
 * What a done file's `scratch` says stayed where it was packed, as
 * an arrival says it on, or nothing where it names no list. A done
 * file lies where a fenced command can write one, so its word is
 * taken only as far as it is in shape: its names in its own order,
 * each path and why cut and on one line, as many as
 * {@link namesOf} has room for. One it names without saying whether
 * it is needed, as a harness from before this does, and one out of
 * shape are each counted needed, since a machine is turned down on
 * that count. Those it only counts are counted needed where it says
 * no count of its own; a count of its own is taken where it is no
 * fewer than those it names as needed or out of shape.
 */
export function packedSaidIn(scratch: unknown): StayedSaid | undefined {
	if (!isRecord(scratch) || !Array.isArray(scratch.stayed)) return undefined;
	const inShape: StayedNamed[] = [];
	for (const one of scratch.stayed) {
		if (!isRecord(one)) continue;
		const { path, why, needed } = one;
		if (typeof path !== "string" || typeof why !== "string") continue;
		const bytes = countIn(one.bytes);
		inShape.push({
			...(bytes === undefined ? {} : { bytes }),
			path: pathSaidOn(path),
			// Cut before it is folded: a done file may hold 64 MiB of it.
			why: codesShown(cutWhole(oneLine(why.slice(0, 4 * WHY_SAID)), WHY_SAID)),
			needed: needed !== false,
		});
	}
	const outOfShape = scratch.stayed.length - inShape.length;
	const counted = countIn(scratch.more) ?? 0;
	const listed = inShape.filter((one) => one.needed).length + outOfShape;
	const said = countIn(scratch.stayedNeeded);
	return {
		...namesOf(inShape, outOfShape + counted),
		stayedNeeded:
			said === undefined ? listed + counted : Math.max(said, listed),
	};
}
