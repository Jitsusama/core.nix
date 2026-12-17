/**
 * The quests' records on this machine, read as the lines that may say a
 * need's words (recall.ts ranks them).
 *
 * A quest's folder holds what its cells wrote as they worked: its
 * README with a summary and the newest of its journey, the journey's
 * older entries in JOURNEY.md, in the file it was kept in before that
 * and in a file a day and machine under attachments/journey/, and its
 * plans, research, briefs and reports. Each is read as blocks, a list
 * item or a paragraph with its wrapped lines joined, since a journey's
 * entry is one item and a summary's sentence runs over lines; a block
 * is kept only where it may say a thing of the need, so a recall reads
 * megabytes and weighs a few hundred lines.
 *
 * Every read is bounded ({@link ReadBounds}): a file is read to a
 * length, a quest's newest journey files and newest documents alone,
 * and the whole pass stops at so many bytes read, so many characters
 * kept or a time, each asked before every file. What a bound cut is
 * counted and never passed off as read: the quests the pass stopped
 * before, those read only in part, and those whose README this account
 * could not read. It reads off the session's turn, a file at a time,
 * and opens no link and no pipe as a file: a README that is a link
 * would read a file outside the quests' folder as a quest's own words,
 * and a pipe would hold the read for ever.
 */

import { constants, type Dirent } from "node:fs";
import { lstat, open, readdir } from "node:fs/promises";
import { join } from "node:path";
import {
	FORMER_JOURNEY_FILE,
	isJourneyPointer,
	JOURNEY_FILE,
	JOURNEY_FOLDER,
} from "../internal/quest/documents/journey.ts";
import { oneLine } from "./one-line.ts";
import {
	maySay,
	type RecallLine,
	type RecallPlace,
	type RecallRecord,
} from "./recall.ts";

/** What one pass over the quests' records is held to. */
export interface ReadBounds {
	/** The most bytes read of one file, from its start: a journey is newest first. */
	readonly file: number;
	/** The most bytes read in the pass. */
	readonly all: number;
	/** The most characters of blocks the pass hands on to be ranked. */
	readonly kept: number;
	/** The newest journey files read of one quest, a file a day and machine. */
	readonly journeyFiles: number;
	/** The newest documents read of one quest's folder of a kind. */
	readonly documents: number;
	/** The time the pass stops at, as a clock's milliseconds; never, left out. */
	readonly until?: number;
	/** The clock `until` is read against; the machine's, left out. */
	readonly now?: () => number;
}

/** The bounds of a pass nobody gave others. */
const BOUNDS: ReadBounds = {
	file: 4 * 1024 * 1024,
	all: 256 * 1024 * 1024,
	kept: 16 * 1024 * 1024,
	journeyFiles: 60,
	documents: 40,
};

/** The folders of a quest that hold its documents. */
const DOCUMENT_FOLDERS = ["plans", "research", "briefs", "reports"];

/** A quest's folder by its name. */
const QUEST_FOLDER = /^(?:QEST|HYPH)-\d{8}-[A-Z0-9]{6}$/;

/** A journey's entry: a list item opening with its day in bold. */
const JOURNEY_ENTRY = /^[-*]\s+\*\*(\d{4}-\d{2}-\d{2})[^*]*\*\*:?\s*/;

/**
 * A status as a quest's record says one: a short lowercase word. What
 * a README says there is printed in an answer outside any quote, so
 * anything else is no status.
 */
const STATUS = /^status:[ \t]*([a-z][a-z-]{0,23})[ \t]*$/m;

/** The day a quest's record says it last changed: a date and no more. */
const UPDATED = /^updated:[ \t]*(\d{4}-\d{2}-\d{2})[ \t]*$/m;

/** What the records here hold that may say a need. */
export interface RecordsRead {
	/** The quests with a block that may say a thing of the need. */
	readonly records: readonly RecallRecord[];
	/** How many quests were read, those holding no word among them. */
	readonly read: number;
	/** How many quests the pass stopped before, a bound of it met. */
	readonly unread: number;
	/** How many of those read were read only in part, a bound cutting them. */
	readonly partly: number;
	/** How many quests' READMEs this account could not read. */
	readonly unreadable: number;
	/** Why the quests' folder itself could not be listed, where it couldn't. */
	readonly refused?: string;
}

/** One pass's count of what it has read and kept, and of what it cut. */
interface Pass {
	readonly bounds: ReadBounds;
	readonly may: (lower: string) => boolean;
	bytes: number;
	kept: number;
	/** Whether a bound cut the quest being read. */
	cut: boolean;
}

/** Whether a pass has met a bound of its own, so it reads no further file. */
function isSpent(pass: Pass): boolean {
	const { all, kept, until, now = Date.now } = pass.bounds;
	return (
		pass.bytes >= all ||
		pass.kept >= kept ||
		(until !== undefined && now() >= until)
	);
}

/** A file's text, or the code of why it wasn't read. */
type FileRead =
	| { readonly text: string; readonly bytes: number; readonly cut: boolean }
	| { readonly failed: string };

/**
 * A plain file's text from its start, at most `most` bytes of it, with
 * whether that left some out. A link is not followed and a pipe is not
 * waited on: either is told as a failure, as a file that is gone is.
 */
async function textOf(path: string, most: number): Promise<FileRead> {
	try {
		const file = await open(
			path,
			constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK,
		);
		try {
			const stat = await file.stat();
			if (!stat.isFile()) return { failed: "ENOTFILE" };
			const bytes = Buffer.alloc(Math.min(stat.size, most));
			const { bytesRead } = await file.read(bytes, 0, bytes.length, 0);
			return {
				text: bytes.subarray(0, bytesRead).toString("utf8"),
				bytes: bytesRead,
				cut: stat.size > most,
			};
		} finally {
			await file.close();
		}
	} catch (error) {
		// A file gone since it was listed, a link, or one this account
		// can't read: the caller counts which, and the pass goes on.
		return { failed: (error as NodeJS.ErrnoException).code ?? "EIO" };
	}
}

/**
 * The entries of the folder `within` a quest's `folder`, or none where
 * it is missing, unreadable or reached through a link. A listing
 * follows a link, and what it lists is then opened by a path through
 * it, so a `plans` pointing elsewhere would hand the asking session
 * passages of markdown outside the quest, past a fence that keeps them
 * from it. So each folder on the way is looked at itself, and a quest
 * whose documents' folder is a link is read without its documents.
 */
async function entriesOf(folder: string, within: string): Promise<Dirent[]> {
	try {
		let at = folder;
		for (const part of within.split("/")) {
			at = join(at, part);
			if (!(await lstat(at)).isDirectory()) return [];
		}
		return await readdir(at, { withFileTypes: true });
	} catch {
		// A quest with no such folder has nothing there to read.
		return [];
	}
}

/**
 * The plain markdown files of the folder `within` a quest's `folder`,
 * newest name first, links left out.
 */
async function markdownIn(folder: string, within: string): Promise<string[]> {
	return (await entriesOf(folder, within))
		.filter((one) => one.isFile() && one.name.endsWith(".md"))
		.map((one) => one.name)
		.sort()
		.reverse();
}

/**
 * Markdown as blocks: a heading, a list item with the lines under it,
 * or a paragraph, each on one line. A fenced block's lines are left
 * out, being code or output rather than what a cell said.
 */
export function blocksOf(text: string): string[] {
	const blocks: string[] = [];
	let block: string[] = [];
	let fenced = false;
	const end = () => {
		if (block.length > 0) blocks.push(oneLine(block.join(" ")));
		block = [];
	};
	for (const line of text.split("\n")) {
		if (/^\s*(```|~~~)/.test(line)) {
			end();
			fenced = !fenced;
			continue;
		}
		if (fenced) continue;
		if (line.trim() === "") end();
		else if (/^#{1,6}\s/.test(line)) {
			end();
			blocks.push(oneLine(line));
		} else if (/^\s*([-*+]|\d+[.)])\s/.test(line)) {
			end();
			block.push(line);
		} else block.push(line);
	}
	end();
	return blocks.filter((one) => one !== "");
}

/** A README's front matter and the text after it. */
function parted(text: string): { front: string; body: string } {
	const fenced = /^---\n([\s\S]*?)\n---\n?/.exec(text);
	return fenced === null
		? { front: "", body: text }
		: { front: fenced[1] ?? "", body: text.slice(fenced[0].length) };
}

/** What a README says of its quest, and its blocks by where they are. */
function readmeRead(text: string): {
	title: string;
	status?: string;
	updated?: string;
	blocks: { place: RecallPlace; text: string }[];
} {
	const { front, body } = parted(text);
	const status = STATUS.exec(front)?.[1];
	const updated = UPDATED.exec(front)?.[1];
	let title = "";
	let place: RecallPlace = "summary";
	const blocks: { place: RecallPlace; text: string }[] = [];
	for (const block of blocksOf(body)) {
		const heading = /^(#{1,6})\s+(.*)$/.exec(block);
		if (heading === null) {
			// Every README's Journey section holds the one line saying where
			// the journey is kept: no cell's words, and said by every record.
			if (!isJourneyPointer(block)) blocks.push({ place, text: block });
			continue;
		}
		const named = (heading[2] ?? "").replace(/^[^\p{L}\p{N}]+/u, "");
		if (heading[1] === "#" && title === "" && !/^journey$/i.test(named)) {
			title = named;
		} else if (/^journey$/i.test(named)) place = "journey";
		else if (/^summary$/i.test(named)) place = "summary";
		else place = "document";
	}
	return {
		title,
		...(status === undefined ? {} : { status }),
		...(updated === undefined ? {} : { updated }),
		blocks,
	};
}

/** A block as a record's line, a journey's entry with its day apart. */
function lineOf(place: RecallPlace, text: string, from?: string): RecallLine {
	const entry = place === "journey" ? JOURNEY_ENTRY.exec(text) : null;
	return {
		place,
		text: entry === null ? text : text.slice(entry[0].length),
		...(entry?.[1] === undefined ? {} : { day: entry[1] }),
		...(from === undefined ? {} : { from }),
	};
}

/** The blocks a pass keeps of those given, counted against its bound. */
function keptOf<Block extends { readonly text: string }>(
	blocks: readonly Block[],
	pass: Pass,
): Block[] {
	const kept = blocks.filter((block) => pass.may(block.text.toLowerCase()));
	pass.kept += kept.reduce((sum, block) => sum + block.text.length, 0);
	return kept;
}

/**
 * The blocks of the file `from` names in a quest's `folder` that may
 * say the need, as lines written at `place`; none where the file holds
 * none, which is told before any block is cut, or where the pass is
 * spent, which marks the quest as cut.
 */
async function linesIn(
	folder: string,
	from: string,
	place: RecallPlace,
	pass: Pass,
): Promise<RecallLine[]> {
	if (isSpent(pass)) {
		pass.cut = true;
		return [];
	}
	const read = await textOf(join(folder, from), pass.bounds.file);
	if ("failed" in read) {
		// A file that isn't there is no cut; one that is and can't be read
		// leaves its quest read in part.
		if (read.failed !== "ENOENT") pass.cut = true;
		return [];
	}
	pass.bytes += read.bytes;
	if (read.cut) pass.cut = true;
	if (!pass.may(read.text.toLowerCase())) return [];
	return keptOf(
		blocksOf(read.text).map((text) => ({ text })),
		pass,
	).map((block) => lineOf(place, block.text, from));
}

/** The newest `most` of `names`, marking the quest as cut where more are left. */
function newest(names: readonly string[], most: number, pass: Pass): string[] {
	if (names.length > most) pass.cut = true;
	return names.slice(0, most);
}

/**
 * One quest's record, as the lines of it that may say the need; the
 * code of why where its README can't be read.
 */
async function recordOf(
	quests: string,
	hypha: string,
	pass: Pass,
): Promise<RecallRecord | { readonly failed: string }> {
	const folder = join(quests, hypha);
	const readme = await textOf(join(folder, "README.md"), pass.bounds.file);
	if ("failed" in readme) return readme;
	pass.bytes += readme.bytes;
	if (readme.cut) pass.cut = true;
	const { title, status, updated, blocks } = readmeRead(readme.text);
	const lines: RecallLine[] = [
		{ place: "title", text: title },
		...keptOf(blocks, pass).map((block) =>
			lineOf(block.place, block.text, "README.md"),
		),
		...(await linesIn(folder, JOURNEY_FILE, "journey", pass)),
		...(await linesIn(folder, FORMER_JOURNEY_FILE, "journey", pass)),
	];
	const days = await markdownIn(folder, JOURNEY_FOLDER);
	for (const name of newest(days, pass.bounds.journeyFiles, pass)) {
		lines.push(
			...(await linesIn(folder, `${JOURNEY_FOLDER}/${name}`, "journey", pass)),
		);
	}
	for (const kind of DOCUMENT_FOLDERS) {
		const names = await markdownIn(folder, kind);
		for (const name of newest(names, pass.bounds.documents, pass)) {
			lines.push(
				...(await linesIn(folder, `${kind}/${name}`, "document", pass)),
			);
		}
	}
	return {
		hypha,
		title,
		...(status === undefined ? {} : { status }),
		...(updated === undefined ? {} : { updated }),
		lines,
	};
}

/** The quests' folders under `quests` by name, newest first, or why not. */
async function questsIn(
	quests: string,
): Promise<{ names: string[]; refused?: string }> {
	try {
		const entries = await readdir(quests, { withFileTypes: true });
		return {
			names: entries
				.filter((one) => one.isDirectory() && QUEST_FOLDER.test(one.name))
				.map((one) => one.name)
				.sort()
				.reverse(),
		};
	} catch (error) {
		// A machine with no quests' folder holds no record; a folder this
		// account can't list is said, since no record was looked through
		// and an asker told only «none holds it» would reword and ask again.
		const code = (error as NodeJS.ErrnoException).code ?? "EIO";
		return code === "ENOENT" ? { names: [] } : { names: [], refused: code };
	}
}

/**
 * Every quest's record under `quests` as the lines that may say a need
 * of these `words`, newest quest first, within `bounds` where given,
 * with how many quests were read, read in part, unreadable and left
 * unread.
 */
export async function recordsHolding(
	quests: string,
	words: readonly string[],
	bounds: Partial<ReadBounds> = {},
): Promise<RecordsRead> {
	const { names, refused } = await questsIn(quests);
	const pass: Pass = {
		bounds: { ...BOUNDS, ...bounds },
		may: maySay(words),
		bytes: 0,
		kept: 0,
		cut: false,
	};
	const records: RecallRecord[] = [];
	let read = 0;
	let partly = 0;
	let unreadable = 0;
	for (const hypha of names) {
		if (isSpent(pass)) break;
		pass.cut = false;
		const record = await recordOf(quests, hypha, pass);
		if ("failed" in record) {
			// A folder with no README yet is a quest being made, read whole
			// as holding nothing; any other failure is a record not read.
			if (record.failed === "ENOENT") read++;
			else unreadable++;
			continue;
		}
		read++;
		if (pass.cut) partly++;
		// A title alone says what the quest is; it is kept only where it
		// or another line of the record may say a thing of the need.
		const holds =
			record.lines.length > 1 || pass.may(record.title.toLowerCase());
		if (holds) records.push(record);
	}
	return {
		records,
		read,
		unread: names.length - read - unreadable,
		partly,
		unreadable,
		...(refused === undefined ? {} : { refused }),
	};
}
