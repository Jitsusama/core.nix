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
 * Not all of it goes. What stays is named, once at its top, with why:
 *
 * - the quest's temporary folder, `tmp`, which is never shared;
 * - build output, which is made again: a `target` or `node_modules`,
 *   and a `result` or `result-NAME`, as nix names its links;
 * - a hidden name, and a git checkout, by the `.git` it holds: a file
 *   nobody sees and a checkout's hooks are how a laid file is run
 *   later without anyone asking;
 * - a file named for a secret, by the names a node refuses to hand a
 *   worker ({@link namesASecret}): an archive shows a node one name,
 *   its own, so what it holds is judged here;
 * - a link, a pipe, a socket or a device;
 * - a file past 64 MiB, and the largest files past 448 MiB in all,
 *   the archive's own bytes: a share takes one file of a scratch up
 *   to 512 MiB ({@link BOUNDS}).
 *
 * What the harness keeps in a scratch (its handover, its records of
 * arrivals and of workers' runs, Go's caches, its note of writes
 * outside the quest's trees) is no session's, so it neither goes nor
 * is named; anything else under one of those names stays, and is.
 *
 * The machine it lands on judges every name again by these rules: the
 * archive is the leaving session's word, and a fenced command can
 * write one. A name is judged in lower case on both machines, since
 * a disk that folds case lays `Handover` into the harness's own
 * `handover`.
 */

import { codesShown } from "../../mesh/one-line.ts";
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

/** A path of the scratch that stayed, a folder's ending `/`, and why. */
export interface Stayed {
	readonly path: string;
	readonly why: string;
}

/** What stayed, as a record says it: the first named, the rest counted. */
export interface StayedSaid {
	readonly stayed: readonly Stayed[];
	readonly more?: number;
}

/** Why each kind stays, as a record says it. */
export const WHY = {
	tmp: "the quest's temporary folder",
	built: "build output",
	hidden: "a hidden name",
	checkout: "a git checkout",
	link: "a link",
	other: "neither a plain file nor a folder",
	large: (bounds: Bounds) => `larger than ${sizeSaid(bounds.fileBytes)}`,
	pastBytes: (bounds: Bounds) => `past ${sizeSaid(bounds.archiveBytes)} in all`,
	pastEntries: (bounds: Bounds) => `past ${bounds.entries} entries in all`,
	longPath: "a path longer than an archive can name",
	kept: "a name the harness keeps",
	secret: "named for a secret",
	moved: "not where the walk found it",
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
const OUTSIDE_WRITES = "outside-writes.jsonl";
const BUILT = ["target", "node_modules"];
const NIX_LINK = /^result(-.*)?$/;

/** Whether `name`, as it is spelled, is one of the harness's own. */
function isOwn(name: string): boolean {
	return (
		name === HANDOVER ||
		name === ARRIVALS ||
		name === CACHE ||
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

const PRIVATE_KEYS = ["id_rsa", "id_ecdsa", "id_ed25519", "id_dsa"];
const KEY_ENDS = [".pem", ".key", ".p12", ".pfx", ".tpm"];
const SECRET_WORDS = ["token", "tokens", "credential", "credentials"];
const CARRIED_ENDS = [".bundle", ".patch", ".jsonl", ".done.json"];

/**
 * Whether a file or folder named `name` holds a secret, as its name
 * says: a harness's login, a private key, a certificate's or a TPM's
 * key, a netrc, or one with the word token or credentials in its
 * name that doesn't end as a carry's own files do. These are the
 * names a node refuses to hand a worker.
 */
function namesASecret(name: string): boolean {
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
		lower === "auth.json" ||
		lower === ".netrc" ||
		(worded && !CARRIED_ENDS.some(ends))
	);
}

/**
 * Why an entry named `name` stays whatever it is, `top` saying it
 * lies right in the scratch; nothing where its name keeps it from
 * nothing.
 */
export function staysByName(name: string, top: boolean): string | undefined {
	const lower = name.toLowerCase();
	if (name.startsWith(".")) return WHY.hidden;
	if (top && lower === TMP) return WHY.tmp;
	if (BUILT.includes(lower) || NIX_LINK.test(lower)) return WHY.built;
	if (namesASecret(name)) return WHY.secret;
	return undefined;
}

/**
 * Why the path `path` of an archive may not be laid in a scratch, or
 * nothing where it may: every part is held to the names that stay and
 * to the harness's own, and a path from the root, one that climbs
 * and one with an empty name in it are refused.
 */
export function whyNotLaid(path: string): string | undefined {
	const parts = path.split("/");
	for (const [at, part] of parts.entries()) {
		if (part === "") return "a path from the root, or with an empty name";
		if (part === "." || part === "..") return "a path that climbs";
		if (at === 0 && isHarnessOwn(part)) return WHY.kept;
		const stays = staysByName(part, at === 0);
		if (stays !== undefined) return stays;
	}
	return undefined;
}

/**
 * `stayed` as a record says it: by path, the first
 * {@link STAYED_NAMED} named, each path cut and said on one line,
 * whatever its name holds, the rest counted.
 */
export function saidOf(stayed: readonly Stayed[]): StayedSaid {
	const sorted = [...stayed].sort((a, b) => (a.path < b.path ? -1 : 1));
	const named = sorted.slice(0, STAYED_NAMED).map(({ path, why }) => ({
		path: codesShown(
			path.length <= PATH_SAID ? path : `${path.slice(0, PATH_SAID)}...`,
		),
		why,
	}));
	const more = sorted.length - named.length;
	return more === 0 ? { stayed: named } : { stayed: named, more };
}
