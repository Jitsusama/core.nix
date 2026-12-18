/**
 * A lane's capture as a hypha's record keeps it.
 *
 * A capture (`lane-capture.ts`) is files as they lay, patches and
 * git's bundles: binary, of any name and any size. A hypha's record
 * keeps under its attachments only text of at most a mebibyte a file
 * (`../../core/internal/quest/record.ts`): what breaks that is told
 * to every session as out of shape, refuses the hypha's seal and is
 * held back by the backup, so it would travel nowhere. So each file
 * of a capture is kept under a name that says nothing of what it
 * holds, beside the one note that names each file, its size, its
 * sha256 and its parts in order. A file that is text within what one
 * part holds is kept as it is, so a patch or a note is read in the
 * record, by a session and by the backup's scan for secrets alike.
 * Any other is kept as base64 text in parts within the limit, each
 * cut where three bytes end, so a file's parts joined decode as one:
 * `cat 0001-*.b64 | base64 -d`. A link is kept as where it led.
 *
 * What is kept is read back before it counts: each file's parts,
 * joined and decoded, hash as the file did. A record is no store, so
 * a capture past what one keeps of a folder is not kept at all, and
 * the folder stays for the machine's sweep.
 */

import { createHash } from "node:crypto";
import {
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { ATTACHMENT_LIMITS } from "../../core/internal/quest/record.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { liesAt } from "./lane.ts";
import { CAPTURE_NOTE, type LaneCapture } from "./lane-capture.ts";

/** The bytes of a file one part holds: whole threes, a mebibyte of text at most. */
const PART_BYTES = 720 * 1024;

/** A file of a capture, as the record keeps it. */
export interface KeptFile {
	/** Its path within the capture: under `files/`, or a repository's patch or bundle. */
	readonly file: string;
	readonly bytes: number;
	readonly sha256: string;
	/** Whether its one part is the file itself, or its parts are base64 of it. */
	readonly as: "text" | "base64";
	/** Its parts beside the note, in order. */
	readonly parts: readonly string[];
}

/** A link of a capture, kept as where it led. */
export interface KeptLink {
	readonly file: string;
	readonly to: string;
}

/** The note a kept capture lies beside. */
export interface KeptNote extends LaneCapture {
	readonly kept: readonly KeptFile[];
	readonly links: readonly KeptLink[];
}

/** Whether a capture is kept, or why nothing of it is. */
export type Kept =
	| { readonly ok: true }
	| {
			readonly ok: false;
			readonly why: string;
			/** That the capture is more than a record keeps of one folder, however often it is asked. */
			readonly over?: true;
	  };

/** How a kept file comes back, the first step its note says. */
const UNPACK =
	"Each file of kept lies beside this note: one kept as text is its one part as it is; one kept as base64 is its parts joined in order and decoded, as `cat 0001-*.b64 | base64 -d > clone-1.bundle`. Put each at its path in a folder; sha256 says what it hashes to. Make each of links a link to where it led. The steps after this are of that folder.";

/** The files and links under `raw`, by their paths within it, in order. */
function filesOf(raw: string, below = ""): string[] {
	const found: string[] = [];
	for (const entry of readdirSync(join(raw, below), { withFileTypes: true })) {
		const rel = below === "" ? entry.name : `${below}/${entry.name}`;
		if (entry.isDirectory()) found.push(...filesOf(raw, rel));
		else if (rel !== CAPTURE_NOTE) found.push(rel);
	}
	return found.sort();
}

/** Whether a file is text one part holds: within a part, with no NUL where an attachment is sniffed. */
const isText = (data: Buffer): boolean =>
	data.length <= PART_BYTES &&
	!data.subarray(0, ATTACHMENT_LIMITS.sniffBytes).includes(0);

const hashOf = (data: Buffer): string =>
	createHash("sha256").update(data).digest("hex");

/** How a refusal opens that says a capture is more than a record keeps of one folder. */
const OVER = "what is only in it comes to more than";

/** Writes the capture at `raw` into `into`; answers why it isn't whole, or nothing. */
function written(
	capture: LaneCapture,
	raw: string,
	into: string,
	most: number,
): string | undefined {
	const kept: KeptFile[] = [];
	const links: KeptLink[] = [];
	let bytes = 0;
	for (const file of filesOf(raw)) {
		const from = join(raw, file);
		const at = lstatSync(from);
		if (at.isSymbolicLink()) {
			links.push({ file, to: readlinkSync(from) });
			continue;
		}
		bytes += at.size;
		if (bytes > most) {
			return `${OVER} ${most} bytes, which is as much as a hypha's record keeps of one folder`;
		}
		const data = readFileSync(from);
		const parts: string[] = [];
		const number = String(kept.length + 1).padStart(4, "0");
		const sha256 = hashOf(data);
		if (isText(data)) {
			writeFileSync(join(into, `${number}.txt`), data);
			parts.push(`${number}.txt`);
			kept.push({ file, bytes: data.length, sha256, as: "text", parts });
			continue;
		}
		for (let start = 0; start < data.length; ) {
			const part = `${number}-${String(parts.length + 1).padStart(3, "0")}.b64`;
			const end = start + PART_BYTES;
			writeFileSync(
				join(into, part),
				data.subarray(start, end).toString("base64"),
			);
			parts.push(part);
			start = end;
		}
		kept.push({ file, bytes: data.length, sha256, as: "base64", parts });
	}
	const note: KeptNote = {
		...capture,
		kept,
		links,
		back: [UNPACK, ...capture.back],
	};
	const text = `${JSON.stringify(note, null, 2)}\n`;
	if (Buffer.byteLength(text) > ATTACHMENT_LIMITS.textBytes) {
		return "the note of what it holds is longer than a hypha's record keeps a file";
	}
	writeFileSync(join(into, CAPTURE_NOTE), text);
	if (readFileSync(join(into, CAPTURE_NOTE), "utf8") !== text) {
		return "what was kept didn't read back: its note is not what was written";
	}
	for (const { file, sha256, as, parts } of kept) {
		const read = Buffer.concat(
			parts.map((part) => readFileSync(join(into, part))),
		);
		const back = as === "text" ? read : Buffer.from(String(read), "base64");
		if (hashOf(back) !== sha256) {
			return `what was kept didn't read back: ${file} decodes to something else`;
		}
	}
	return undefined;
}

/**
 * Keeps the capture written at `raw`, whose note is `capture`, in the
 * folder `into` of a hypha's attachments, read back before it
 * answers; at most `most` bytes of it. Where it can't be kept whole
 * it leaves nothing there and says why.
 */
export function keepInRecord(
	capture: LaneCapture,
	raw: string,
	into: string,
	most: number,
): Kept {
	if (liesAt(into)) {
		return { ok: false, why: `something lies already at ${into}` };
	}
	let why: string | undefined;
	try {
		mkdirSync(into, { recursive: true });
		why = written(capture, raw, into, most);
	} catch (error) {
		why = `it couldn't be kept in the record (${oneLine(messageOf(error))})`;
	}
	if (why === undefined) return { ok: true };
	const left = tidyTree(into);
	return {
		ok: false,
		...(why.startsWith(OVER) ? { over: true as const } : {}),
		why:
			left === undefined
				? why
				: `${why}; and what was written of it at ${into} couldn't be removed (${oneLine(left)})`,
	};
}
