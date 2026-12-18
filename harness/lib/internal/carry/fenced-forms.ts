/**
 * `pi-carry reads FOLDER` and `pi-carry packs FOLDER`: a checkout
 * read, and its bundle and patch made, by the pi-carry a session's
 * own carry runs inside that session's fence (fenced-run.ts).
 *
 * A carry starts no git of its own in a checkout whose settings a
 * fenced command can write (start-folder.ts). It runs these two
 * there instead, as that session's commands run, and takes what
 * they say as a stranger's (start-fenced.ts). Neither is for a
 * person or a unit to ask, and neither judges where a folder lies:
 * the carry has, before it asks, and each is asked of the top of a
 * checkout of its own.
 *
 * Each may be told, after the folder, when the session began, in
 * milliseconds or as `unknown`: a file never added is then weighed
 * against it and an older one stays (older-files.ts). After that it
 * may be told `credentials`: each file that would go is then read
 * for one, and stays where it reads as one or can't be read
 * (credential-files.ts). `reads` says how many of each stay, with a
 * word for each why one went unread, and names none, so its line
 * stays short.
 *
 * `reads` prints one JSON line, what {@link checkoutRead} says the
 * carry would do with the checkout. `packs` prints one JSON line and
 * then bytes. Where the checkout can't go, the line is its read's,
 * saying why. Where it can, the line is `{"kind": "packed"}` with its
 * origin, branch, head, what its bundle needs and its sparse
 * checkout, as a done file's tree names them, and `bundle` and
 * `patch`, the size in bytes of each, 0 for one it has none of, and
 * `never`, what its done file says of its files never added, each
 * a count (never-added.ts): this run reads the checkout again, and
 * what its patch holds is by this read and no earlier one. The
 * bundle's bytes follow, then the patch's, and nothing after. Both
 * are made as any tree's are (carry-away.ts), in a folder of this
 * run's own under the temporary folder a fence gives its commands,
 * which is taken away as the run ends. A run its carry stopped at
 * its clock is killed and takes nothing away, so each `packs` first
 * takes away such folders older than any run may be.
 *
 * Each exits 0 once it has said its line, whatever the line says,
 * and with what an asking that is wrong gets otherwise: whoever
 * reads it takes a line only from a run that ended 0.
 */

import { createReadStream, mkdtempSync, statSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { isAbsolute, join } from "node:path";
import { spawnExec } from "../../core/exec/index.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { carryTreeAway } from "./carry-away.ts";
import { credentialsRead, type ReadsCredentials } from "./credential-files.ts";
import { ASKED_WRONGLY } from "./help.ts";
import type { Went } from "./never-added.ts";
import type { Began } from "./older-files.ts";
import { staleFoldersGone } from "./stale-folders.ts";
import { FENCED_PACK_MS } from "./start-fenced.ts";
import { checkoutRead, startReads } from "./start-folder.ts";

/** The session a pack made here is named for: it names files only this run reads. */
const PACKED_FOR = "packed";

/** What the folder a `packs` makes its files in is named by, under the temporary folder. */
const PACKS = "pi-carry-packs-";

/** Writes `said` to standard output, answering once its reader took it. */
function written(said: string | Buffer): Promise<void> {
	return new Promise((resolve, reject) => {
		process.stdout.write(said, (error) => (error ? reject(error) : resolve()));
	});
}

/** Writes `said` as one JSON line. */
function line(said: Record<string, unknown>): Promise<void> {
	return written(`${JSON.stringify(said)}\n`);
}

/** The start `word` says: a moment in milliseconds, or `unknown`; nothing where it says neither. */
function beganIn(word: string): Began | undefined {
	if (word === "unknown") return word;
	return /^\d{1,15}$/.test(word) ? Number(word) : undefined;
}

/** The top asked of by `positionals` and `values`, with the start where one is said and the read for a credential where that is asked after it; nothing where it was asked wrongly, which is said. */
async function topAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<
	| {
			readonly top: string;
			readonly began?: Began;
			readonly reads?: ReadsCredentials;
	  }
	| undefined
> {
	const [, top, since, reading] = positionals;
	const more = Object.values(values).some((word) => word !== undefined);
	const began = since === undefined ? undefined : beganIn(since);
	if (
		positionals.length <= 4 &&
		!more &&
		top !== undefined &&
		isAbsolute(top) &&
		(since === undefined) === (began === undefined) &&
		(reading === undefined || reading === "credentials")
	) {
		return {
			top,
			...(began === undefined ? {} : { began }),
			...(reading === undefined ? {} : { reads: credentialsRead() }),
		};
	}
	await line({
		kind: "failed",
		why: `Say one folder, named whole, and after it at most when its session began and then that its carry reads for a credential: pi-carry ${positionals[0]} <folder> [<milliseconds>|unknown [credentials]].`,
	});
	return undefined;
}

/** What `pi-carry reads` exits with, having printed its line. */
export async function readsAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<number> {
	const asked = await topAsked(positionals, values);
	if (asked === undefined) return ASKED_WRONGLY;
	const read = await checkoutRead(startReads(), asked.top, undefined, asked);
	// How many stay for their age, and how many as read for a
	// credential or unread, and no name: thousands of names would pass
	// what its reader takes of a line.
	const stays =
		"left" in read ? read.left : "older" in read ? read.older : undefined;
	const kept =
		"left" in read ? read.left?.kept : "kept" in read ? read.kept : undefined;
	const { matched, unread, codes } = kept ?? {};
	await line({
		...read,
		...(stays === undefined ? {} : { left: undefined, older: stays.count }),
		...(kept === undefined ? {} : { kept: { matched, unread, codes } }),
	});
	return 0;
}

/** What `pi-carry packs` exits with, having printed its line and the bytes it names. */
export async function packsAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<number> {
	const asked = await topAsked(positionals, values);
	if (asked === undefined) return ASKED_WRONGLY;
	const { top } = asked;
	let went: readonly Went[] = [];
	const read = await checkoutRead(startReads(), top, undefined, {
		...asked,
		went: (files) => {
			went = files;
		},
	});
	if (read.kind !== "brought") {
		await line({ ...read, left: undefined });
		return 0;
	}
	// A carry stops a pack at its clock by killing it, which takes
	// nothing away, and every try of that carry would leave another
	// bundle. A folder twice as old as that clock is no run's still
	// going; a younger one may be a pack of another session of the
	// same hypha, and stays.
	staleFoldersGone(tmpdir(), PACKS, 2 * FENCED_PACK_MS);
	const scratch = mkdtempSync(join(tmpdir(), PACKS));
	// What git and the carry's own reads make as they go lies in it
	// too, so one folder holds all a killed run leaves.
	process.env.TMPDIR = scratch;
	try {
		const carried = await carryTreeAway(
			spawnExec(),
			top,
			scratch,
			homedir(),
			PACKED_FOR,
			undefined,
			undefined,
			{
				folder: top,
				place: top,
				inside: [
					...read.inside,
					...(read.older?.names ?? []),
					...(read.kept?.names ?? []),
				],
				went,
				...(asked.reads === undefined ? {} : { read: true as const }),
			},
		);
		if (carried.kind !== "carried") {
			await line({ kind: "refused", why: carried.why });
			return 0;
		}
		const { origin, branch, head, needs, sparse, bundle, patch } = carried.tree;
		const files = [bundle, patch].map((name) =>
			name === undefined ? undefined : join(scratch, name),
		);
		const [bundled = 0, patched = 0] = files.map((file) =>
			file === undefined ? 0 : statSync(file).size,
		);
		await line({
			kind: "packed",
			origin,
			branch,
			head,
			needs,
			...(sparse === undefined ? {} : { sparse }),
			bundle: bundled,
			patch: patched,
			// What its done file says of its files never added, each a
			// count: this run's own read decided what its patch holds.
			never: {
				count: carried.never?.count ?? 0,
				since: carried.never?.since ?? 0,
				...(read.kept === undefined
					? {}
					: {
							kept: {
								matched: read.kept.matched,
								unread: read.kept.unread,
								codes: read.kept.codes,
							},
						}),
			},
		});
		// Each piece waited for, as the line is: the exit that follows
		// drops what the reader hasn't taken, and the sizes then don't
		// add up to what it read.
		for (const file of files) {
			if (file === undefined) continue;
			for await (const piece of createReadStream(file)) {
				await written(piece as Buffer);
			}
		}
		return 0;
	} finally {
		tidyTree(scratch);
	}
}

/** Answers `reads` or `packs` and exits, where `positionals` ask one; else nothing. */
export async function fencedFormAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<void> {
	const form = positionals[0];
	if (form !== "reads" && form !== "packs") return;
	let code = 1;
	try {
		code = await (form === "reads" ? readsAnswered : packsAnswered)(
			positionals,
			values,
		);
	} catch (error) {
		// Its reader takes nothing from a run that didn't end 0.
		process.stderr.write(`pi-carry: ${String(error)}\n`);
	}
	process.exit(code);
}
