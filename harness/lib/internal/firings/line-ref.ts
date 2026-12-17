/**
 * The name a line the person typed goes by where no word of it lies
 * beside: in the machine's count and in a session's log.
 *
 * The plain sha256 of a short line is the line itself to whoever tries
 * a few likely ones against it, so a copy of a count's row or of one
 * entry of a log would say what was typed. The name kept there is the
 * line's sum keyed under a secret this machine keeps: on the machine
 * it joins a line's rows to each other and to the record of what was
 * typed, and a copy of it elsewhere, without the key, joins to
 * nothing. The plain sum stays where the words are whole beside it,
 * and in what a session says to its own machine's node.
 *
 * The key is made once, in a file only its account reads, and is
 * never said, sent or logged; it lies in another folder than the
 * count, so a copy of the count's folder holds no key. Where the file
 * can't be read or made, or holds no key, a session names its lines
 * under a spare of its own: a copy still learns nothing, and what is
 * lost is the join to other sessions' rows and to the day's count.
 */

import { createHmac, randomBytes } from "node:crypto";
import { link, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

/** How long a key is, in bytes. */
const KEY_BYTES = 32;

/** A key as its file holds it: its bytes in hex, and the line's end. */
const KEY_LINE = /^([0-9a-f]{64})\n?$/;

/** The name of `words` under `key`: an HMAC-SHA-256, in hex. */
export function lineRef(key: Buffer, words: string): string {
	return createHmac("sha256", key).update(words, "utf8").digest("hex");
}

/** The file in `folder` the machine's key is kept in. */
export function lineRefKeyFile(folder: string): string {
	return join(folder, "line-ref.key");
}

/** A key for one session's life, where the machine's can't be had. */
export function spareLineRefKey(): Buffer {
	return randomBytes(KEY_BYTES);
}

/** The key `file` holds: none where there is no file, `"other"` for anything else. */
async function keyIn(file: string): Promise<Buffer | "other" | undefined> {
	let text: string;
	try {
		text = await readFile(file, "utf8");
	} catch (error) {
		const gone = error instanceof Error && "code" in error;
		return gone && error.code === "ENOENT" ? undefined : "other";
	}
	const hex = KEY_LINE.exec(text)?.[1];
	return hex === undefined ? "other" : Buffer.from(hex, "hex");
}

/**
 * Make `file` with a new key, unless another session has by then. The
 * key is written whole to a file beside it and linked into place, so
 * no reader finds the file half written and no second key replaces a
 * first.
 */
async function makeKey(file: string): Promise<void> {
	await mkdir(dirname(file), { recursive: true, mode: 0o700 });
	const beside = `${file}.${randomBytes(8).toString("hex")}`;
	try {
		await writeFile(beside, `${randomBytes(KEY_BYTES).toString("hex")}\n`, {
			mode: 0o600,
			flag: "wx",
		});
		await link(beside, file);
	} finally {
		await rm(beside, { force: true });
	}
}

/**
 * The machine's key, kept in `folder` and made there by the first
 * session to ask; `spare` where it can't be read or made, or where the
 * file holds something else, which is left as it is.
 */
export async function lineRefKey(
	folder: string,
	spare: Buffer,
): Promise<Buffer> {
	const file = lineRefKeyFile(folder);
	const kept = await keyIn(file);
	if (kept === "other") return spare;
	if (kept !== undefined) return kept;
	try {
		await makeKey(file);
	} catch {
		// Another session made it first, or the folder can't be written:
		// the read below tells which.
	}
	const made = await keyIn(file);
	return made === undefined || made === "other" ? spare : made;
}
