/**
 * The files never added that stay in the checkout a session was
 * started in, read as holding a credential.
 *
 * A file never added goes with its session's carry where it was made
 * or changed since the session began (older-files.ts). Such a file
 * may be a credential: a key a program wrote there, a token the
 * person saved beside their work while the session ran. A carry
 * takes it to a machine other sessions share, and a credential never
 * leaves the person's own machine by one. So each file that would go
 * is read first, by gitleaks under its own rules, and one it names
 * stays in the checkout, which stays whole on the machine it is on;
 * the carry counts those, names them to the session, and goes on.
 *
 * gitleaks takes its rules and a list of findings to pass over from
 * the folder it is asked of, passes over a line that says to, and
 * its own rules pass over a file by where it lies: a lock file, a
 * folder of packages, a picture. Each of those is the checkout's to
 * write, so none is read. A file is copied under a number into a
 * folder of the carry's own, and gitleaks is asked of that folder
 * with a rules file the carry writes, which only takes gitleaks'
 * own, with a folder that holds no list, and told to pass over no
 * line. That folder is made in the login's runtime folder, which no
 * disk keeps and no carry takes, so a read that is ended midway
 * leaves no copy where a later carry would take it; where none is
 * known or it can't be written, as inside a fence, in the temporary
 * folder. It is taken away when the read ends.
 *
 * gitleaks says of a folder it couldn't read what it says of one
 * that holds no credential. So the carry lays one file more among
 * the copies, holding what gitleaks' rules name a private key, and
 * believes a report only where it names that file. A gitleaks that
 * isn't on the path, ended badly or took too long, or whose report
 * is no list of findings or names a file it wasn't given, is
 * believed of no file: every file it was to read stays, said with
 * why. So does a file larger than a carry reads, which nothing
 * reads. A carry is never refused for a read: what isn't read stays.
 *
 * A machine no person sits at, a room, is emptied and taken away
 * once its sessions have left, so a file kept back there is lost,
 * and nothing on it is the person's own that another machine isn't
 * to see. A carry from a room reads none, every file made or
 * changed since its session began goes, and a session there doesn't
 * say `credential-files` among what its carry leaves
 * ({@link leavesHere}).
 *
 * Each file never added that does go is named with its bytes in the
 * done file (`neverAdded`), for whoever reads what a carry took.
 *
 * Not held: a link among them goes unread, since a patch carries
 * where it leads and nothing of what lies there. An older file that
 * goes after all (older-files.ts) goes unread: the commit checked
 * out holds what it holds, and goes too. A credential in a
 * file git tracks goes with the tree's changes, as any change does.
 * A credential gitleaks' rules don't know goes. A file changed
 * between this read and the making of the patch goes as it then is.
 * And a tree the session or its hypha holds by a record goes whole,
 * every file never added with it, read by nothing.
 */

import {
	constants,
	copyFileSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { EXIT_TIMED_OUT, spawnExec } from "../../core/exec/index.ts";
import { plainQuotes } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { onRoom } from "../away/room.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { runtimeDir } from "../paths.ts";
import { sized } from "./log-copy.ts";
import { messageOf } from "./message.ts";
import { CARRY_LEAVES, named } from "./older-files.ts";

/**
 * What a session's presence says among what its carry leaves where
 * this file's read stands before each file never added that would
 * go: whoever moves a session lets it leave a checkout holding such
 * files only on this word of its own.
 */
const CREDENTIAL_FILES = "credential-files";

/** How long gitleaks may take over one checkout's files. */
const CREDENTIALS_READ_MS = 30_000;

/** The largest file a carry reads for a credential; a larger one stays unread. */
const READ_OF_ONE = 8 * 1024 * 1024;

/** The most a carry reads for a credential in all; a file that would take it past that stays unread. */
const READ_IN_ALL = 64 * 1024 * 1024;

/** How many of the files that stayed are named to the session. */
const NAMES_SAID = 10;

/** How many of the files that went a done file names; every one is counted. */
const NAMED_MOST = 500;

/** What the folder a read copies into is named by, where it is made. */
const READS = "pi-carry-reads-";

/** The rules gitleaks reads by: its own, and nothing of a checkout's. */
const RULES = "[extend]\nuseDefault = true\n";

/**
 * What the carry lays among the copies for gitleaks to find: no key,
 * and written in parts so that no reader of this file takes it for
 * one.
 */
const LAID = [
	["-----BEGIN", "PRIVATE", "KEY-----"].join(" "),
	"laid by a carry for gitleaks to find: it holds no key, and a report that leaves it out is believed of no file",
	["-----END", "PRIVATE", "KEY-----"].join(" "),
	"",
].join("\n");

/** The files never added that stay in a checkout, read as holding a credential or not read for one. */
export interface Kept {
	/** How many gitleaks named as holding one. */
	readonly matched: number;
	/** How many nothing read. */
	readonly unread: number;
	/** Why those went unread; absent where none did. */
	readonly why?: string;
	/**
	 * Their names as git gives each from the checkout's top, those
	 * read as holding one first; none where they were read inside a
	 * fence, whose pack reads them again itself.
	 */
	readonly names: readonly string[];
}

/**
 * Of `names`, files never added in the checkout at `top` that would
 * go with a carry, those that stay as the note above tells; nothing
 * where none does. It never throws.
 */
export type ReadsCredentials = (
	top: string,
	names: readonly string[],
) => Promise<Kept | undefined>;

/** What a read is made with, each left out but by a case. */
export interface ReadWith {
	/** The gitleaks that is run; the one on the path where left out. */
	readonly program?: string;
	/** Where the folder it copies into is made; the login's runtime folder, else the temporary folder, where left out. */
	readonly temporary?: string;
	/** The largest file read. */
	readonly largest?: number;
	/** The most read in all. */
	readonly inAll?: number;
	/** How long gitleaks may take. */
	readonly clockMs?: number;
}

/** A file never added that went with a carry. */
export interface Went {
	/** Its name as git gives it from the checkout's top. */
	readonly name: string;
	/** Its size as it lay when the checkout was read. */
	readonly bytes: number;
}

/** Thrown where gitleaks' answer is believed of no file, with why. */
class Unbelieved extends Error {}

/** The numbers of the copies gitleaks' report at `file` names, the file laid among them being `laid`; throws `Unbelieved` where it holds up as no report of them. */
function namedIn(file: string, laid: number): ReadonlySet<number> {
	let said: unknown;
	try {
		said = JSON.parse(readFileSync(file, "utf8"));
	} catch {
		// No file, or no JSON: it reported nothing.
		said = undefined;
	}
	if (!Array.isArray(said)) {
		throw new Unbelieved("gitleaks wrote no report a carry can read");
	}
	const numbers = new Set<number>();
	for (const finding of said) {
		const of: unknown = (finding as { File?: unknown } | null)?.File;
		const held = typeof of === "string" ? /^staged\/(\d{1,9})$/.exec(of) : null;
		const number = held === null ? Number.NaN : Number(held[1]);
		if (!(number <= laid)) {
			throw new Unbelieved("gitleaks named a file it wasn't given");
		}
		numbers.add(number);
	}
	if (!numbers.has(laid)) {
		throw new Unbelieved(
			"gitleaks didn't name the file a carry lays for it to find, so its report is believed of no file",
		);
	}
	return numbers;
}

/** gitleaks, run by `read` in `folder` over the `copies` copies it holds and the file laid after them: the numbers of those it names. Throws `Unbelieved`. */
async function asked(
	read: ReadWith,
	folder: string,
	copies: number,
): Promise<ReadonlySet<number>> {
	const clockMs = read.clockMs ?? CREDENTIALS_READ_MS;
	const ran = await spawnExec({ timeoutMs: clockMs, cwd: folder })(
		read.program ?? "gitleaks",
		[
			"dir",
			"staged",
			"--config",
			"rules.toml",
			"--gitleaks-ignore-path",
			"none",
			"--ignore-gitleaks-allow",
			"--no-banner",
			"--redact",
			"--log-level",
			"error",
			"--report-format",
			"json",
			"--report-path",
			"report.json",
			"--exit-code",
			"0",
		],
	);
	if (ran.code === EXIT_TIMED_OUT) {
		throw new Unbelieved(`gitleaks took longer than ${clockMs / 1000} seconds`);
	}
	if (ran.code !== 0) {
		throw new Unbelieved(
			/\bENOENT\b/.test(ran.stderr)
				? "gitleaks isn't on this machine's path, or couldn't be started"
				: `gitleaks ended ${ran.code}`,
		);
	}
	return namedIn(join(folder, "report.json"), copies);
}

/** The folder `read` copies into, made in the first place that takes one; throws as the last did where none does. */
function copiesFolder(read: ReadWith): string {
	const places =
		read.temporary === undefined ? [runtimeDir(), tmpdir()] : [read.temporary];
	let refused: unknown;
	for (const place of places) {
		if (place === undefined) continue;
		try {
			return mkdtempSync(join(place, READS));
		} catch (error) {
			refused = error;
		}
	}
	throw refused;
}

/** `kept` as what a read answers: nothing where none stays. */
function keptAs(
	matched: readonly string[],
	unread: readonly string[],
	whys: readonly string[],
): Kept | undefined {
	if (matched.length + unread.length === 0) return undefined;
	return {
		matched: matched.length,
		unread: unread.length,
		...(unread.length === 0 ? {} : { why: [...new Set(whys)].join("; ") }),
		names: [...matched, ...unread],
	};
}

/**
 * A read of the files never added that would go with a carry, as
 * the note above tells, made with `read`.
 */
export function credentialsRead(read: ReadWith = {}): ReadsCredentials {
	const largest = read.largest ?? READ_OF_ONE;
	const inAll = read.inAll ?? READ_IN_ALL;
	const over = `each is larger than the ${sized(largest)} a carry reads of one file, or would take what it reads past ${sized(inAll)} in all`;
	return async (top, names) => {
		if (names.length === 0) return undefined;
		let folder: string;
		try {
			folder = copiesFolder(read);
		} catch (error) {
			return keptAs([], names, [
				`a carry couldn't make the folder it copies them to: ${messageOf(error)}`,
			]);
		}
		const unread: string[] = [];
		const whys: string[] = [];
		const copied: string[] = [];
		try {
			mkdirSync(join(folder, "staged"));
			mkdirSync(join(folder, "none"));
			writeFileSync(join(folder, "rules.toml"), RULES);
			let taken = 0;
			for (const name of names) {
				let held: ReturnType<typeof lstatSync>;
				try {
					held = lstatSync(join(top, name));
				} catch {
					// Gone since it was listed: nothing of it goes.
					continue;
				}
				// A link goes as where it leads, which holds no credential.
				if (!held.isFile()) continue;
				if (held.size > largest || taken + held.size > inAll) {
					unread.push(name);
					whys.push(over);
					continue;
				}
				try {
					copyFileSync(
						join(top, name),
						join(folder, "staged", String(copied.length)),
						constants.COPYFILE_FICLONE,
					);
				} catch {
					unread.push(name);
					whys.push(
						`${unread.length === 1 ? "it" : "each"} couldn't be copied to be read`,
					);
					continue;
				}
				taken += held.size;
				copied.push(name);
			}
			if (copied.length === 0) return keptAs([], unread, whys);
			writeFileSync(join(folder, "staged", String(copied.length)), LAID);
			const numbers = await asked(read, folder, copied.length);
			return keptAs(
				copied.filter((_, nth) => numbers.has(nth)),
				unread,
				whys,
			);
		} catch (error) {
			// Believed of no file: each it was to read stays with the rest.
			const why =
				error instanceof Unbelieved
					? error.message
					: `a carry couldn't lay them to be read: ${messageOf(error)}`;
			return keptAs([], [...copied, ...unread], [why]);
		} finally {
			tidyTree(folder);
		}
	};
}

/** The read a carry from this machine makes, by `env`; nothing on a room, which reads none. */
export function readsHere(
	env: NodeJS.ProcessEnv = process.env,
): ReadsCredentials | undefined {
	return onRoom(env) ? undefined : credentialsRead();
}

/** What a session on this machine says its carry leaves where it lies, by `env`: every word of `CARRY_LEAVES` but, on a room, the one for the read a carry from there doesn't make. */
export function leavesHere(
	env: NodeJS.ProcessEnv = process.env,
): readonly string[] {
	return onRoom(env)
		? CARRY_LEAVES.filter((word) => word !== CREDENTIAL_FILES)
		: CARRY_LEAVES;
}

/** What a session is told of the files never added that stayed in its checkout as read for a credential, or not read for one; nothing where none did. */
export function keptSaid(kept: Kept | undefined): string {
	if (kept === undefined) return "";
	const all = kept.matched + kept.unread;
	if (all === 0) return "";
	const one = all === 1;
	const why = kept.why === undefined ? "" : ` (${kept.why})`;
	const read = `${kept.matched} read as holding a credential`;
	const held =
		kept.unread === 0
			? read
			: kept.matched === 0
				? `${kept.unread} couldn't be read for a credential${why}`
				: `${read} and ${kept.unread} couldn't be read for one${why}`;
	const stayed = ` Of its files never added that would have gone, ${held}, so ${one ? "it" : "they"} stayed in the checkout and went with no carry.`;
	// A name is whatever its maker wrote, so each is said inside quotes
	// it can't close and marked as words nothing checked.
	const said = kept.names
		.slice(0, NAMES_SAID)
		.map((name) => `"${plainQuotes(named(name))}"`);
	if (said.length === 0) {
		return `${stayed} No name of ${one ? "it" : "them"} is said from inside this session's fence; a listing of that checkout names ${one ? "it" : "them"}.`;
	}
	const more = all - said.length;
	const rest = more > 0 ? `, and ${count(more, "more", "more")}` : "";
	return `${stayed} ${one ? "Its name" : "Their names"}, as the checkout gives ${one ? "it" : "them"} and nothing checked: ${said.join(", ")}${rest}. Ask for ${one ? "it" : "one"} where it is needed.`;
}

/**
 * The files never added that `went` with a carry of the checkout its
 * session was started in, as its done file names them: how many, how
 * many bytes in all, and each of the first `NAMED_MOST` by its name
 * with its bytes. Nothing where none went, or where they were read
 * inside a fence, which names none.
 */
export function neverAddedSaid(went: readonly Went[] | undefined): {
	readonly neverAdded?: {
		readonly count: number;
		readonly bytes: number;
		readonly files: readonly Went[];
	};
} {
	if (went === undefined || went.length === 0) return {};
	return {
		neverAdded: {
			count: went.length,
			bytes: went.reduce((sum, one) => sum + one.bytes, 0),
			files: went.slice(0, NAMED_MOST),
		},
	};
}
