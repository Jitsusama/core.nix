/**
 * The archive a quest's scratch is carried in: a tar that holds plain
 * files and folders and nothing else, written and read here.
 *
 * No `tar` is run for it. The archive is written by the session that
 * leaves, and where it lands it is another machine's word, trusted for
 * nothing: a program handed it whole would follow a link it names,
 * climb out by `..` or keep a mode it says. So every block is read
 * here, and an entry of any other kind is refused by its type before
 * a byte of it is laid (scratch-laid.ts).
 *
 * The form is tar's plain one, `ustar`, so a person can still list an
 * archive by hand. A path goes in its name field, or split at a slash
 * between that and its prefix field; one that fits neither way isn't
 * written, and its file stays (scratch-packed.ts).
 *
 * A header may carry a stamp of the packing that wrote it, in the
 * field tar keeps for the name of a file's owner. No laying reads
 * that field ({@link readHeader} passes it over), so an archive
 * with a stamp is laid, and held against
 * its scratch, as one without: the files of a scratch that didn't
 * change pack to the same blocks, and the stamp is all that makes
 * one carry's archive other bytes than the last one's. A person who
 * lists the archive reads it as the owner of its first entry. What
 * asks whether a file is the archive its done file names reads it
 * back ({@link stampIn}, archive-stands.ts).
 */

/** The bytes of one block: a header is one, and a file is padded to them. */
export const BLOCK = 512;

/** One entry of the archive: a plain file, or a folder. */
export interface TarEntry {
	/** Where it lies in the scratch, by slashes, with none first or last. */
	readonly path: string;
	readonly folder: boolean;
	/** A file's bytes; none for a folder. */
	readonly size: number;
	/** When it was last written, in whole seconds. */
	readonly modified: number;
}

/** What a header block reads as. */
export type HeaderRead =
	| { readonly kind: "end" }
	| { readonly kind: "entry"; readonly entry: TarEntry }
	| { readonly kind: "refused"; readonly why: string };

const NAME = { at: 0, bytes: 100 } as const;
const MODE = { at: 100, bytes: 8 } as const;
const OWNER = { at: 108, bytes: 8 } as const;
const GROUP = { at: 116, bytes: 8 } as const;
const SIZE = { at: 124, bytes: 12 } as const;
const MODIFIED = { at: 136, bytes: 12 } as const;
const SUM = { at: 148, bytes: 8 } as const;
const TYPE = 156;
const MAGIC = { at: 257, text: "ustar\u000000" } as const;
const OWNER_NAME = { at: 265, bytes: 32 } as const;
const PREFIX = { at: 345, bytes: 155 } as const;

const FILE = "0";
const FOLDER = "5";

/** The mode each kind is written with; where it lands chooses its own. */
const WRITTEN_MODE = { file: 0o644, folder: 0o755 } as const;

/** The bytes after a file of `size` bytes that fill its last block. */
export function paddingAfter(size: number): number {
	return (BLOCK - (size % BLOCK)) % BLOCK;
}

/** The two blocks of nothing an archive ends with. */
export function endOfArchive(): Buffer {
	return Buffer.alloc(2 * BLOCK);
}

/**
 * The header block of `entry`, or nothing where its path fits neither
 * the name field nor a split at a slash between it and the prefix.
 * A `stamp` is written as its owner's name, cut to what that field
 * holds before the byte of nothing that closes it.
 */
export function headerOf(entry: TarEntry, stamp = ""): Buffer | undefined {
	const fields = fieldsOf(entry.folder ? `${entry.path}/` : entry.path);
	if (fields === undefined) return undefined;
	const block = Buffer.alloc(BLOCK);
	block.write(fields.name, NAME.at, "utf8");
	block.write(fields.prefix, PREFIX.at, "utf8");
	const mode = entry.folder ? WRITTEN_MODE.folder : WRITTEN_MODE.file;
	writeOctal(block, MODE, mode);
	writeOctal(block, OWNER, 0);
	writeOctal(block, GROUP, 0);
	writeOctal(block, SIZE, entry.folder ? 0 : entry.size);
	writeOctal(block, MODIFIED, Math.max(0, Math.floor(entry.modified)));
	block.write(entry.folder ? FOLDER : FILE, TYPE, "latin1");
	block.write(MAGIC.text, MAGIC.at, "latin1");
	block.write(stamp, OWNER_NAME.at, OWNER_NAME.bytes - 1, "latin1");
	block.write(sumText(sumOf(block)), SUM.at, "latin1");
	return block;
}

/**
 * The stamp the header `block` carries, as {@link headerOf} wrote
 * one: none where it carries none, as every header but an archive's
 * first does and each an older harness wrote. Nothing where `block`
 * is no header in this form or doesn't sum to what it says, as one
 * damaged anywhere does, so nothing is known of a stamp: what lays
 * the archive says why it reads no header there.
 */
export function stampIn(block: Buffer): string | undefined {
	if (block.length < BLOCK) return undefined;
	const magic = block.toString("latin1", MAGIC.at, MAGIC.at + 5);
	if (magic !== MAGIC.text.slice(0, 5)) return undefined;
	if (readOctal(block, SUM) !== sumOf(block.subarray(0, BLOCK))) {
		return undefined;
	}
	const field = block.subarray(OWNER_NAME.at, OWNER_NAME.at + OWNER_NAME.bytes);
	const end = field.indexOf(0);
	return field.toString("latin1", 0, end === -1 ? field.length : end);
}

/** Whether `path` fits a header, as {@link headerOf} would write it. */
export function fitsHeader(path: string, folder: boolean): boolean {
	return fieldsOf(folder ? `${path}/` : path) !== undefined;
}

/**
 * The header `block` as an entry, the end of the archive where it is
 * a block of nothing, or why it is refused: a block that doesn't sum
 * to what it says, isn't in this form, or names anything but a plain
 * file or a folder. Its path is given as written, judged by no rule
 * of a scratch here.
 */
export function readHeader(block: Buffer): HeaderRead {
	if (block.length !== BLOCK) return refused("it ends inside a header");
	if (block.every((byte) => byte === 0)) return { kind: "end" };
	const said = readOctal(block, SUM);
	if (said === undefined || said !== sumOf(block)) {
		return refused("a header doesn't sum to what it says");
	}
	if (block.toString("latin1", MAGIC.at, MAGIC.at + 8) !== MAGIC.text) {
		return refused("a header isn't in the form this harness writes");
	}
	const type = block.toString("latin1", TYPE, TYPE + 1);
	if (type !== FILE && type !== FOLDER) {
		return refused(
			`an entry is neither a plain file nor a folder (type ${JSON.stringify(type)})`,
		);
	}
	const size = readOctal(block, SIZE);
	const modified = readOctal(block, MODIFIED);
	if (size === undefined || modified === undefined) {
		return refused("a header's size or time is no number");
	}
	const folder = type === FOLDER;
	if (folder && size !== 0) return refused("a folder says it holds bytes");
	const prefix = textOf(block, PREFIX);
	const name = textOf(block, NAME);
	const whole = prefix === "" ? name : `${prefix}/${name}`;
	const path = folder && whole.endsWith("/") ? whole.slice(0, -1) : whole;
	return { kind: "entry", entry: { path, folder, size, modified } };
}

function refused(why: string): HeaderRead {
	return { kind: "refused", why };
}

/** `path` as a header's name and prefix, or nothing where it fits neither. */
function fieldsOf(
	path: string,
): { readonly name: string; readonly prefix: string } | undefined {
	if (Buffer.byteLength(path, "utf8") <= NAME.bytes) {
		return { name: path, prefix: "" };
	}
	for (let at = path.indexOf("/"); at !== -1; at = path.indexOf("/", at + 1)) {
		const prefix = path.slice(0, at);
		const name = path.slice(at + 1);
		if (
			name !== "" &&
			Buffer.byteLength(prefix, "utf8") <= PREFIX.bytes &&
			Buffer.byteLength(name, "utf8") <= NAME.bytes
		) {
			return { name, prefix };
		}
	}
	return undefined;
}

/** The text of a field of `block`, up to its first byte of nothing. */
function textOf(
	block: Buffer,
	field: { readonly at: number; readonly bytes: number },
): string {
	const end = block.indexOf(0, field.at);
	const stop = end === -1 ? field.at + field.bytes : end;
	return block.toString(
		"utf8",
		field.at,
		Math.min(stop, field.at + field.bytes),
	);
}

/** Writes `value` in octal into a field of `block`, a zero byte after it. */
function writeOctal(
	block: Buffer,
	field: { readonly at: number; readonly bytes: number },
	value: number,
): void {
	const digits = value.toString(8).padStart(field.bytes - 1, "0");
	block.write(digits, field.at, "latin1");
}

/**
 * The number a field of `block` says in octal, or nothing where it
 * holds anything but octal digits closed by spaces or bytes of nothing.
 */
function readOctal(
	block: Buffer,
	field: { readonly at: number; readonly bytes: number },
): number | undefined {
	const held = block.subarray(field.at, field.at + field.bytes);
	const closed = held.findIndex((byte) => byte === 0 || byte === 0x20);
	const digits = closed === -1 ? held : held.subarray(0, closed);
	const after = closed === -1 ? held.subarray(0, 0) : held.subarray(closed);
	if (!after.every((byte) => byte === 0 || byte === 0x20)) return undefined;
	const text = digits.toString("latin1");
	if (!/^[0-7]+$/.test(text)) return undefined;
	const value = Number.parseInt(text, 8);
	return Number.isSafeInteger(value) ? value : undefined;
}

/** The sum of `block`'s bytes, its own sum field read as spaces. */
function sumOf(block: Buffer): number {
	let sum = 0;
	for (let at = 0; at < BLOCK; at += 1) {
		const inSum = at >= SUM.at && at < SUM.at + SUM.bytes;
		sum += inSum ? 0x20 : (block[at] ?? 0);
	}
	return sum;
}

/** A sum as its field holds it: six octal digits, a zero byte, a space. */
function sumText(sum: number): string {
	return `${sum.toString(8).padStart(6, "0")}\u0000 `;
}
