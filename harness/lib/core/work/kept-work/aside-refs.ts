/**
 * The refs under `refs/pi-aside/` that hold ended trees' work, as
 * kept work a sweep may take once past its days.
 *
 * A sweep that takes an ended tree whose work no commit, branch or
 * remote held first writes that work as a commit under
 * `refs/pi-aside/` in the tree's repository (`../sweep-put-aside.ts`),
 * and until 16 December nothing ever removed such a ref: the store of
 * each repository grew by every tree taken so, ignored files and all.
 *
 * The refs lie in the repositories, and no sweep reads a repository
 * none of whose trees ended this run. So each putting aside leaves a
 * note naming the checkout whose repository now holds one, in a
 * folder of the work state folder ({@link ASIDE_CHECKOUTS}), and the
 * refs made before the notes were are found once from the sweep's own
 * log, which names the checkout of every one ({@link notesFromLog}).
 * A note goes once its repository holds no such ref, or once its
 * checkout is gone from a folder that still stands; where that folder
 * is gone too, as on a disk not mounted this hour, the note waits.
 *
 * A repository's refs are named a run before any of them goes: a note
 * says whether a run has read its repository whole, and until one has
 * every ref there is listed and none taken ({@link AsideRefs.named}).
 * So a repository git couldn't list at a machine's first run still
 * has its own.
 *
 * Each ref is listed for the rule in `goes.ts`: made at the moment
 * its own name carries, since a ref keeps no date of its own; kept
 * for the hyphae its commit's record says claimed its tree, where it
 * names any; and taken by deleting the ref only while it still names
 * the commit that was read, and never through a symbolic ref laid
 * there to the branch it names. The commit then stands in the repository
 * until git's own collection prunes it, two weeks on by git's default,
 * and can be named again by hand until then; after that it can't.
 *
 * A git that failed is never read as a repository with no ref: its
 * note stays and the failure is said. Nor is an answer that can't be
 * parted whole into refs, as one whose record holds the bytes the
 * fields are parted by: a record cut short there would read as
 * naming nobody, so no ref of that repository is judged.
 */

import { createHash } from "node:crypto";
import {
	createReadStream,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { isHyphaId } from "../../../internal/quest/creation/id.ts";
import { writeWhole } from "../../../internal/write-whole.ts";
import type { Exec } from "../../exec/index.ts";
import { oneLine } from "../stranded.ts";
import type { KeptWork } from "./goes.ts";

/**
 * The folder, in the work state folder, of the notes naming each
 * checkout whose repository holds a ref under `refs/pi-aside/`.
 */
export const ASIDE_CHECKOUTS = "aside-refs";

/** The file, in that folder, whose standing says the log was read for them. */
const FROM_LOG = ".read-from-log";

/** Where the refs lie in a repository. */
const ASIDE = "refs/pi-aside/";

/** What parts one ref's fields in git's answer, and what ends a ref. */
const FIELD = "\x1f";
const END = "\x1e";

/**
 * The line of a put-aside commit's record that names the hyphae, in
 * the word it was written by: a record made before the harness said
 * hypha says quest, and one read by neither word would name nobody
 * and go by its age alone.
 */
const CLAIMED =
	/^A (?:hypha|quest) claimed it(?: \(([^)\n]*)\))?, and its work went aside because /m;

/** The moment a ref's name opens with, as putting aside writes it. */
const STAMP = /^(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})Z-/;

/** The refs read, and the checkouts whose repository git couldn't list. */
export interface AsideRefs {
	readonly things: KeptWork[];
	readonly unread: { checkout: string; why: string }[];
	/** The checkouts whose notes went, their repository gone or holding no ref. */
	readonly dropped: string[];
	/**
	 * Says each repository read whole this run, for the first time,
	 * as one whose refs a run has named: asked once the run has said
	 * what it listed, so the refs there may go at a run after it.
	 */
	named(): void;
}

/** A note as it is kept: its checkout, and whether a run read it whole. */
interface Note {
	readonly checkout: string;
	readonly listed?: true;
}

/** The note a file holds, or nothing where it holds none whole. */
function noteIn(file: string): Note | undefined {
	try {
		const said: unknown = JSON.parse(readFileSync(file, "utf8"));
		if (typeof said !== "object" || said === null) return undefined;
		const checkout: unknown = Reflect.get(said, "checkout");
		if (typeof checkout !== "string") return undefined;
		return Reflect.get(said, "listed") === true
			? { checkout, listed: true }
			: { checkout };
	} catch {
		// Not there, half written, or a hand's: it names no checkout.
		return undefined;
	}
}

/** The note file of `checkout`, under `dir`. */
function noteFile(dir: string, checkout: string): string {
	const name = createHash("sha256").update(checkout).digest("hex");
	return join(dir, `${name.slice(0, 32)}.json`);
}

/**
 * Note, under `dir`, that the repository of `checkout` holds a ref
 * under `refs/pi-aside/`, so a later sweep reads it there. Written
 * whole; a note already there that names it is left as it is, and
 * one that names nothing, as a write cut short leaves, is written
 * again.
 */
export function noteAsideCheckout(dir: string, checkout: string): void {
	mkdirSync(dir, { recursive: true });
	const file = noteFile(dir, checkout);
	if (noteIn(file)?.checkout === checkout) return;
	writeWhole(file, `${JSON.stringify({ checkout })}\n`);
}

/** Every string under the key `asideIn` anywhere in `value`. */
function asideIns(value: unknown, into: Set<string>): void {
	if (Array.isArray(value)) {
		for (const one of value) asideIns(one, into);
	} else if (typeof value === "object" && value !== null) {
		for (const [key, held] of Object.entries(value)) {
			if (key === "asideIn" && typeof held === "string") into.add(held);
			else asideIns(held, into);
		}
	}
}

/**
 * Note each checkout the sweep's log at `log` says a tree's work was
 * put aside in, once: the refs made before notes were. A log that
 * isn't there notes nothing and is not read again; one that can't be
 * read whole leaves no mark, so the next run reads it. Answers how
 * many checkouts it found, or nothing where the log was read before.
 */
export async function notesFromLog(
	dir: string,
	log: string,
): Promise<number | undefined> {
	const read = join(dir, FROM_LOG);
	if (lstatSync(read, { throwIfNoEntry: false }) !== undefined) {
		return undefined;
	}
	const found = new Set<string>();
	if (lstatSync(log, { throwIfNoEntry: false })?.isFile()) {
		const input = createReadStream(log, "utf8");
		// Kept, since a reading that failed may end the lines below as
		// one that reached the log's end would.
		let failed: Error | undefined;
		input.once("error", (error) => {
			failed = error;
		});
		const lines = createInterface({
			input,
			crlfDelay: Number.POSITIVE_INFINITY,
		});
		for await (const line of lines) {
			if (!line.includes('"asideIn"')) continue;
			try {
				asideIns(JSON.parse(line), found);
			} catch {
				// A line cut short by a run that died names nothing whole.
			}
		}
		if (failed !== undefined) throw failed;
	}
	for (const checkout of found) noteAsideCheckout(dir, checkout);
	mkdirSync(dir, { recursive: true });
	writeFileSync(read, "");
	return found.size;
}

/** The checkouts noted under `dir`, each with its note's file. */
function noted(dir: string): (Note & { file: string })[] {
	let names: string[];
	try {
		names = readdirSync(dir).filter((name) => name.endsWith(".json"));
	} catch {
		// No folder yet: no work was ever put aside.
		return [];
	}
	return names.sort().flatMap((name) => {
		const file = join(dir, name);
		const note = noteIn(file);
		return note === undefined ? [] : [{ ...note, file }];
	});
}

/** When the ref `ref` was made, by its own name; no number where it carries none. */
function madeAt(ref: string): number {
	const at = STAMP.exec(ref.slice(ASIDE.length));
	if (at === null) return Number.NaN;
	const [year, month, day, hour, minute, second] = at.slice(1).map(Number);
	return Date.UTC(
		year ?? Number.NaN,
		(month ?? Number.NaN) - 1,
		day,
		hour,
		minute,
		second,
	);
}

/** The hyphae a put-aside commit's record names, and whether it names more than it lists. */
function claimedBy(record: string): Pick<KeptWork, "hyphae" | "hyphaeMore"> {
	const claimed = CLAIMED.exec(record);
	if (claimed === null) return {};
	const named = (claimed[1] ?? "").split(", ").filter((name) => name !== "");
	const hyphae = named.filter(isHyphaId);
	// Claimed, with none named, more than are named, or a name that is
	// no hypha's id: whose it was can't be read whole.
	return hyphae.length === 0 || hyphae.length < named.length
		? { hyphae, hyphaeMore: true }
		: { hyphae };
}

/** What a git that failed said, on one line. */
function said(result: {
	code: number;
	stdout: string;
	stderr: string;
}): string {
	const words = oneLine(result.stderr.trim() || result.stdout.trim());
	return words === "" ? `git ended ${result.code}` : words;
}

/** Whether `path` is a folder, not a link to one. */
function isOwnFolder(path: string): boolean {
	return lstatSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
}

/**
 * The refs git's answer `listed` names, each with its commit and its
 * record, or nothing where the answer can't be parted whole: a part
 * that is no ref with its two fields, or a ref named twice, as a
 * record holding the parting bytes would leave.
 */
function parted(
	listed: string,
): { ref: string; commit: string; record: string }[] | undefined {
	const parts = listed.split(END);
	// What follows the last ref's end is a line's end and nothing more.
	if (parts.pop()?.trim() !== "") return undefined;
	const refs = new Map<
		string,
		{ ref: string; commit: string; record: string }
	>();
	for (const part of parts) {
		const fields = part.replace(/^\n/, "").split(FIELD);
		const [ref = "", commit = "", record = ""] = fields;
		if (
			fields.length !== 3 ||
			!ref.startsWith(ASIDE) ||
			!/^[0-9a-f]{40,64}$/.test(commit) ||
			refs.has(ref)
		) {
			return undefined;
		}
		refs.set(ref, { ref, commit, record });
	}
	return [...refs.values()];
}

/**
 * Every ref under `refs/pi-aside/` in the repositories noted under
 * `dir`, as kept work, read by `exec`'s git, one call a repository.
 * A note whose repository holds no such ref is removed, and so is one
 * whose checkout is gone from a folder that still stands; one git
 * couldn't list, or whose answer can't be parted, is said in `unread`
 * and stays. A ref in a repository no run has read whole before is
 * marked to be listed first.
 */
export async function asideRefsKept(
	dir: string,
	exec: Exec,
): Promise<AsideRefs> {
	const firstRead: Note[] = [];
	const refs: AsideRefs = {
		things: [],
		unread: [],
		dropped: [],
		named: () => {
			for (const { checkout } of firstRead) {
				try {
					writeWhole(
						noteFile(dir, checkout),
						`${JSON.stringify({ checkout, listed: true })}\n`,
					);
				} catch {
					// Unwritten, so its refs are listed again and none goes.
				}
			}
		},
	};
	const drop = (file: string, checkout: string) => {
		rmSync(file, { force: true });
		refs.dropped.push(checkout);
	};
	for (const { file, checkout, listed: named } of noted(dir)) {
		if (!isOwnFolder(checkout)) {
			// Its repository went, and every ref in it with it, where the
			// folder it lay in stands without it. Where that is gone too
			// the whole disk may be away, and the note waits for it.
			if (isOwnFolder(dirname(checkout))) drop(file, checkout);
			continue;
		}
		const listed = await exec("git", [
			"-C",
			checkout,
			"for-each-ref",
			"--format=%(refname)%1f%(objectname)%1f%(contents)%1e",
			ASIDE,
		]);
		if (listed.code !== 0) {
			refs.unread.push({ checkout, why: said(listed) });
			continue;
		}
		const each = parted(listed.stdout);
		if (each === undefined) {
			refs.unread.push({
				checkout,
				why: "git's list of them can't be parted whole into refs",
			});
			continue;
		}
		if (each.length === 0) {
			drop(file, checkout);
			continue;
		}
		if (named !== true) firstRead.push({ checkout });
		for (const { ref, commit, record } of each) {
			refs.things.push({
				kind: "ref",
				name: `${ref} in ${checkout}`,
				madeAt: madeAt(ref),
				commit,
				...claimedBy(record),
				...(named === true ? {} : { listsFirst: true as const }),
				take: async () => {
					// Only while it names what was read: one moved since is
					// another's work by now. Never through a symbolic ref,
					// which would take the branch it names in its place.
					const gone = await exec("git", [
						"-C",
						checkout,
						"update-ref",
						"--no-deref",
						"-d",
						ref,
						commit,
					]);
					if (gone.code !== 0) throw new Error(said(gone));
				},
			});
		}
	}
	return refs;
}
