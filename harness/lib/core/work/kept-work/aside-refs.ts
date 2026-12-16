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
 * A note goes when its checkout does, or once its repository holds no
 * such ref.
 *
 * Each ref is listed for the rule in `goes.ts`: made at the moment
 * its own name carries, since a ref keeps no date of its own; kept
 * for the hyphae its commit's record says claimed its tree, where it
 * names any; and taken by deleting the ref only while it still names
 * the commit that was read. The commit then stands in the repository
 * until git's own collection prunes it, two weeks on by git's default,
 * and can be named again by hand until then; after that it can't.
 *
 * A git that failed is never read as a repository with no ref: its
 * note stays and the failure is said.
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
import { join } from "node:path";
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

/** The line of a put-aside commit's record that names the hyphae. */
const CLAIMED =
	/^A quest claimed it(?: \(([^)\n]*)\))?, and its work went aside because /m;

/** The moment a ref's name opens with, as putting aside writes it. */
const STAMP = /^(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})Z-/;

/** The refs read, and the checkouts whose repository git couldn't list. */
export interface AsideRefs {
	readonly things: KeptWork[];
	readonly unread: { checkout: string; why: string }[];
}

/** The note file of `checkout`, under `dir`. */
function noteFile(dir: string, checkout: string): string {
	const name = createHash("sha256").update(checkout).digest("hex");
	return join(dir, `${name.slice(0, 32)}.json`);
}

/**
 * Note, under `dir`, that the repository of `checkout` holds a ref
 * under `refs/pi-aside/`, so a later sweep reads it there. Written
 * whole; a note already there is left as it is.
 */
export function noteAsideCheckout(dir: string, checkout: string): void {
	mkdirSync(dir, { recursive: true });
	const file = noteFile(dir, checkout);
	if (lstatSync(file, { throwIfNoEntry: false }) !== undefined) return;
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
		const lines = createInterface({
			input: createReadStream(log, "utf8"),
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
	}
	for (const checkout of found) noteAsideCheckout(dir, checkout);
	mkdirSync(dir, { recursive: true });
	writeFileSync(read, "");
	return found.size;
}

/** The checkouts noted under `dir`, each with its note's file. */
function noted(dir: string): { file: string; checkout: string }[] {
	let names: string[];
	try {
		names = readdirSync(dir).filter((name) => name.endsWith(".json"));
	} catch {
		// No folder yet: no work was ever put aside.
		return [];
	}
	const notes: { file: string; checkout: string }[] = [];
	for (const name of names.sort()) {
		const file = join(dir, name);
		try {
			const said: unknown = JSON.parse(readFileSync(file, "utf8"));
			const checkout =
				typeof said === "object" && said !== null
					? Reflect.get(said, "checkout")
					: undefined;
			if (typeof checkout === "string") notes.push({ file, checkout });
		} catch {
			// Half written, or a hand's: it names no checkout to read.
		}
	}
	return notes;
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

/**
 * Every ref under `refs/pi-aside/` in the repositories noted under
 * `dir`, as kept work, read by `exec`'s git, one call a repository.
 * A note whose checkout is gone, or whose repository holds no such
 * ref, is removed; one git couldn't list is said in `unread` and
 * stays.
 */
export async function asideRefsKept(
	dir: string,
	exec: Exec,
): Promise<AsideRefs> {
	const refs: AsideRefs = { things: [], unread: [] };
	for (const { file, checkout } of noted(dir)) {
		if (!lstatSync(checkout, { throwIfNoEntry: false })?.isDirectory()) {
			// Its repository went, and every ref in it with it.
			rmSync(file, { force: true });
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
		const each = listed.stdout
			.split(END)
			.map((one) => one.replace(/^\n/, "").split(FIELD))
			.filter((fields) => fields[0]?.startsWith(ASIDE));
		if (each.length === 0) {
			rmSync(file, { force: true });
			continue;
		}
		for (const [ref = "", commit = "", record = ""] of each) {
			refs.things.push({
				kind: "ref",
				name: `${ref} in ${checkout}`,
				madeAt: madeAt(ref),
				commit,
				...claimedBy(record),
				take: async () => {
					// Only while it names what was read: one moved since is
					// another's work by now.
					const gone = await exec("git", [
						"-C",
						checkout,
						"update-ref",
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
