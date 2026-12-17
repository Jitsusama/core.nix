/**
 * The diff model, in git's own dialect.
 *
 * Every backend surveyed can produce a unified diff, and
 * unified diff is the only representation all of them share,
 * so it is the substrate's diff currency. A file has an old
 * side and a new side, which is what git calls them; the
 * forge convention of "left" and "right" stays inside the
 * providers that invented it.
 */

import { count } from "../../ui/count.ts";

/** How a file changed between the two sides. */
export type DiffStatus = "added" | "deleted" | "modified" | "renamed";

/**
 * Which side of the diff something sits on. Git's own words:
 * the forge convention of "left" and "right" stays inside the
 * providers that invented it.
 */
export type DiffSide = "old" | "new";

/** One line of a hunk, numbered on whichever sides hold it. */
export interface DiffLine {
	kind: "context" | "added" | "removed";
	/** Line number on the old side, when it exists there. */
	oldLine?: number;
	/** Line number on the new side, when it exists there. */
	newLine?: number;
	/** Line content, without the leading marker. */
	text: string;
}

/** A contiguous run of changed lines. */
export interface DiffHunk {
	oldStart: number;
	oldCount: number;
	newStart: number;
	newCount: number;
	/** Heading git guessed for the enclosing section. */
	section?: string;
	lines: DiffLine[];
}

/** One file's worth of diff. */
export interface DiffFile {
	/** Path on the old side; absent when the file was added. */
	oldPath?: string;
	/** Path on the new side; absent when the file was deleted. */
	newPath?: string;
	status: DiffStatus;
	/** Blob id of the old side, when the diff reports it. */
	oldBlob?: string;
	/** Blob id of the new side, when the diff reports it. */
	newBlob?: string;
	/** Rename similarity percentage, for renames. */
	similarity?: number;
	/** True when git declined to show content. */
	binary?: boolean;
	hunks: DiffHunk[];
}

/** A parsed unified diff. */
export interface DiffModel {
	files: DiffFile[];
}

/**
 * The `@@` line for this hunk, as git would write it.
 *
 * Reconstructed from the parts rather than kept as text,
 * because a provider that built a hunk itself never had the
 * line, and storing both invites them to disagree. Git omits
 * the count when a range covers exactly one line, so this does
 * too: the header is fed back to tools that expect git's own
 * spelling.
 */
export function hunkHeader(hunk: DiffHunk): string {
	const side = (start: number, count: number) =>
		count === 1 ? `${start}` : `${start},${count}`;
	const range = `@@ -${side(hunk.oldStart, hunk.oldCount)} +${side(hunk.newStart, hunk.newCount)} @@`;
	return hunk.section ? `${range} ${hunk.section}` : range;
}

/**
 * The one path this file is known by, for matching and lookup.
 *
 * The new side wins, falling back to the old for a file that
 * was deleted. Distinct from `displayPath` on purpose: a label
 * can say a file moved, but anything comparing paths needs a
 * single real one, and a rename shown as a journey would match
 * nothing.
 */
export function filePath(file: DiffFile): string {
	return file.newPath ?? file.oldPath ?? "";
}

/**
 * The path to put in front of a person.
 *
 * The new side by default, since that is where the code now
 * lives, but a rename says both halves: a reader who knows the
 * old name needs to find it, and one who knows neither needs
 * to see that the move happened at all.
 */
export function displayPath(file: DiffFile): string {
	if (file.status === "renamed" && file.oldPath && file.newPath) {
		return `${file.oldPath} -> ${file.newPath}`;
	}
	return filePath(file);
}

/**
 * How many lines this file added and removed.
 *
 * Counted from the hunks rather than carried as a field,
 * because a diff that arrived as text has no other source and
 * a second source would be a second thing to get wrong. A
 * binary file has no hunks and so counts as neither.
 */
export function changeCounts(file: DiffFile): {
	additions: number;
	deletions: number;
} {
	let additions = 0;
	let deletions = 0;
	for (const hunk of file.hunks) {
		for (const line of hunk.lines) {
			if (line.kind === "added") additions += 1;
			else if (line.kind === "removed") deletions += 1;
		}
	}
	return { additions, deletions };
}

/**
 * This line's number on one side, when it exists there.
 *
 * An added line has no old number and a removed line has no
 * new one, so the answer is honestly absent rather than zero.
 */
export function lineNumberOn(
	line: DiffLine,
	side: DiffSide,
): number | undefined {
	return side === "old" ? line.oldLine : line.newLine;
}

const FILE_HEADER = /^diff --git /;
const FILE_HEADER_PATHS = /^diff --git a\/(.+) b\/(.+)$/;
const INDEX_LINE = /^index ([0-9a-f]+)\.\.([0-9a-f]+)/;
const SIMILARITY_LINE = /^similarity index (\d+)%/;
const HUNK_HEADER = /^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@ ?(.*)$/;
const NO_NEWLINE = /^\\ No newline/;

/** A file being assembled while walking the diff. */
interface PartialFile extends DiffFile {
	status: DiffStatus;
	hunks: DiffHunk[];
}

/**
 * Start a file from its `diff --git` header. The header is
 * the only place a binary file or a bare mode change names
 * its paths, since git omits the `---` and `+++` pair for
 * those; when the pair is present it overrides these.
 */
function startFile(header: string): PartialFile {
	const file: PartialFile = { status: "modified", hunks: [] };
	const paths = FILE_HEADER_PATHS.exec(header);
	if (paths) {
		file.oldPath = paths[1];
		file.newPath = paths[2];
	}
	return file;
}

/**
 * Strip the `a/` or `b/` prefix git puts on diff paths.
 * `/dev/null` means the file does not exist on that side.
 */
function diffPath(raw: string): string | undefined {
	if (raw === "/dev/null") return undefined;
	return raw.replace(/^[ab]\//, "");
}

function readHunkHeader(line: string): DiffHunk | undefined {
	const match = HUNK_HEADER.exec(line);
	if (!match) return undefined;
	const [, oldStart, oldCount, newStart, newCount, section] = match;
	return {
		oldStart: Number(oldStart),
		// git omits the count when the range covers one line.
		oldCount: oldCount === undefined ? 1 : Number(oldCount),
		newStart: Number(newStart),
		newCount: newCount === undefined ? 1 : Number(newCount),
		...(section ? { section } : {}),
		lines: [],
	};
}

/**
 * Append one body line to a hunk, numbering it on whichever
 * sides it exists on. Returns the advanced cursors.
 */
function readBodyLine(
	hunk: DiffHunk,
	line: string,
	oldLine: number,
	newLine: number,
): { oldLine: number; newLine: number } {
	const text = line.slice(1);
	if (line.startsWith("+")) {
		hunk.lines.push({ kind: "added", newLine, text });
		return { oldLine, newLine: newLine + 1 };
	}
	if (line.startsWith("-")) {
		hunk.lines.push({ kind: "removed", oldLine, text });
		return { oldLine: oldLine + 1, newLine };
	}
	hunk.lines.push({ kind: "context", oldLine, newLine, text });
	return { oldLine: oldLine + 1, newLine: newLine + 1 };
}

/**
 * Read one of the header lines that sit between a file
 * header and its first hunk: paths, mode changes, renames,
 * blob ids and the binary marker.
 */
function readFileHeader(file: PartialFile, line: string): void {
	if (line.startsWith("--- ")) {
		file.oldPath = diffPath(line.slice(4));
		return;
	}
	if (line.startsWith("+++ ")) {
		file.newPath = diffPath(line.slice(4));
		return;
	}
	if (line.startsWith("new file mode")) {
		file.status = "added";
		// The header named both sides; an added file has no old one.
		file.oldPath = undefined;
		return;
	}
	if (line.startsWith("deleted file mode")) {
		file.status = "deleted";
		file.newPath = undefined;
		return;
	}
	if (line.startsWith("rename from ")) {
		file.status = "renamed";
		file.oldPath = line.slice("rename from ".length);
		return;
	}
	if (line.startsWith("rename to ")) {
		file.status = "renamed";
		file.newPath = line.slice("rename to ".length);
		return;
	}
	if (line.startsWith("Binary files")) {
		file.binary = true;
		return;
	}

	const similarity = SIMILARITY_LINE.exec(line);
	if (similarity) {
		file.similarity = Number(similarity[1]);
		return;
	}
	const index = INDEX_LINE.exec(line);
	if (index) {
		file.oldBlob = index[1];
		file.newBlob = index[2];
	}
}

/**
 * Parse git's unified diff output into a `DiffModel`.
 *
 * Tolerant by design: a diff arrives from whichever backend
 * produced it, so an unrecognized header line is skipped
 * rather than treated as an error.
 */
export function parseUnifiedDiff(text: string): DiffModel {
	const files: DiffFile[] = [];
	let file: PartialFile | undefined;
	let hunk: DiffHunk | undefined;
	let oldLine = 0;
	let newLine = 0;

	for (const line of text.split("\n")) {
		if (FILE_HEADER.test(line)) {
			file = startFile(line);
			files.push(file);
			hunk = undefined;
			continue;
		}
		if (!file) continue;

		const header = readHunkHeader(line);
		if (header) {
			hunk = header;
			file.hunks.push(hunk);
			oldLine = hunk.oldStart;
			newLine = hunk.newStart;
			continue;
		}

		if (hunk) {
			// The no-newline marker annotates the line above it
			// rather than being a line of its own.
			if (NO_NEWLINE.test(line)) continue;
			if (line === "") continue;
			({ oldLine, newLine } = readBodyLine(hunk, line, oldLine, newLine));
			continue;
		}

		readFileHeader(file, line);
	}

	return { files };
}

/**
 * How big a change is by what its lines are: what it adds of program,
 * tests, comments and documents, what it removes, and where.
 *
 * A total says nothing of where a change grew. On 13 December 2026 a
 * change of about 85 lines of program stood at 589 of tests after its
 * review rounds, each round's mend a new test, and no line anybody
 * read said so (Joel: "we need to protect ourselves from exploding
 * things that are simple"). So the count is made by kind, wherever a
 * change is put up, marked ready, pushed or put to reviewers.
 *
 * Known wrong: a kind is read from a file's path and a comment from
 * how its line opens, so a block comment's middle lines that open
 * with no star count as program, as do a data file, a comment in a
 * language that opens one otherwise, and a path git wrote in quotes.
 */
export interface Size {
	/** Added lines of program: any file that is no test or document. */
	readonly program: number;
	/** Added lines in tests, their comments apart. */
	readonly tests: number;
	/** Added lines that are comments, in program and tests alike. */
	readonly comments: number;
	/** Added lines in documents. */
	readonly documents: number;
	/** Removed lines, of any kind. */
	readonly removed: number;
	/** Files touched. */
	readonly files: number;
	/** The folders they lie in, two deep, in order. */
	readonly zones: readonly string[];
}

/** A document, by its name's end. */
const DOCUMENT = /\.(md|mdx|txt|rst|adoc)$/i;

/**
 * Whether `diff` changes documents alone: at least one file, and each
 * a document on both its sides, so a program file renamed to a
 * document, or one deleted beside them, is not prose alone.
 */
export function documentsAlone(diff: DiffModel): boolean {
	return (
		diff.files.length > 0 &&
		diff.files.every((file) =>
			[file.oldPath, file.newPath].every(
				(path) => path === undefined || DOCUMENT.test(path.replace(/\t$/, "")),
			),
		)
	);
}

/** A test, by a folder it lies in or by how its name opens or ends. */
const TEST =
	/(^|\/)(tests?|__tests__|spec)\/|(\.(test|spec)|_test|_spec)\.[^/.]+$|(^|\/)test_[^/]+\.py$/i;

/** A file whose comments open with a hash, by its name. */
const HASHED =
	/\.(sh|bash|zsh|py|rb|nix|ya?ml|toml|pl|conf|mk)$|(^|\/)(Makefile|Dockerfile)$/i;

/** How a comment's line opens where they open with a hash. */
const HASH_COMMENT = /^#(?!!)/;

/** How a comment's line opens anywhere else. */
const SLASH_COMMENT = /^(\/\/|\/\*|\*\/|\*( |$))/;

/** The most folders named, past which the rest are counted. */
const MOST_ZONES = 3;

/** Count `diff` by what its lines are; a blank line is none. */
export function sizeOf(diff: DiffModel): Size {
	const tally = { program: 0, tests: 0, comments: 0, documents: 0, removed: 0 };
	const paths = new Set<string>();
	const zones = new Set<string>();
	for (const file of diff.files) {
		// Git writes a tab after a name that holds a space.
		const path = filePath(file).replace(/\t$/, "");
		paths.add(path);
		zones.add(zoneOf(path));
		const kind = DOCUMENT.test(path)
			? "documents"
			: TEST.test(path)
				? "tests"
				: "program";
		const comment = HASHED.test(path) ? HASH_COMMENT : SLASH_COMMENT;
		for (const line of file.hunks.flatMap((hunk) => hunk.lines)) {
			const text = line.text.trim();
			if (line.kind === "context" || text === "") continue;
			if (line.kind === "removed") tally.removed += 1;
			else if (kind !== "documents" && comment.test(text)) tally.comments += 1;
			else tally[kind] += 1;
		}
	}
	return { ...tally, files: paths.size, zones: [...zones].sort() };
}

/** The folder a file lies in, two deep at most; `(top)` for none. */
function zoneOf(path: string): string {
	const folders = path.split("/").slice(0, -1);
	return folders.length === 0 ? "(top)" : folders.slice(0, 2).join("/");
}

/** How many times its program a change's other lines may be, unasked. */
const SEVERAL = 5;

/** The fewest other lines worth asking about at that. */
const WORTH_ASKING = 100;

/** The most other lines a change adds unasked, whatever its program. */
const BUDGET = 800;

/**
 * Whether a change's tests, comments and documents outweigh its
 * program so far that its writer is asked why: several times its
 * program and enough lines to matter, or past a budget. A change of
 * no program is tests or documents by intent, so only the budget
 * asks of it.
 *
 * The measure is chosen from four changes of 13 December 2026: 21 of
 * program under 231 and 285 under 837 are asked; 72 under 357 and 166
 * under 312 are not.
 */
export function outweighs(size: Size): boolean {
	const rest = size.tests + size.comments + size.documents;
	if (rest > BUDGET) return true;
	return (
		size.program > 0 && rest >= WORTH_ASKING && rest >= SEVERAL * size.program
	);
}

/** `size` in one line, with how its other lines stand to its program. */
export function sizeSaid(size: Size): string {
	if (size.files === 0) return "no file changed";
	const rest = size.tests + size.comments + size.documents;
	const named = size.zones.slice(0, MOST_ZONES).join(", ");
	const more = size.zones.length - MOST_ZONES;
	const stands =
		rest === 0
			? ""
			: size.program === 0
				? "; no line of program"
				: `; ${(rest / size.program).toFixed(1)} lines of test, comment and document to each of program`;
	return `${size.program} program, ${size.tests} test, ${size.comments} comment and ${size.documents} document lines added, ${size.removed} removed, in ${count(size.files, "file")} of ${count(size.zones.length, "zone")} (${more > 0 ? `${named} and ${more} more` : named})${stands}`;
}
