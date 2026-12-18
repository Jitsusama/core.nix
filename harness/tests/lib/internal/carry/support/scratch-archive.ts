/**
 * Archives for the scratch cases, written and read by a tar of the
 * cases' own: an archive is another machine's word where it lands, so
 * the cases write ones the harness never would (a link, a path that
 * climbs, a size that lies) and read what the harness packed without
 * asking the code they judge.
 */

import {
	mkdirSync,
	readFileSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";

const BLOCK = 512;

/** One entry as a case writes it, with nothing held to any rule. */
export interface RawEntry {
	readonly path: string;
	/** Tar's type letter: "0" a file, "5" a folder, "2" a link. */
	readonly type?: string;
	readonly holds?: string;
	/** The size its header says; what it holds unless a case lies. */
	readonly says?: number;
	/** When it was written, in seconds. */
	readonly modified?: number;
	/** The mode its header says. */
	readonly mode?: number;
	/** What a link points at. */
	readonly link?: string;
}

/** The archive at `file` holding `entries`, closed as tar closes one. */
export function archiveOf(file: string, entries: readonly RawEntry[]): string {
	writeFileSync(
		file,
		Buffer.concat([...entries.flatMap(blocksOf), Buffer.alloc(2 * BLOCK)]),
	);
	return file;
}

/** The header of `entry` and the blocks of what it holds. */
export function blocksOf(entry: RawEntry): Buffer[] {
	const held = Buffer.from(entry.holds ?? "", "utf8");
	const header = Buffer.alloc(BLOCK);
	header.write(entry.path, 0, 100, "utf8");
	header.write(octal(entry.mode ?? 0o644, 7), 100, "latin1");
	header.write(octal(0, 7), 108, "latin1");
	header.write(octal(0, 7), 116, "latin1");
	header.write(octal(entry.says ?? held.length, 11), 124, "latin1");
	header.write(octal(entry.modified ?? 1_797_000_000, 11), 136, "latin1");
	header.write(entry.type ?? "0", 156, "latin1");
	header.write(entry.link ?? "", 157, 100, "utf8");
	header.write("ustar\u000000", 257, "latin1");
	header.write(`${octal(sumOf(header), 6)}\u0000 `, 148, "latin1");
	const padding = Buffer.alloc((BLOCK - (held.length % BLOCK)) % BLOCK);
	return [header, held, padding];
}

function octal(value: number, digits: number): string {
	return value.toString(8).padStart(digits, "0");
}

/** A header's sum, its own sum field counted as spaces. */
function sumOf(header: Buffer): number {
	let sum = 8 * 0x20;
	for (const [at, byte] of header.entries()) {
		if (at < 148 || at >= 156) sum += byte;
	}
	return sum;
}

/** What an archive holds, by path: a file's text, or "/" for a folder. */
export function heldIn(file: string): Record<string, string> {
	const bytes = readFileSync(file);
	const held: Record<string, string> = {};
	for (let at = 0; at + BLOCK <= bytes.length; ) {
		const header = bytes.subarray(at, at + BLOCK);
		if (header.every((byte) => byte === 0)) break;
		const name = textAt(header, 0, 100);
		const prefix = textAt(header, 345, 155);
		const size = Number.parseInt(textAt(header, 124, 12), 8);
		const path = prefix === "" ? name : `${prefix}/${name}`;
		at += BLOCK;
		// A folder is written with a slash last, as tar writes one.
		if (textAt(header, 156, 1) === "5") held[path.replace(/\/$/, "")] = "/";
		else held[path] = bytes.toString("utf8", at, at + size);
		at += size + ((BLOCK - (size % BLOCK)) % BLOCK);
	}
	return held;
}

/** The paths the archive at `file` holds, in the order it holds them. */
export function pathsHeldIn(file: string): string[] {
	return Object.keys(heldIn(file));
}

function textAt(header: Buffer, at: number, bytes: number): string {
	const field = header.subarray(at, at + bytes);
	const end = field.indexOf(0);
	return field.toString("utf8", 0, end === -1 ? bytes : end).trim();
}

/** A scratch and the folder its archive is written in. */
export interface Places {
	readonly scratch: string;
	readonly into: string;
}

/** The scratch of `quest` made under `at`, and a staging folder beside it. */
export function placesIn(at: string, quest: string): Places {
	const places = { scratch: join(at, quest), into: join(at, "staging") };
	mkdirSync(places.scratch);
	mkdirSync(places.into);
	return places;
}

/** Writes `holds` at `path` under `at`, making its folders. */
export function wrote(at: string, path: string, holds = "x\n"): string {
	const file = join(at, path);
	mkdirSync(join(file, ".."), { recursive: true });
	writeFileSync(file, holds);
	return file;
}

/** Says the file at `file` was last written at `seconds`. */
export function writtenAt(file: string, seconds: number): void {
	utimesSync(file, seconds, seconds);
}

/** Makes `name`, in `at`, a link to `target`: the harness packs none. */
export function linked(at: string, name: string, target: string): void {
	symlinkSync(target, join(at, name));
}
