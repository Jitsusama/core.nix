/**
 * A socket's name, short enough for a Unix address.
 *
 * bind(2) and connect(2) take a socket's path whole only up to the size
 * of an address's `sun_path`: 104 bytes on a Mac and 108 on Linux, the
 * NUL that ends it among them, and node refuses a longer one with
 * EINVAL rather than cut it. The folders the harness keeps its sockets
 * in are as long as the machine makes them: a Mac's cache folder is 48
 * bytes before anything is put in it, and a quest session's temp folder
 * is longer.
 *
 * So a socket is bound and reached by `socketName(path)`: the path
 * itself where it fits, and otherwise the same file through a link to
 * its folder, kept in a short folder of the harness's own. The link is
 * named by a hash of the folder it leads to, so every process makes the
 * same one, and the socket lies where its path says, where everything
 * but bind and connect finds it. No length is trusted: each short
 * folder is tried in turn, and one whose name for this socket wouldn't
 * fit, or that isn't this account's alone, is passed over.
 *
 * The name is worked out at each bind and each connect and never kept:
 * whatever clears a temp folder may take a link, and the next call
 * makes it again. Nothing here removes a link whose folder has gone,
 * since a process that can't see a folder would take a live one: its
 * name is taken over when another folder's hash asks for it, and the
 * machine clears the rest with its temp and runtime folders.
 */

import { createHash, randomBytes } from "node:crypto";
import {
	existsSync,
	lstatSync,
	mkdirSync,
	readlinkSync,
	renameSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { runtimeDir } from "./paths.ts";

/** The longest socket path every Unix this runs on binds whole. */
export const MAX_SOCKET_PATH_BYTES = 103;

/** What a short folder of links is called, wherever it is kept. */
const LINKS = "pi-sock";

/** The temp folder every account shares, where a folder is named for its account. */
const SHARED_TEMP = "/tmp";

/** How many hex digits of a folder's hash name its link, and how many more a clash adds. */
const LINK_DIGITS = 10;
const CLASH_DIGITS = 2;

/** How many random bytes name a link made aside before it takes another's place. */
const ASIDE_BYTES = 4;

/** The bits of a folder's mode that let its group or anyone else write it. */
const OTHERS_WRITE = 0o022;

/** Whether `path` fits a Unix address whole. */
export function socketFits(path: string): boolean {
	return Buffer.byteLength(path) <= MAX_SOCKET_PATH_BYTES;
}

/**
 * The short folders links are kept in, in the order they are tried: the
 * runtime folder's, where a login's sockets belong; the account's own
 * in the temp folder every account shares; and the run's own temp
 * folder's, the one place a sandboxed run may write.
 */
export function shortFolders(env: NodeJS.ProcessEnv = process.env): string[] {
	const runtime = runtimeDir(env);
	// The effective account: a folder made here is that one's.
	const uid = process.geteuid?.();
	return [
		...(runtime ? [join(runtime, LINKS)] : []),
		...(uid === undefined ? [] : [join(SHARED_TEMP, `${LINKS}-${uid}`)]),
		join(tmpdir(), LINKS),
	];
}

/**
 * The name the socket at `path` is bound and reached by: `path` where
 * it fits a Unix address, else the same file through a link to its
 * folder in the first of `folders` that takes one. Throws only where no
 * shorter name can be made, saying what was tried.
 */
export function socketName(
	path: string,
	folders: readonly string[] = shortFolders(),
): string {
	if (socketFits(path)) return path;
	const whole = resolve(path);
	const folder = dirname(whole);
	const tried: string[] = [];
	for (const short of folders) {
		const named = linkedName(short, folder, basename(whole));
		if ("name" in named) return named.name;
		tried.push(`${short} ${named.why}`);
	}
	throw new Error(
		`No name of ${MAX_SOCKET_PATH_BYTES} bytes or fewer could be made for the socket ${path}: ${tried.join("; ") || "there is no short folder to link it from"}`,
	);
}

/**
 * The name of `socket` in `folder` through a link kept in `short`, or
 * why `short` gives none.
 */
function linkedName(
	short: string,
	folder: string,
	socket: string,
): { name: string } | { why: string } {
	const hash = createHash("sha256").update(folder).digest("hex");
	let checked = false;
	for (
		let digits = LINK_DIGITS;
		digits <= hash.length;
		digits += CLASH_DIGITS
	) {
		const link = join(short, hash.slice(0, digits));
		const name = join(link, socket);
		if (!socketFits(name))
			return { why: `would name it in ${Buffer.byteLength(name)} bytes` };
		if (!checked) {
			const unusable = whyUnusable(short);
			if (unusable !== undefined) return { why: unusable };
			checked = true;
		}
		try {
			if (leadsTo(link, folder)) return { name };
		} catch (error) {
			return { why: `takes no link: ${said(error)}` };
		}
		// Another folder's link holds this name: a longer one tells them apart.
	}
	return { why: "holds another folder's link under every name" };
}

/** Why `short` can't keep links, or nothing when it can: made here when missing. */
function whyUnusable(short: string): string | undefined {
	try {
		mkdirSync(short, { recursive: true, mode: 0o700 });
		const info = lstatSync(short);
		if (!info.isDirectory()) return "isn't a folder";
		const uid = process.geteuid?.();
		if (uid !== undefined && info.uid !== uid) return "is another account's";
		// A link another account could swap would lead a bind or a connect astray.
		if (info.mode & OTHERS_WRITE) return "may be written by other accounts";
		return undefined;
	} catch (error) {
		return `can't be made: ${said(error)}`;
	}
}

/**
 * Whether `link` leads to `folder`, making it when nothing is there and
 * taking the place of one whose folder has gone. False when it leads to
 * another folder that is still there.
 */
function leadsTo(link: string, folder: string): boolean {
	for (;;) {
		const held = target(link);
		if (held === folder) return true;
		if (held !== undefined) {
			if (existsSync(held)) return false;
			replace(link, folder);
			continue;
		}
		try {
			symlinkSync(folder, link);
			return true;
		} catch (error) {
			// Another process made one first: read whose it is.
			if (code(error) !== "EEXIST") throw error;
		}
	}
}

/** What `link` leads to, or nothing when no link is there. */
function target(link: string): string | undefined {
	try {
		return readlinkSync(link);
	} catch (error) {
		if (code(error) === "ENOENT") return undefined;
		throw error;
	}
}

/** Point `link` at `folder` in one step, so no reader finds it missing. */
function replace(link: string, folder: string): void {
	const aside = `${link}.${randomBytes(ASIDE_BYTES).toString("hex")}`;
	symlinkSync(folder, aside);
	renameSync(aside, link);
}

function code(error: unknown): unknown {
	return error instanceof Error && "code" in error ? error.code : undefined;
}

function said(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}
