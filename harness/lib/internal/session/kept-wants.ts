/**
 * The file a session's question and its `Blocked:` are kept in, one a
 * session, under this machine's state: its shape, where it lies, and
 * its reading and writing.
 *
 * Here rather than with the workflow that says them
 * (extensions/away-workflow/kept-wants.ts), since a carry reads the
 * file where the session leaves and writes it where the session lands,
 * and neither end is that workflow: a session's kept wants are its
 * machine's, so one carried to another machine would start there with
 * none, or with what an earlier stay there left.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { oneLine as folded } from "../../mesh/one-line.ts";
import { isGone } from "../files/errno.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { scrubSecrets } from "../secrets/secrets.ts";
import { writeWhole } from "../write-whole.ts";
import { firstSinceOf } from "./first-since.ts";
import { partsOf, type WantParts } from "./want-parts.ts";
import { ASKED_CHARS, oneLine, wholeAsk } from "./wants.ts";

/** How long a file nothing wrote to is kept: its session is long gone. */
export const KEPT_FOR_MS = 30 * 24 * 60 * 60 * 1000;

/** The wants kept on disk. */
export type KeptKind = "question" | "blocked";

const KEPT: ReadonlySet<string> = new Set(["question", "blocked"]);

/** Whether `kind` is a want that is kept on disk. */
export function isKept(kind: string): kind is KeptKind {
	return KEPT.has(kind);
}

/** The look a kept question is asked by: what it opens. */
export interface KeptLook {
	readonly kind: string;
	readonly target: string;
}

/** A want as its file holds it while it stands. */
export interface KeptWant {
	readonly kind: KeptKind;
	/** Its one line. */
	readonly said: string;
	/** The whole of what it asks, where that says more. */
	readonly asked?: string;
	/** When it first stood, as an ISO time. */
	readonly since: string;
	/**
	 * When its ask stood before this, as an ISO time earlier than
	 * `since`: the person's words ended it then and it was asked again,
	 * so it began anew at `since` and has waited from here in all.
	 */
	readonly firstSince?: string;
	/** What makes its ask whole, where its reply said any part. */
	readonly parts?: WantParts;
	/**
	 * When a line of its person's came for it, as an ISO time, where
	 * no reply has settled that line yet: only a reply does, so the
	 * mark stands through a run stopped and a start of its session,
	 * and crosses a carry with its want.
	 */
	readonly writtenTo?: string;
	/**
	 * When something of its person's first came for it since it rose:
	 * a line, kept as the mark `writtenTo` leaves, or their key on an
	 * approval of its session's, which leaves no mark. An ask said in
	 * its place after that is a new one (`changedAfterPersonsWord`,
	 * first-since.ts). A time alone, never a word of theirs.
	 */
	readonly heardAt?: string;
	/** When what of theirs it changed after came, where it says so. */
	readonly changedAfterPersonsWord?: string;
	/**
	 * It says only that a reply answered the person unseen, so their
	 * looking at it settles it.
	 */
	readonly answered?: true;
	/**
	 * The look of the session's own that asks it, where one does: the
	 * look's want is the ask, and nothing says the question beside it
	 * while that look stands to be answered.
	 */
	readonly look?: KeptLook;
	/**
	 * Which raising of its want it was last said as (wants.ts), where
	 * its file or its carry says so: said again under it through a
	 * start, it is the ask it was to whatever knows an ask by its
	 * count. Read only by {@link readCounted} and a carry.
	 */
	readonly raised?: number;
}

/**
 * `kept` as something of its person's came for it at `at`: with that
 * time as when theirs first came, unless an earlier one is there. Or
 * nothing, where nothing of theirs comes for it: none stands, it is
 * an answer kept to be read, which asks nothing, or a look asks it,
 * whose row is the look's.
 */
export function cameFor(
	kept: KeptWant | undefined,
	at: Date,
): KeptWant | undefined {
	if (kept === undefined) return undefined;
	if (kept.answered === true || kept.look !== undefined) return undefined;
	return { ...kept, heardAt: kept.heardAt ?? at.toISOString() };
}

/**
 * A question that ended, by its session's own word or by a line of
 * its person's, kept beside what stands so the same ask said again
 * soon after is known for the one that stood, through a park as
 * through a reload.
 */
export interface TakenAsk {
	/** Its one line, as it was kept. */
	readonly said: string;
	/** When it began, as an ISO time. */
	readonly since: string;
	/** When it ended, as an ISO time. */
	readonly at: string;
	/** When its ask stood before `since`, where it did. */
	readonly firstSince?: string;
	/**
	 * Set where a line of its person's ended it, and not its session's
	 * own word: asked again it is raised anew, since by then it has
	 * been off their list, and keeps only when it first stood.
	 */
	readonly by?: "word";
}

/** A taken ask read from a file, or nothing when it isn't one. */
function takenFrom(data: unknown): TakenAsk | undefined {
	if (!isRecord(data)) return undefined;
	const { said, since, at } = data;
	if (typeof said !== "string" || said === "") return undefined;
	if (typeof since !== "string" || typeof at !== "string") return undefined;
	if (Number.isNaN(Date.parse(since)) || Number.isNaN(Date.parse(at))) {
		return undefined;
	}
	const firstSince = firstSinceOf(data.firstSince, since);
	return {
		said,
		since,
		at,
		...(firstSince === undefined ? {} : { firstSince }),
		...(data.by === "word" ? { by: data.by } : {}),
	};
}

/** Where sessions' kept wants are, one file a session. */
export function keptWantsDir(): string {
	return join(stateDir("away-workflow"), "wants");
}

/** The file of `session`'s kept wants; its id is a name, never a path. */
function fileOf(dir: string, session: string): string {
	return join(dir, `${session.replace(/[^A-Za-z0-9._-]/g, "_")}.json`);
}

/** `value` where it reads as a time, as it was written. */
function timeIn(value: unknown): string | undefined {
	const reads = typeof value === "string" && !Number.isNaN(Date.parse(value));
	return reads ? value : undefined;
}

/** A kept want read from a file's entry, or nothing when it isn't one. */
function keptFrom(data: unknown): KeptWant | undefined {
	if (!isRecord(data) || typeof data.kind !== "string") return undefined;
	const { kind, said, asked, since, answered, look } = data;
	if (!isKept(kind)) return undefined;
	if (typeof said !== "string" || typeof since !== "string") return undefined;
	if (Number.isNaN(Date.parse(since))) return undefined;
	// Each is asked again by the reply to a line written to it.
	const firstSince = firstSinceOf(data.firstSince, since);
	// Only a question is put whole: a block says what it is in its line.
	const parts = kind === "question" ? partsOf(data.parts) : undefined;
	// A question and a block each stand through a line written to it.
	const { writtenTo } = data;
	const written =
		typeof writtenTo === "string" && !Number.isNaN(Date.parse(writtenTo));
	const asks = kind === "question";
	const heardAt = asks ? timeIn(data.heardAt) : undefined;
	const changed = asks ? timeIn(data.changedAfterPersonsWord) : undefined;
	return {
		kind,
		said,
		...(typeof asked === "string" ? { asked } : {}),
		since,
		...(firstSince === undefined ? {} : { firstSince }),
		...(parts === undefined ? {} : { parts }),
		...(written ? { writtenTo } : {}),
		...(heardAt === undefined ? {} : { heardAt }),
		...(changed === undefined ? {} : { changedAfterPersonsWord: changed }),
		// Only a question is kept as an answer: a block is never only read.
		...(answered === true && kind === "question" ? { answered } : {}),
		...(kind === "question" ? lookFrom(look) : {}),
		...countFrom(data.raised),
	};
}

/** The count a kept want's entry says it was raised under, where it says one. */
function countFrom(raised: unknown): { raised?: number } {
	const counted = Number.isSafeInteger(raised) && Number(raised) > 0;
	return counted ? { raised: Number(raised) } : {};
}

/** `want` with no count: what it says, apart from which raising said it. */
function uncounted(want: KeptWant): KeptWant {
	const { raised: _count, ...bare } = want;
	return bare;
}

/** The look a kept question's entry names, where it names one whole. */
function lookFrom(data: unknown): { look?: KeptLook } {
	if (!isRecord(data)) return {};
	const { kind, target } = data;
	if (typeof kind !== "string" || typeof target !== "string") return {};
	return { look: { kind, target } };
}

/** The kept wants in a list as a file or a roll's record holds it, one a kind. */
export function keptIn(list: unknown): KeptWant[] {
	if (!Array.isArray(list)) return [];
	const standing = new Map<KeptKind, KeptWant>();
	for (const one of list) {
		const kept = keptFrom(one);
		if (kept) standing.set(kept.kind, kept);
	}
	return [...standing.values()];
}

/**
 * What a session's file says of what stands: its wants, with how
 * many entries its list named, wants or not; or that no file is
 * there, or that one is and nothing of it can be read.
 */
type Kept =
	| {
			readonly wants: KeptWant[];
			readonly named: number;
			readonly taken?: TakenAsk;
			readonly held?: HeldLine;
	  }
	| "absent"
	| "unread";

/** What `session`'s file says stands, or how it says nothing. */
function keptOf(session: string, dir: string): Kept {
	let text: string;
	try {
		text = readFileSync(fileOf(dir, session), "utf8");
	} catch (error) {
		// Nothing at its path is no file; any other failure hides one.
		return isGone(error) ? "absent" : "unread";
	}
	try {
		const read: unknown = JSON.parse(text);
		if (!isRecord(read)) return "unread";
		const named = Array.isArray(read.wants) ? read.wants.length : 0;
		const taken = takenFrom(read.taken);
		const held = heldFrom(read.held);
		return {
			wants: keptIn(read.wants),
			named,
			...(taken ? { taken } : {}),
			...(held ? { held } : {}),
		};
	} catch {
		// Cut short, or never a kept file: nothing is known of what stands.
		return "unread";
	}
}

/**
 * The wants `session`'s file says stand, none where it says none do;
 * nothing where it has no file, or one that can't be read. Each is
 * what it says alone: the count it was raised under is no part of an
 * ask, and is read by {@link readCounted}.
 */
export function readKept(
	session: string,
	dir = keptWantsDir(),
): KeptWant[] | undefined {
	return readCounted(session, dir)?.map(uncounted);
}

/**
 * As {@link readKept}, each want with the count its file says it was
 * last raised under, for whoever says it again under that count.
 */
export function readCounted(
	session: string,
	dir = keptWantsDir(),
): KeptWant[] | undefined {
	const kept = keptOf(session, dir);
	return typeof kept === "string" ? undefined : kept.wants;
}

/**
 * What the running session `session` waits on its person for, for its
 * carry to name: what its file says stands, and none where it has no
 * file, since a session writes one the first time it says a want here,
 * so one without has kept none on this machine and whatever an earlier
 * stay left where it lands is no longer so. Nothing where a file is
 * there and can't be read, or names a list in which nothing reads as
 * a want: one may stand in it, so its carry says nothing of them and
 * what is kept where it lands stays.
 */
export function standingWants(
	session: string,
	dir = keptWantsDir(),
): KeptWant[] | undefined {
	const kept = keptOf(session, dir);
	if (kept === "absent") return [];
	if (kept === "unread") return undefined;
	return kept.wants.length === 0 && kept.named > 0 ? undefined : kept.wants;
}

/**
 * The question `session`'s file says it took back, or none: where it
 * says none, has no file, or can't be read.
 */
export function readTaken(
	session: string,
	dir = keptWantsDir(),
): TakenAsk | undefined {
	const kept = keptOf(session, dir);
	return typeof kept === "string" ? undefined : kept.taken;
}

/**
 * A closing line left to a go a gate asked (away-workflow's
 * go-asked.ts): no want, so nothing lists it or rings for it, and
 * kept so a start after its host ended can say it.
 */
export interface HeldLine {
	/** The line, as a question would say it. */
	readonly said: string;
	/** The reply it closed, as a question's whole ask is kept. */
	readonly asked?: string;
}

/** The line a kept file holds, where it names one whole. */
function heldFrom(data: unknown): HeldLine | undefined {
	if (!isRecord(data)) return undefined;
	const { said, asked } = data;
	if (typeof said !== "string" || said === "") return undefined;
	return { said, ...(typeof asked === "string" ? { asked } : {}) };
}

/** The line `session`'s file holds, or none: as {@link readTaken} reads. */
export function readHeld(
	session: string,
	dir = keptWantsDir(),
): HeldLine | undefined {
	const kept = keptOf(session, dir);
	return typeof kept === "string" ? undefined : kept.held;
}

/**
 * Hold `line` in `session`'s file beside what stands, scrubbed and
 * cut as a question is, or with none hold nothing. Left unwritten
 * where the file can't be read or names wants that read as none,
 * since writing it again would end them.
 */
export function writeHeld(
	session: string,
	line: HeldLine | undefined,
	dir = keptWantsDir(),
): void {
	const kept = keptOf(session, dir);
	if (kept === "unread") return;
	if (kept === "absent") {
		if (line !== undefined) write(session, dir, [], undefined, line);
		return;
	}
	if (kept.wants.length === 0 && kept.named > 0) return;
	if (line === undefined && kept.held === undefined) return;
	write(session, dir, kept.wants, kept.taken, line);
}

/** Write `session`'s file whole. */
function write(
	session: string,
	dir: string,
	wants: readonly KeptWant[],
	taken: TakenAsk | undefined,
	line: HeldLine | undefined,
): void {
	const said = line && scrubSecrets(readable(line.said)).text;
	const asked =
		line?.asked === undefined || said === undefined
			? undefined
			: wholeAsk(scrubSecrets(readable(line.asked)).text, oneLine(said));
	const held = said ? { said, ...(asked ? { asked } : {}) } : undefined;
	const kept = {
		wants,
		...(taken ? { taken } : {}),
		...(held ? { held } : {}),
	};
	writeWhole(fileOf(dir, session), `${JSON.stringify(kept)}\n`, {
		mode: 0o600,
	});
}

/**
 * Write what stands for `session`, and the question it took back
 * where it remembers one, for its owner alone to read. Written with
 * no `taken`, the file says it remembers none. A line it holds
 * ({@link writeHeld}) stays as its file has it.
 */
export function writeKept(
	session: string,
	wants: readonly KeptWant[],
	dir = keptWantsDir(),
	taken?: TakenAsk,
): void {
	write(session, dir, wants, taken, readHeld(session, dir));
}

/**
 * The wants a carry's done file names, as the machine the session lands
 * on keeps them. The file was written on another machine, a cloud room
 * among them, so nothing in it is taken as said: only a question and a
 * block are wants, each line and each ask is read no further than a
 * whole ask's length and held to what a kept file holds, with nothing
 * that redraws a screen and no credential, and a want whose line says
 * nothing is none. When it first stood is spelled afresh as a time,
 * no later than `now` and no earlier than a kept file lies, since a
 * launcher orders what waits by how long it has. Its parts go with
 * it, each held and scrubbed as its line is. The look a question
 * was asked by is left out: whether that look stands where the
 * session lands is not known here, so the question is said there.
 * The count it was raised under goes with it, a whole number or
 * none, so it lands as the raising it was. So do when its person
 * wrote to it and when its ask first stood, each spelled afresh as
 * a time that could be: the line no earlier than the want and no
 * later than `now`, the first start earlier than the want and no
 * earlier than a kept file lies. Left behind until 18 December 2026,
 * an ask its person had answered landed waiting on them again.
 */
export function carriedWants(list: unknown, now = Date.now()): KeptWant[] {
	const carried: KeptWant[] = [];
	for (const want of keptIn(list)) {
		const said = carriedLine(want.said);
		if (said === "") continue;
		const asked =
			want.asked === undefined
				? undefined
				: wholeAsk(scrubSecrets(readable(want.asked)).text, oneLine(said));
		const since = Math.min(
			Math.max(Date.parse(want.since), now - KEPT_FOR_MS),
			now,
		);
		const parts = partsOf(want.parts, (part) =>
			scrubSecrets(part).text.replace(LONE_HALF, " "),
		);
		const began = new Date(since).toISOString();
		const first = Date.parse(want.firstSince ?? "");
		const firstSince = Number.isNaN(first)
			? undefined
			: firstSinceOf(
					new Date(Math.max(first, now - KEPT_FOR_MS)).toISOString(),
					began,
				);
		const wrote = Date.parse(want.writtenTo ?? "");
		const writtenTo = Number.isNaN(wrote)
			? undefined
			: new Date(Math.min(Math.max(wrote, since), now)).toISOString();
		carried.push({
			kind: want.kind,
			said,
			...(asked === undefined ? {} : { asked }),
			since: began,
			...(firstSince === undefined ? {} : { firstSince }),
			...(parts === undefined ? {} : { parts }),
			...(writtenTo === undefined ? {} : { writtenTo }),
			...(want.answered === true ? { answered: want.answered } : {}),
			...countFrom(want.raised),
		});
	}
	return carried;
}

/**
 * As much of a carried text as is read: a session says its line at a
 * listing's length and holds its ask to a whole ask's, so more is
 * nothing one kept, and a credential's pattern walks a longer text
 * again from every start.
 */
const readable = (text: string): string =>
	text.length <= ASKED_CHARS ? text : text.slice(0, ASKED_CHARS);

/**
 * A lone half of a surrogate pair, as a crafted text holds one and a
 * cut through a pair leaves one: no character, so a reader that
 * holds what is kept to whole characters may refuse all of it.
 */
const LONE_HALF = /\p{Cs}/gu;

/**
 * A carried want's line as it is kept here: whole where it is one line
 * no longer than a whole ask, scrubbed, as the session's own file
 * keeps it, so the session knows its own ask again; else folded and
 * cut as a listing shows it.
 */
function carriedLine(said: string): string {
	const line = scrubSecrets(readable(said)).text.replace(LONE_HALF, " ");
	// A mark can be longer than what it stands for, so the bound is
	// held again on what the scrub left.
	const whole =
		said.length <= ASKED_CHARS &&
		line.length <= ASKED_CHARS &&
		folded(line) === line;
	return whole ? line : oneLine(line).replace(LONE_HALF, "");
}
