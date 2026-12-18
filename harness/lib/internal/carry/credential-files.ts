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
 * with a rules file the carry writes, with a folder that holds no
 * list, and told to pass over no line. Some of its rules name a
 * file by what it is called and nothing in it, as a key store is,
 * so each copy also lies there under the last part of its own name,
 * in a folder of its number, and a finding on either keeps it.
 *
 * gitleaks says nothing of a file it passes over: an archive, a
 * database, whatever it takes for no text. And it says of a folder
 * it couldn't read what it says of one that holds no credential. So
 * the carry ends each numbered copy with a line of its own, made by
 * chance for this read, and gives gitleaks a rule that finds that
 * line: a copy the rule doesn't name was read by nothing, and stays.
 * And it lays one file more among the copies, holding what
 * gitleaks' own rules name a private key, and believes a report
 * only where both name that file. The line follows blank lines
 * enough that no rule reads it as one with what stands before it.
 *
 * Whatever isn't read stays, said with why: every file, where
 * gitleaks isn't in the system's own profile (system-program.ts;
 * the one a folder on the path names may be a checkout's), ended
 * badly or took too long, where its report is no list of findings
 * or names a file it wasn't given, and where the copies couldn't be
 * laid; a file larger than a carry reads, or past what it reads in
 * all, the smallest read first; and one that can't be opened as a
 * plain file, by a way that holds no link. A carry is refused for a
 * read only where more files stay than a patch leaves out by name
 * (start-folder.ts).
 *
 * The copies lie in a folder of pi's state, which no carry takes,
 * on the disk that already holds the files they were copied from,
 * each for its owner alone; inside a fence, which may write none of
 * pi's state, in the temporary folder. The folder is taken away when
 * the read ends, and one a killed read left is taken away by the
 * next read made there.
 *
 * A machine no person sits at, a room, is emptied and taken away
 * once its sessions have left, so a file kept back there is lost,
 * and nothing on it is the person's own that another machine isn't
 * to see. A carry from a room reads none, every file made or
 * changed since its session began goes, and a session there doesn't
 * say `credential-files` among what its carry leaves
 * ({@link leavesHere}).
 *
 * Not held: a link among them goes unread, since a patch carries
 * where it leads and nothing of what lies there. An older file that
 * goes after all (older-files.ts) goes unread: the commit checked
 * out holds what it holds, and goes too. A credential in a file git
 * tracks goes with the tree's changes, as any change does. A
 * credential gitleaks' rules don't know goes. And a tree the session
 * or its hypha holds by a record goes whole, every file never added
 * with it, read by nothing. A file made or written again after this
 * read stays by another hand (never-added.ts).
 */

import { randomBytes } from "node:crypto";
import {
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { link, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { EXIT_TIMED_OUT, spawnExec } from "../../core/exec/index.ts";
import { pathInTree, readPlainAll } from "../../core/work/plain-file.ts";
import {
	codesShown,
	cutWhole,
	oneLine,
	plainQuotes,
} from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { onRoom } from "../away/room.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { stateDir } from "../paths.ts";
import { systemProgram } from "../sandbox/system-program.ts";
import { sized } from "./log-copy.ts";
import { messageOf } from "./message.ts";
import { CARRY_LEAVES, named } from "./older-files.ts";
import { staleFoldersGone } from "./stale-folders.ts";

/**
 * What a session's presence says among what its carry leaves where
 * this file's read stands before each file never added that would
 * go: whoever moves a session lets it leave a checkout holding such
 * files only on this word of its own.
 */
const CREDENTIAL_FILES = "credential-files";

/** How long gitleaks may take over one checkout's files. */
export const CREDENTIALS_READ_MS = 30_000;

/** The largest file a carry reads for a credential; a larger one stays unread. */
const READ_OF_ONE = 8 * 1024 * 1024;

/** The most a carry reads for a credential in all; a file that would take it past that stays unread. */
const READ_IN_ALL = 64 * 1024 * 1024;

/** How many of the files that stayed are named to the session. */
const NAMES_SAID = 10;

/** The most characters of what gitleaks wrote as it ended badly that are said on. */
const ENDED_SAID = 200;

/** What the folder a read copies into is named by, where it is made. */
const READS = "pi-carry-reads-";

/** How many of its clocks old a folder of copies is before the next read takes it away: no read still going is as old. */
const STALE_AFTER = 20;

/** The rule that finds the line a carry ends each copy with. */
const LAID_RULE = "carry-laid";

/** How many blank lines stand before that line: more than any of gitleaks' rules reads across. */
const BLANK_BEFORE = 8;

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

/** Each word for why a file went unread, which a read made inside a fence may pass out of it. */
const UNREAD = [
	"size",
	"unopened",
	"kind",
	"program",
	"clock",
	"ended",
	"report",
	"laying",
] as const;

/** Why a file went unread. */
type Unread = (typeof UNREAD)[number];

/** What is said for each word of why a file went unread, by what `read` is made with. */
function because(code: Unread, read: ReadWith = {}): string {
	const said: Readonly<Record<Unread, string>> = {
		size: `a carry reads no file larger than ${sized(read.largest ?? READ_OF_ONE)} for a credential, and no more than ${sized(read.inAll ?? READ_IN_ALL)} of them in all`,
		unopened:
			"a carry reads only a plain file it can open, by a way from the checkout's top that holds no link",
		kind: "gitleaks passes over a file it takes for an archive, a database or another that is no text",
		program:
			"gitleaks isn't in the system's own profile on this machine, where only root puts programs, or couldn't be started",
		clock: `gitleaks took longer than ${(read.clockMs ?? CREDENTIALS_READ_MS) / 1000} seconds`,
		ended: "gitleaks ended badly",
		report:
			"gitleaks' report doesn't hold up, so a carry believes it of no file",
		laying: "a carry couldn't lay the copies gitleaks reads",
	};
	return said[code];
}

/**
 * What is said for `codes`, the words a read made inside a fence
 * gave for why files went unread: this package's sentence for each
 * it knows, and nothing of what else was written there.
 */
export function unreadBecause(codes: unknown): string {
	const said: readonly unknown[] = Array.isArray(codes) ? codes : [];
	const known = UNREAD.filter((code) => said.includes(code));
	return known.length === 0
		? "its read, run inside this session's fence, gave no why a carry knows"
		: known.map((code) => because(code)).join("; ");
}

/** The files never added that stay in a checkout, read as holding a credential or not read for one. */
export interface Kept {
	/** How many gitleaks named as holding one. */
	readonly matched: number;
	/** How many nothing read. */
	readonly unread: number;
	/** Why those went unread; absent where none did. */
	readonly why?: string;
	/** That why as words a read made inside a fence passes out of it; absent where none did. */
	readonly codes?: readonly string[];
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
	/** The gitleaks that is run; the one in the system's own profile where left out. */
	readonly program?: string;
	/** Where the folder it copies into is made; a folder of pi's state, else the temporary folder, where left out. */
	readonly temporary?: string;
	/** The largest file read. */
	readonly largest?: number;
	/** The most read in all. */
	readonly inAll?: number;
	/** How long gitleaks may take. */
	readonly clockMs?: number;
}

/** Thrown where gitleaks' answer is believed of no file, with the word for why and what more is said of it. */
class Unbelieved extends Error {
	readonly code: Unread;
	readonly detail: string | undefined;

	constructor(code: Unread, detail?: string) {
		super(code);
		this.code = code;
		this.detail = detail;
	}
}

/** What gitleaks' report says of the copies: the numbers of those a rule of its own names, and of those the carry's rule does. */
interface Found {
	readonly matched: ReadonlySet<number>;
	readonly read: ReadonlySet<number>;
}

/** What the report at `file` says of the copies, the file laid among them being `laid`; throws `Unbelieved` where it holds up as no report of them. */
function foundIn(file: string, laid: number): Found {
	let said: unknown;
	try {
		said = JSON.parse(readFileSync(file, "utf8"));
	} catch {
		// No file, or no JSON: it reported nothing.
		said = undefined;
	}
	if (!Array.isArray(said)) {
		throw new Unbelieved("report", "it is no list of findings");
	}
	const matched = new Set<number>();
	const read = new Set<number>();
	for (const finding of said) {
		const { File: of, RuleID: rule } = (finding ?? {}) as {
			File?: unknown;
			RuleID?: unknown;
		};
		const held =
			typeof of === "string"
				? /^read\/(staged)\/(\d{1,9})$|^read\/named\/(\d{1,9})\/[^/]+$/.exec(of)
				: null;
		const number = held === null ? Number.NaN : Number(held[2] ?? held[3]);
		if (!(number <= laid)) {
			throw new Unbelieved("report", "it names a file gitleaks wasn't given");
		}
		if (rule !== LAID_RULE) matched.add(number);
		else if (held?.[1] !== undefined) read.add(number);
	}
	if (!matched.has(laid) || !read.has(laid)) {
		throw new Unbelieved(
			"report",
			"it doesn't name the file a carry lays for gitleaks to find",
		);
	}
	return { matched, read };
}

/** gitleaks at `program`, run by `read` in `folder` over the copies it holds, the file laid among them being `laid`: what it found. Throws `Unbelieved`. */
async function asked(
	read: ReadWith,
	program: string,
	folder: string,
	laid: number,
): Promise<Found> {
	const clockMs = read.clockMs ?? CREDENTIALS_READ_MS;
	const ran = await spawnExec({ timeoutMs: clockMs, cwd: folder })(program, [
		"dir",
		"read",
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
	]);
	if (ran.code === EXIT_TIMED_OUT) throw new Unbelieved("clock");
	if (ran.code !== 0) {
		if (/\bENOENT\b/.test(ran.stderr)) throw new Unbelieved("program");
		// gitleaks' own words, of copies under numbers: said on one
		// line, cut, and inside nothing they can close.
		const wrote = cutWhole(
			plainQuotes(codesShown(oneLine(ran.stderr))),
			ENDED_SAID,
		);
		throw new Unbelieved(
			"ended",
			`it ended ${ran.code}${wrote === "" ? "" : `, saying '${wrote}'`}`,
		);
	}
	return foundIn(join(folder, "report.json"), laid);
}

/** The folder `read` copies into, made in the first place that takes one, each folder a killed read left there taken away first; throws as the last did where none does. */
function copiesFolder(read: ReadWith): string {
	const places =
		read.temporary === undefined
			? [stateDir("carry-reads"), tmpdir()]
			: [read.temporary];
	const stale = STALE_AFTER * (read.clockMs ?? CREDENTIALS_READ_MS);
	let refused: unknown;
	for (const place of places) {
		try {
			if (read.temporary === undefined) mkdirSync(place, { recursive: true });
			staleFoldersGone(place, READS, stale);
			return mkdtempSync(join(place, READS));
		} catch (error) {
			refused = error;
		}
	}
	throw refused;
}

/** `matched` and `unread` as what a read made with `read` answers, each word of `whys` said with what more is known of it: nothing where none stays. */
function keptAs(
	read: ReadWith,
	matched: readonly string[],
	unread: readonly string[],
	whys: ReadonlyMap<Unread, string | undefined>,
): Kept | undefined {
	if (matched.length + unread.length === 0) return undefined;
	const why = [...whys]
		.map(([code, detail]) =>
			detail === undefined
				? because(code, read)
				: `${because(code, read)}: ${detail}`,
		)
		.join("; ");
	return {
		matched: matched.length,
		unread: unread.length,
		...(unread.length === 0 ? {} : { why, codes: [...whys.keys()] }),
		names: [...matched, ...unread],
	};
}

/**
 * The read of `names`, files never added in the checkout at `top`,
 * made with `read` by the gitleaks at `program` over copies laid in
 * `folder`, which is the carry's own and empty. Throws where no
 * file is believed read: `Unbelieved`, or whatever kept the copies
 * from being laid.
 */
async function readIn(
	read: ReadWith,
	program: string,
	folder: string,
	top: string,
	names: readonly string[],
): Promise<Kept | undefined> {
	const largest = read.largest ?? READ_OF_ONE;
	const inAll = read.inAll ?? READ_IN_ALL;
	const line = `${LAID_RULE}-${randomBytes(16).toString("hex")}`;
	const ends = Buffer.from(`${"\n".repeat(BLANK_BEFORE)}${line}\n`);
	const staged = join(folder, "read", "staged");
	mkdirSync(staged, { recursive: true });
	mkdirSync(join(folder, "read", "named"));
	mkdirSync(join(folder, "none"));
	writeFileSync(
		join(folder, "rules.toml"),
		`[extend]\nuseDefault = true\n\n[[rules]]\nid = "${LAID_RULE}"\nregex = '''${line}'''\n`,
		{ mode: 0o600 },
	);
	const unread = new Map<string, Unread>();
	const sizes = new Map<string, number>();
	for (const name of names) {
		try {
			const held = lstatSync(join(top, name));
			// A link goes as where it leads, which holds no credential.
			if (held.isFile()) sizes.set(name, held.size);
			else if (!held.isSymbolicLink()) unread.set(name, "unopened");
		} catch {
			// Gone since it was listed: nothing of it goes.
		}
	}
	// The smallest first, so the most files go under what is read in all.
	const bySize = [...sizes].sort(([, one], [, other]) => one - other);
	const copied: string[] = [];
	let taken = 0;
	for (const [name, size] of bySize) {
		if (size > largest || taken + size > inAll) {
			unread.set(name, "size");
			continue;
		}
		// Opened once and read from that opening, so what gitleaks
		// reads is one plain file's bytes and never where a link leads.
		const path = pathInTree(top, name);
		const bytes = path === undefined ? undefined : readPlainAll(path, largest);
		if (bytes === undefined) {
			unread.set(name, "unopened");
			continue;
		}
		const nth = String(copied.length);
		await writeFile(join(staged, nth), Buffer.concat([bytes, ends]), {
			mode: 0o600,
			flag: "wx",
		});
		mkdirSync(join(folder, "read", "named", nth));
		await link(
			join(staged, nth),
			join(folder, "read", "named", nth, basename(name)),
		);
		taken += bytes.length;
		copied.push(name);
	}
	const matched = new Set<string>();
	if (copied.length > 0) {
		const laid = copied.length;
		writeFileSync(join(staged, String(laid)), `${LAID}${ends}`, {
			mode: 0o600,
		});
		const found = await asked(read, program, folder, laid);
		copied.forEach((name, nth) => {
			if (found.matched.has(nth)) matched.add(name);
			else if (!found.read.has(nth)) unread.set(name, "kind");
		});
	}
	return keptAs(
		read,
		names.filter((name) => matched.has(name)),
		names.filter((name) => unread.has(name)),
		new Map([...new Set(unread.values())].map((code) => [code, undefined])),
	);
}

/**
 * A read of the files never added that would go with a carry, as
 * the note above tells, made with `read`.
 */
export function credentialsRead(read: ReadWith = {}): ReadsCredentials {
	return async (top, names) => {
		if (names.length === 0) return undefined;
		// Believed of no file: every one stays.
		const none = (code: Unread, detail?: string) =>
			keptAs(read, [], names, new Map([[code, detail]]));
		let folder: string | undefined;
		try {
			const program = read.program ?? systemProgram("gitleaks");
			if (program === undefined) return none("program");
			folder = copiesFolder(read);
			return await readIn(read, program, folder, top, names);
		} catch (error) {
			return error instanceof Unbelieved
				? none(error.code, error.detail)
				: none("laying", messageOf(error));
		} finally {
			if (folder !== undefined) tidyTree(folder);
		}
	};
}

/** The read a carry from this machine makes, by `env`; nothing on a room, which reads none. */
export function readsHere(
	env: NodeJS.ProcessEnv = process.env,
): ReadsCredentials | undefined {
	return onRoom(env) ? undefined : credentialsRead();
}

/**
 * What a session whose environment is `env` says its carry leaves
 * where it lies: every word of `CARRY_LEAVES` but, on a room, the
 * one for the read a carry from there doesn't make. The carry is
 * made by this process, which reads by its own environment
 * ({@link readsHere}), so the word is said only where neither names
 * a room.
 */
export function leavesHere(
	env: NodeJS.ProcessEnv = process.env,
): readonly string[] {
	return onRoom(env) || onRoom()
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
		return `${stayed} The read was made inside this session's fence, which passes out no name of ${one ? "it" : "them"}. Ask for ${one ? "it" : "one"} where it is needed.`;
	}
	const more = all - said.length;
	const rest = more > 0 ? `, and ${count(more, "more", "more")}` : "";
	return `${stayed} ${one ? "Its name" : "Their names"}, as the checkout gives ${one ? "it" : "them"} and nothing checked: ${said.join(", ")}${rest}. Ask for ${one ? "it" : "one"} where it is needed.`;
}
