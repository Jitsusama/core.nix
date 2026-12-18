/**
 * Which parts of a hypha's README this machine's hypha tool wrote, so
 * the parts a session is told as instruction are never a command's.
 *
 * A README's Context is said to sessions as standing rules, its
 * mission as what a cell works to and its title as what the hypha is
 * (orchestration/standing-rules.ts, wiring/mission-told.ts and
 * context.ts in quest-workflow). The records lie where every session
 * writes attachments from its shell, so a fenced command can write any
 * README there, the steward's among them, and what it wrote was said
 * as rules to every session that read it (the security desk's rank,
 * 18 December 2026). No fence row closes that: a command that can
 * write a hypha's folder can move it aside and lay another of its
 * name.
 *
 * So the reader asks who wrote a part. As the hypha tool writes a
 * README it keeps a sum of each part it changed, a file a hypha, in
 * pi's state, which the agent fence holds read-only inside. A part
 * whose sum is kept and no longer matches is held: not said, and the
 * session is told why and the way on. The sums are unkeyed: a key
 * kept beside them would be as readable as they are writable.
 *
 * A part's sum moves only where the tool's own change moved the part,
 * between the text it read and the text it wrote, never because the
 * disk differs from what is kept: else the tool's next write of
 * anything would vouch for what a command wrote before it.
 *
 * What is left unjudged, and said as it was: a README another account
 * owns, as the node's own account lays on a machine where it has one,
 * since no session's command can make a file of that account's; and a
 * part with no sum kept, which this machine's tool never wrote, as a
 * README the share laid is where node and sessions are one account.
 * Both wait on the node's own word of what it laid. A README standing
 * when a machine first runs this is taken as it stands, once, in one
 * pass over the records; the mark that the pass ran lies with the
 * sums, so no fenced command has it run again.
 *
 * Where a session's commands run in no fence, as a seat's own shell
 * on a machine that is itself the fence, they write the sums as pi
 * does, and the sums there tell only a plain write from the tool's.
 */

import { createHash } from "node:crypto";
import {
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	realpathSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { stateDir } from "../../paths.ts";
import { processGlobal } from "../../process/process-global.ts";
import { writeWhole } from "../../write-whole.ts";
import { isHyphaId } from "../creation/id.ts";
import { ASKER } from "../fields/asker.ts";
import { WORKS_TO } from "../fields/works-to.ts";
import { parseQuestFrontMatter } from "./frontmatter.ts";
import { extractSection, extractTitle } from "./quest-doc.ts";

/** The front matter fields said to a session, or followed for what is. */
const SAID_FIELDS = [
	"purpose",
	"done-when",
	"standing",
	"mission-by",
	ASKER,
	WORKS_TO,
] as const;

/** The fields a mission is said from. */
export const MISSION_PARTS: readonly SaidPart[] = [
	"purpose",
	"done-when",
	"standing",
	"mission-by",
];

/** A part of a README that is said to a session as instruction. */
export type SaidPart = "context" | "title" | (typeof SAID_FIELDS)[number];

/**
 * What is said of a held part after what it is: the cause, in the
 * words every reader shares.
 */
export const NOT_THE_TOOLS =
	"was changed by a write that was not this machine's hypha tool's, as a command's or a hand's edit is, so nothing here vouches for it";

/** The folder of pi's state the sums are kept in. */
const FOLDER = "vouched";

/** The mark, among a records folder's sums, that its one pass ran. */
const PASSED = "standing-taken";

/** A hold: the hypha and which part, never the part's text. */
export interface Hold {
	readonly hypha: string;
	readonly part: SaidPart;
}

/** The entry a session's log keeps for each hold, to count them by. */
export const PART_HELD_ENTRY = "hypha-part-held";

/** Who a reader has told of each hold it finds, to count it. */
export type HoldTold = (hold: Hold) => void;

interface Shared {
	/** The holds told, so one is told once a process. */
	readonly told: Set<string>;
	/** The records folders whose pass this process tried. */
	readonly passed: Set<string>;
	/** The account files are judged against, where tests say. */
	uid: number | undefined;
}

const shared = processGlobal<Shared>("agentic-harness.quest-vouched", () => ({
	told: new Set(),
	passed: new Set(),
	uid: undefined,
}));

/** Judge a README's owner as though pi ran as `uid`; undefined puts its own back. */
export function useOwnUidForTests(uid: number | undefined): void {
	shared.uid = uid;
}

const sumOf = (value: string) =>
	createHash("sha256").update(value).digest("hex");

/**
 * The sum of each said part of `readme`, a part that is absent summed
 * as absent, so a line taken out is a change; nothing where it reads
 * as no hypha's README.
 */
export function partsOf(readme: string): Map<SaidPart, string> | undefined {
	const parsed = parseQuestFrontMatter(readme);
	if (!parsed) return undefined;
	const extra = parsed.frontMatter._extra ?? {};
	const parts = new Map<SaidPart, string>([
		[
			"context",
			sumOf(extractSection(parsed.body, "context").join("\n").trim()),
		],
		["title", sumOf(JSON.stringify(extractTitle(parsed.body) ?? null))],
	]);
	for (const field of SAID_FIELDS) {
		parts.set(field, sumOf(JSON.stringify(extra[field] ?? null)));
	}
	return parts;
}

/** The hypha a README is the record of, and its records folder. */
function placeOf(
	readmePath: string,
): { hypha: string; records: string } | undefined {
	const dir = dirname(readmePath);
	const hypha = basename(dir);
	if (!isHyphaId(hypha)) return undefined;
	const above = dirname(dir);
	try {
		return { hypha, records: realpathSync(above) };
	} catch {
		// No such folder to resolve: named as it was given.
		return { hypha, records: above };
	}
}

/**
 * The folder the sums of the hyphae under `records` are kept in: one
 * for each records folder, so two realms' records, or a test's, never
 * read each other's.
 */
export function vouchedFolder(records: string): string {
	return join(stateDir("quest-workflow"), FOLDER, sumOf(records).slice(0, 16));
}

/** The sums kept in `file`, or nothing where none are or it won't read. */
function keptAt(file: string): Partial<Record<SaidPart, string>> | undefined {
	try {
		const read: unknown = JSON.parse(readFileSync(file, "utf8"));
		return typeof read === "object" && read !== null
			? (read as Partial<Record<SaidPart, string>>)
			: undefined;
	} catch {
		// None kept, or half of one: nothing is vouched by it.
		return undefined;
	}
}

/** The account pi runs as, where the platform names one. */
function ownUid(): number | undefined {
	return shared.uid ?? process.getuid?.();
}

/**
 * Take each README standing under `records` as it stands, once for
 * the machine: a record from before the sums has none, and holding
 * every one would leave no session its rules. Only a README of this
 * account's, and never over sums already kept. A pass that can't
 * write, as a pi inside a fence can't, is tried once a process and
 * leaves everything unjudged.
 */
function takeStanding(records: string, folder: string): void {
	if (shared.passed.has(records)) return;
	shared.passed.add(records);
	const mark = join(folder, PASSED);
	try {
		if (statSync(mark, { throwIfNoEntry: false })) return;
		mkdirSync(folder, { recursive: true });
		for (const name of readdirSync(records)) {
			if (isHyphaId(name)) takeOne(join(records, name, "README.md"), folder);
		}
		writeFileSync(mark, "");
	} catch {
		// Pi's state can't be written here: nothing is taken, nothing judged.
	}
}

/** Keep the sums of the README at `path` where none are kept of its hypha. */
function takeOne(path: string, folder: string): void {
	try {
		const stat = lstatSync(path);
		if (!stat.isFile() || stat.uid !== ownUid()) return;
		const parts = partsOf(readFileSync(path, "utf8"));
		if (!parts) return;
		writeFileSync(
			join(folder, `${basename(dirname(path))}.json`),
			JSON.stringify(Object.fromEntries(parts)),
			{ flag: "wx" },
		);
	} catch {
		// No README there, or its sums are kept already.
	}
}

/**
 * Keep the sum of each part the hypha tool's own write changed in the
 * README at `readmePath`: those that differ between `read`, the text
 * its change was made from, and `written`; every part where `read` is
 * undefined, for a README the write made. Call it once the README is
 * written. Sums that can't be kept vouch for nothing, and the parts
 * are then held and said why.
 */
export function vouchChanged(
	readmePath: string,
	read: string | undefined,
	written: string,
): void {
	const place = placeOf(readmePath);
	const after = partsOf(written);
	if (!place || !after) return;
	const before = read === undefined ? new Map() : partsOf(read);
	if (!before) return;
	const moved = [...after].filter(([part, sum]) => before.get(part) !== sum);
	if (moved.length === 0) return;
	const folder = vouchedFolder(place.records);
	takeStanding(place.records, folder);
	const file = join(folder, `${place.hypha}.json`);
	try {
		mkdirSync(folder, { recursive: true });
		writeWhole(
			file,
			JSON.stringify({ ...keptAt(file), ...Object.fromEntries(moved) }),
		);
	} catch {
		// Pi's state can't be written here, as inside a fence.
	}
}

/**
 * The said parts of the README at `readmePath`, reading `text`, that
 * are held: a sum is kept of each and it is not the part's. None for
 * a README another account owns, which the node's own account laid,
 * and none for a part no sum is kept of. Each hold is told to `told`
 * once a process, whichever reader finds it first, so a count of what
 * was told is a count of holds; a part left unjudged is none.
 */
export function heldIn(
	readmePath: string,
	text: string,
	told?: HoldTold,
): readonly SaidPart[] {
	const place = placeOf(readmePath);
	if (!place) return [];
	try {
		const stat = lstatSync(readmePath);
		if (!stat.isFile() || stat.uid !== ownUid()) return [];
	} catch {
		// No README to judge.
		return [];
	}
	const folder = vouchedFolder(place.records);
	takeStanding(place.records, folder);
	const kept = keptAt(join(folder, `${place.hypha}.json`));
	const now = partsOf(text);
	if (!kept || !now) return [];
	const held = [...now]
		.filter(([part, sum]) => kept[part] !== undefined && kept[part] !== sum)
		.map(([part]) => part);
	for (const part of held) {
		const key = `${readmePath} ${part} ${now.get(part)}`;
		if (told === undefined || shared.told.has(key)) continue;
		shared.told.add(key);
		told({ hypha: place.hypha, part });
	}
	return held;
}

/**
 * When the sums of the README at `readmePath` were last kept, for a
 * reader that reads a README again only when it changed: a part is
 * vouched a moment after its README is written.
 */
export function vouchedStamp(readmePath: string): string {
	const place = placeOf(readmePath);
	if (!place) return "";
	try {
		const file = join(vouchedFolder(place.records), `${place.hypha}.json`);
		return String(statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? "");
	} catch {
		// The folder above it can't be searched: no sums, no stamp.
		return "";
	}
}
