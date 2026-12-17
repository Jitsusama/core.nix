/**
 * The files never added that go with the checkout a session was
 * started in: each as it lay when its checkout was read, what a
 * patch leaves out of those that lie there when it is made, and
 * what a done file says of them.
 *
 * A carry reads a checkout, and then makes its patch. A read for a
 * credential (credential-files.ts) is made in the first, of the
 * files that lay there then. The patch is made by an add of every
 * file never added that lies there when it runs, so a file made
 * between the two, or written again, would go read by nothing. So
 * each file that goes is kept with what the disk said of it before
 * it was read: which file it is, its size, and when it was last
 * written and last changed. Before the patch is made the checkout's
 * files never added are listed again, and one that isn't among
 * those, or lies otherwise than it did, is left out by name and
 * stays in the checkout. That is done only where a read was made:
 * on a room, which reads none, a file left out would be lost with
 * the machine.
 *
 * The done file names what went, counts what stayed and says why,
 * under `neverAdded`, for whoever reads what a carry took and left.
 *
 * Not held: a file written again, to the size it had, inside the
 * one tick of the disk's clock in which it was looked at.
 */

import { lstatSync } from "node:fs";
import { join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { count } from "../../ui/count.ts";
import type { Kept } from "./credential-files.ts";
import { OLDER_MOST } from "./older-files.ts";

/** How many of the files that went a done file names; every one is counted. */
const NAMED_MOST = 500;

/** What a name git gives holds where it is no text. */
const NO_TEXT = "\uFFFD";

/** A file never added that goes with a carry. */
export interface Went {
	/** Its name as git gives it from the checkout's top. */
	readonly name: string;
	/** Its size as it lay when the checkout was read. */
	readonly bytes: number;
	/** What the disk said of it then, which a patch holds it to; absent where nothing does. */
	readonly lay?: string;
}

/** What a done file says of the files never added in the checkout its session was started in. */
export interface NeverAdded {
	/** How many went. */
	readonly count: number;
	/** Their bytes in all, and each of the first `NAMED_MOST` by its name with its bytes; absent where they were read inside a fence, which names none. */
	readonly bytes?: number;
	readonly files?: readonly Pick<Went, "name" | "bytes">[];
	/** Those that would have gone and stayed as read for a credential, or unread, and why; absent where none did. */
	readonly kept?: Pick<Kept, "matched" | "unread" | "why">;
	/** How many were made or written again after the checkout was read, and stayed; absent where none was. */
	readonly since?: number;
}

/** What the disk says of the file at `path`, or nothing where none stands there. */
function layOf(path: string): Pick<Went, "bytes" | "lay"> | undefined {
	try {
		const held = lstatSync(path, { bigint: true });
		return {
			bytes: Number(held.size),
			lay: `${held.ino}:${held.size}:${held.mtimeNs}:${held.ctimeNs}`,
		};
	} catch {
		// Gone since it was listed: nothing of it goes.
		return undefined;
	}
}

/** Each of `names`, files never added in the checkout at `top`, as it lies there now; one that is gone is left out. */
export function lying(top: string, names: readonly string[]): Went[] {
	return names.flatMap((name) => {
		const lay = layOf(join(top, name));
		return lay === undefined ? [] : [{ name, ...lay }];
	});
}

/**
 * The files never added that lie in the checkout at `top` now and
 * that a patch of it leaves out as the note above tells: each not
 * among `went` as it lay, but those `left` names already. Why,
 * where git can't list them, one is named by no text, or they and
 * `left` are more than a patch leaves out by name.
 */
export async function madeSince(
	exec: Exec,
	top: string,
	went: readonly Went[],
	left: readonly string[],
): Promise<readonly string[] | { readonly why: string }> {
	const listed = await exec("git", [
		"-C",
		top,
		"ls-files",
		"--others",
		"--exclude-standard",
		"-z",
	]);
	if (listed.code !== 0) {
		return {
			why: `git couldn't list its files never added before its patch was made: ${listed.stderr.trim()}`,
		};
	}
	const lay = new Map(went.map((one) => [one.name, one.lay]));
	const known = new Set(left);
	const since = listed.stdout.split("\0").filter((name) => {
		if (name === "" || known.has(name)) return false;
		const as = lay.get(name);
		return as === undefined || as !== layOf(join(top, name))?.lay;
	});
	if (since.some((name) => name.includes(NO_TEXT))) {
		return {
			why: "A file never added whose name is no text was made in it after it was read, which a patch can't leave out by name: name it anew, or move it out, first.",
		};
	}
	if (since.length + left.length > OLDER_MOST) {
		return {
			why: `${count(since.length, "file")} never added ${since.length === 1 ? "was" : "were"} made or written again in it after it was read, which with those that stay is more than the ${OLDER_MOST} a patch leaves out by name: have git ignore them, or move them out, first.`,
		};
	}
	return since;
}

/**
 * What a done file holds under `neverAdded`: what the tree among
 * `trees` that is the checkout its session was started in says; of
 * such a checkout that stayed, or went as no tree, what its read
 * `kept`; nothing where there is neither.
 */
export function neverAddedIn(
	trees: readonly { readonly kind: string; readonly never?: NeverAdded }[],
	kept?: Kept,
): { readonly neverAdded?: NeverAdded } {
	const never =
		trees.find((one) => one.never !== undefined)?.never ??
		neverAddedSaid(undefined, kept);
	return never === undefined ? {} : { neverAdded: never };
}

/**
 * What a done file says of the files never added in the checkout
 * its session was started in: those of `went` that aren't among
 * `since`, made or written again after its read, those `kept` back
 * by that read, and how many `since` names. Nothing where there is
 * none of any.
 */
export function neverAddedSaid(
	went: readonly Went[] | undefined,
	kept?: Kept,
	since: readonly string[] = [],
): NeverAdded | undefined {
	const after = new Set(since);
	const files = (went ?? []).filter((one) => !after.has(one.name));
	if (files.length === 0 && kept === undefined && since.length === 0) {
		return undefined;
	}
	return {
		count: files.length,
		bytes: files.reduce((sum, one) => sum + one.bytes, 0),
		files: files
			.slice(0, NAMED_MOST)
			.map(({ name, bytes }) => ({ name, bytes })),
		...(kept === undefined
			? {}
			: {
					kept: {
						matched: kept.matched,
						unread: kept.unread,
						...(kept.why === undefined ? {} : { why: kept.why }),
					},
				}),
		...(since.length === 0 ? {} : { since: since.length }),
	};
}
