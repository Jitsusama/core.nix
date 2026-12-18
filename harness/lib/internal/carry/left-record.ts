/**
 * The one record a machine keeps of a session that left it: where
 * the session went, what its landing says it holds, what stayed here
 * that is needed, and whether everything the session needs is
 * elsewhere.
 *
 * A machine whose sessions have all moved was stopped only after a
 * hand compared, session by session, what each left against what
 * landed: on 17 December four of thirty-one moved sessions read whole
 * by their arrival and were short. An arrival's `whole` says the
 * carry's own steps ended, never that what stayed was unneeded, and
 * what a packing left is said in the done file and nowhere a judge of
 * the machine reads it. So as a carry settles, the machine left
 * writes down what both ends say, `<session>.left.json` beside the
 * done file, and says by name everything that keeps the session from
 * being whole elsewhere ({@link LeftRecord.lacks}). Whoever would
 * stop the machine reads `whole` there and compares nothing.
 *
 * `whole` is true only where nothing is in doubt. A landing that
 * said nothing, one that didn't come whole or is older than the
 * carry, a scratch the done file says nothing of, a path that stayed
 * and is needed, a tree the carry left, a branch that stayed, a tree
 * the settle kept, and a settle that didn't end settled each say
 * why, as does a carry no settle of the whole of it is known of. So
 * does a scratch that crossed with nothing holding what its landing
 * laid against what left. One that followed a pass sent ahead is
 * held by a sum: its done file says what it held in all, by files,
 * bytes and the SHA-256 of each path with its size, and its landing
 * says what it counted before it placed a file (scratch-counted.ts);
 * the scratch is whole there where the two are the same, and the
 * record keeps the count. Any other is held by a letting-go of the
 * scratch (settle-scratch.ts): the archive the landing took is this
 * machine's own copy by bytes and sum, and then only an entry that
 * still stays here, holding what that archive doesn't, says why.
 * Where none was asked, only a scratch that held nothing is whole.
 *
 * What it doesn't say: the outs of commands still running as the
 * session left, and files in no tree and no scratch, which no carry
 * reads. The record lies in the hypha's scratch, where a fenced
 * command of the hypha can write: the node that ran the settle keeps
 * what the settle said, and takes no file's word for it.
 */

import { join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { codesShown, cutWhole, oneLine } from "../../mesh/one-line.ts";
import { count, verb } from "../../ui/count.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { CLOCKS_DIFFER_MS } from "./arrival-home.ts";
import type { Handover } from "./handover.ts";
import { type OwnHandover, ownSaid } from "./left-own-handover.ts";
import { countedIn, type Whole, wholeIn } from "./scratch-counted.ts";
import { packedSaidIn, type StayedNamed } from "./scratch-goes.ts";
import type { ArchiveSaid } from "./scratch-held.ts";
import type { PartsSummed } from "./scratch-parts-taken.ts";
import type { SettleLine } from "./settle.ts";
import { unlinked } from "./stage.ts";
import { type TreeLeft, treesLeftIn } from "./trees-left.ts";

/** How many paths, and how many trees, a record names; the rest are counted. */
const MOST_NAMED = 16;

/** The most whys a record gives, and the most of each, in characters. */
const MOST_LACKS = 24;
const WHY_MOST = 400;

/** The most of a record that is read: one is a few kilobytes. */
const RECORD_LIMIT = 256 * 1024;

/**
 * What a landing said of a session's arrival, as it is handed the
 * machine the session left: the machine it landed on, and the word
 * its arrival wrote, as written (arrival-home.ts).
 */
export interface LandingHanded {
	readonly on: string;
	readonly arrival: unknown;
}

/**
 * What a letting-go of the scratch a session left said
 * (settle-scratch.ts), as its record reads it.
 */
export interface ScratchShed {
	/** Why the whole scratch stays, where nothing of it was judged. */
	readonly stays?: string | undefined;
	/** Each entry right in it that was judged alone, and what became of it. */
	readonly entries: readonly {
		readonly path: string;
		readonly did: string;
		readonly why?: string | undefined;
	}[];
	/**
	 * The archive its landing took, where its word rests a letting-go;
	 * the parts it took, as one sum of them, where the scratch went in
	 * parts (scratch-parts-taken.ts).
	 */
	readonly taken?: ArchiveSaid | PartsSummed | undefined;
}

/** How many files a scratch held, and their bytes, as one end says it. */
interface Held {
	readonly files: number;
	readonly bytes: number;
}

/** What stayed on the machine left and is needed, as its record says it. */
export interface StayedHere {
	/** How many paths, those only counted among them. */
	readonly needed: number;
	/** The bytes of those its packing weighed. */
	readonly bytes: number;
	/** How many needed folders its packing couldn't weigh. */
	readonly unweighed: number;
	/** The first of them, by name. */
	readonly named: readonly StayedNamed[];
	/** How many more are only counted. */
	readonly more?: number;
}

/** One session that left a machine, as that machine records it. */
export interface LeftRecord {
	readonly session: string;
	readonly hypha: string;
	/** When this record was written. */
	readonly at: string;
	/** The carry it is of, as its done file names it; absent from an older harness's. */
	readonly carry?: string;
	/** The machine it landed on, where a word of its landing was read. */
	readonly to?: string;
	/** When that arrival ended, by the landing's clock. */
	readonly arrived?: string;
	/**
	 * What the done file says its scratch's archive held, or the
	 * scratch in all where it followed a pass sent ahead.
	 */
	readonly went?: Held;
	/** What its landing says stands of the scratch as it came. */
	readonly landed?: Held;
	/**
	 * What its landing counted a scratch sent ahead to hold, where
	 * that is what its done file says left: its files, their bytes,
	 * and the SHA-256 of each path with its size.
	 */
	readonly counted?: Whole;
	/**
	 * The archive its landing held against the scratch it laid, and
	 * took, where this machine's own copy is that one by bytes and sum;
	 * for a scratch that went in parts, the one sum of the parts it
	 * took, which this machine's own parts came to.
	 */
	readonly taken?: ArchiveSaid | PartsSummed;
	/** What its packing left here that is needed. */
	readonly stayed: StayedHere;
	/** What its landing didn't lay, and is needed. */
	readonly unlaid: StayedHere;
	/** What lies under its scratch's own `handover` that no carry takes. */
	readonly own?: OwnHandover;
	/** How many trees went, and those its carry left here. */
	readonly trees: {
		readonly went: number;
		readonly left: readonly TreeLeft[];
		readonly more?: number;
	};
	/** Whether everything it needs is elsewhere. */
	readonly whole: boolean;
	/** Each thing that keeps it from being whole, by name. */
	readonly lacks: readonly string[];
}

/** The line a settle says of the record it wrote. */
export interface RecordLine {
	readonly kind: "record";
	readonly session: string;
	readonly to?: string;
	readonly whole: boolean;
	/** Why it isn't whole, where it isn't. */
	readonly lacks?: readonly string[];
}

/** What a record is made of. */
export interface Recording {
	/** This machine's own done file of the session. */
	readonly done: Handover;
	/** What its landing said, where a word of it reached this machine. */
	readonly landing?: LandingHanded | undefined;
	/**
	 * Each line the settle of its whole carry said, or nothing where
	 * none is known of.
	 */
	readonly settled?: readonly SettleLine[] | undefined;
	/** What a letting-go of its scratch said, where one was asked. */
	readonly shed?: ScratchShed | undefined;
	/** What lies under its scratch's own `handover`, where it was looked at. */
	readonly own?: OwnHandover | undefined;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
}

/** `text` as a record says it: on one line, its breaks as codes, cut. */
const said = (text: string, most = WHY_MOST): string =>
	codesShown(cutWhole(oneLine(text), most));

/** A count of files and bytes, where `scratch` says both as whole numbers. */
function heldIn(scratch: unknown): Held | undefined {
	if (!isRecord(scratch)) return undefined;
	const { files, bytes } = scratch;
	const whole = (one: unknown): one is number =>
		typeof one === "number" && Number.isSafeInteger(one) && one >= 0;
	return whole(files) && whole(bytes) ? { files, bytes } : undefined;
}

/** What `scratch`, one end's word of a scratch, says stayed and is needed. */
function stayedIn(scratch: unknown): StayedHere {
	const packed = packedSaidIn(scratch);
	const needed = (packed?.stayed ?? []).filter((one) => one.needed);
	const named = needed.slice(0, MOST_NAMED);
	const all = packed?.stayedNeeded ?? 0;
	return {
		needed: all,
		bytes: packed?.stayedNeededBytes ?? 0,
		unweighed: packed?.stayedNeededUnweighed ?? 0,
		named,
		...(all > named.length ? { more: all - named.length } : {}),
	};
}

/** The paths `stayed` names, each with its why, and how many more. */
function namesOf(stayed: StayedHere): string {
	const names = stayed.named.map((one) => `${one.path} (${one.why})`);
	const more = stayed.more === undefined ? [] : [`${stayed.more} more`];
	return [...names, ...more].join(", ");
}

/** What the landing's word comes to: where, when, and why it proves nothing. */
interface Landed {
	readonly to?: string;
	readonly arrived?: string;
	readonly scratch?: unknown;
	readonly lacks: readonly string[];
}

/** The time `stamp` says, in milliseconds, where it says one. */
function timeOf(stamp: unknown): number | undefined {
	const at = typeof stamp === "string" ? Date.parse(stamp) : Number.NaN;
	return Number.isNaN(at) ? undefined : at;
}

/**
 * What `landing` says of `done`'s carry, with why it says nothing
 * of it: no word, a word of another session, one that says the
 * arrival is under way or didn't come whole, and one older than
 * the done file, which an earlier carry's arrival wrote.
 */
function landedOf(done: Handover, landing: LandingHanded | undefined): Landed {
	if (landing === undefined) {
		return { lacks: ["No word of its landing has reached this machine."] };
	}
	const to = said(landing.on, 100);
	const word = landing.arrival;
	if (!isRecord(word) || word.session !== done.session) {
		return {
			to,
			lacks: [`The word ${to} said of a landing names another session.`],
		};
	}
	if (word.whole !== true) {
		const why =
			word.arriving === true
				? "is still under way"
				: `didn't come whole: ${said(typeof word.why === "string" ? word.why : "it said no why")}`;
		return { to, lacks: [`Its arrival on ${to} ${why}`] };
	}
	const [left, came] = [timeOf(done.at), timeOf(word.at)];
	if (left === undefined || came === undefined) {
		const which = left === undefined ? "Its done file" : `Its arrival on ${to}`;
		return {
			to,
			lacks: [
				`${which} says no time it was written, so the landing can't be told from an earlier carry's.`,
			],
		};
	}
	if (came < left - CLOCKS_DIFFER_MS) {
		return {
			to,
			lacks: [
				`The word of its landing on ${to} is older than its carry, so it is an earlier carry's.`,
			],
		};
	}
	return {
		to,
		arrived: new Date(came).toISOString(),
		scratch: word.scratch,
		lacks: [],
	};
}

/** A count of files and their bytes, as a why says it. */
const heldSaid = (held: Held): string =>
	`${count(held.files, "file")}, ${count(held.bytes, "byte")}`;

/**
 * Why a scratch that followed a pass sent ahead isn't known whole
 * where it landed: `ahead` is what its done file says it held in
 * all, and `there` its landing's word of the scratch.
 */
function aheadLacks(ahead: unknown, there: unknown): string[] {
	const left = wholeIn(ahead);
	if (left === undefined) {
		return [
			"Its done file says its scratch followed a pass sent ahead and gives no sum of what it held in all, so nothing holds what landed against it.",
		];
	}
	const came = countedIn(there).counted;
	if (came === undefined) {
		return [
			`Its landing says no count of the scratch that was sent ahead of it, so nothing holds what it placed against the ${heldSaid(left)} that left.`,
		];
	}
	if (came.files !== left.files || came.bytes !== left.bytes) {
		return [
			`Its landing counted ${heldSaid(came)} of its scratch, and ${heldSaid(left)} left here, so its scratch isn't whole there.`,
		];
	}
	return came.sha256 === left.sha256
		? []
		: [
				`Its landing counted the ${heldSaid(left)} that left under another sum, so a path or a size differs there.`,
			];
}

/** The entries a letting-go left here, by name, and how many more. */
function entryLacks(shed: ScratchShed): string[] {
	const stay = shed.entries.filter(
		({ did }) => did !== "let go" && did !== "listed",
	);
	const lacks = stay
		.slice(0, MOST_NAMED)
		.map(
			(one) =>
				`${said(one.path, 200)} of its scratch stays here: ${said(one.why ?? "its letting-go said no why")}`,
		);
	if (stay.length > lacks.length) {
		const more = stay.length - lacks.length;
		lacks.push(
			`${count(more, "more entry", "more entries")} of its scratch ${verb(more, "stays", "stay")} here.`,
		);
	}
	return lacks;
}

/**
 * Why a scratch that crossed isn't known whole where it landed: no
 * letting-go was asked, so no sum holds the two ends together; one
 * kept the scratch whole; or entries of it stay.
 */
function crossedLacks(
	shed: ScratchShed | undefined,
	went: Held | undefined,
	came: Held | undefined,
): string[] {
	if (shed === undefined) {
		const both =
			went === undefined || came === undefined
				? ""
				: ` (${heldSaid(came)} there; ${heldSaid(went)} packed here)`;
		return [
			`No sum holds what its landing laid against what left${both}, so its scratch isn't known whole there.`,
		];
	}
	if (shed.stays !== undefined) {
		return [
			`Its scratch isn't known whole where it landed: ${said(shed.stays)}`,
		];
	}
	if (shed.taken === undefined) {
		return [
			"Its letting-go names no archive and no parts its landing took, so no sum holds what was laid against what left.",
		];
	}
	return entryLacks(shed);
}

/** Why the scratch isn't known whole where it landed, from what both ends say of it. */
function scratchLacks(
	done: Handover,
	landed: Landed,
	stayed: StayedHere,
	unlaid: StayedHere,
	shed: ScratchShed | undefined,
): string[] {
	if (!isRecord(done.scratch)) {
		return ["Its done file says nothing of its hypha's scratch."];
	}
	const lacks: string[] = [];
	if (stayed.needed > 0) {
		const weighed = [
			...(stayed.bytes > 0 ? [`${count(stayed.bytes, "byte")} weighed`] : []),
			...(stayed.unweighed > 0
				? [`${count(stayed.unweighed, "folder")} not weighed`]
				: []),
		];
		lacks.push(
			`${count(stayed.needed, "path")} of its scratch stayed here and ${verb(stayed.needed, "is", "are")} needed${weighed.length > 0 ? ` (${weighed.join(", ")})` : ""}: ${namesOf(stayed)}`,
		);
	}
	if (landed.lacks.length > 0) return lacks;
	const there = landed.scratch;
	if (!isRecord(there) || typeof there.laid !== "boolean") {
		return [...lacks, "Its landing says nothing of its scratch."];
	}
	if (!there.laid) {
		lacks.push("Its landing hasn't laid its scratch.");
	}
	if (unlaid.needed > 0) {
		lacks.push(
			`${count(unlaid.needed, "path")} of its scratch ${verb(unlaid.needed, "wasn't", "weren't")} laid where it landed and ${verb(unlaid.needed, "is", "are")} needed: ${namesOf(unlaid)}`,
		);
	}
	if (done.scratch.ahead !== undefined) {
		return [...lacks, ...aheadLacks(done.scratch.ahead, there)];
	}
	const went = heldIn(done.scratch);
	const nothingWent =
		went?.files === 0 &&
		done.scratch.file === undefined &&
		done.scratch.parts === undefined;
	if (nothingWent) return lacks;
	return [...lacks, ...crossedLacks(shed, went, heldIn(there))];
}

/** Why no settle that is known of says its trees are let go. */
const NO_SETTLE =
	"No settle of its whole carry is known of on this machine, so its trees aren't known let go.";

/** Why its trees aren't all elsewhere: those left, branches that stayed, those a settle kept. */
function treeLacks(recording: Recording, left: LeftRecord["trees"]): string[] {
	const lacks: string[] = [];
	const all = left.left.length + (left.more ?? 0);
	if (all > 0) {
		const names = left.left.map((one) => `${one.path} (${one.why})`);
		const more = left.more === undefined ? [] : [`${left.more} more`];
		lacks.push(
			`Its carry left ${count(all, "tree")} here: ${[...names, ...more].join(", ")}`,
		);
	}
	for (const tree of recording.done.trees) {
		const stayed = tree.others?.stayed;
		if (stayed === undefined) continue;
		lacks.push(
			`Branches of ${said(tree.path, 200)} stayed here: ${said(stayed)}`,
		);
	}
	const { settled } = recording;
	if (settled === undefined) return [...lacks, NO_SETTLE];
	for (const line of settled) {
		if (line.kind === "tree" && line.did === "kept") {
			lacks.push(
				`The tree ${said(line.path, 200)} is kept here: ${said(line.why ?? "its settle said no why")}`,
			);
		}
	}
	const ended = settled.at(-1);
	if (ended?.kind !== "settled") {
		const whys = settled.flatMap((line) =>
			line.kind === "failed" ? [line.why] : [],
		);
		lacks.push(
			`Its carry isn't settled here: ${said(whys.at(-1) ?? "the settle said no end")}`,
		);
	}
	return lacks;
}

/**
 * The record of the session `recording.done` names: what both ends
 * say of its carry, and each thing that keeps it from being whole
 * elsewhere, the first {@link MOST_LACKS} of them and a count of the
 * rest. It is whole only where there is none.
 */
export function recordOf(recording: Recording): LeftRecord {
	const { done, own, shed } = recording;
	const landed = landedOf(done, recording.landing);
	const stayed = stayedIn(done.scratch);
	// The laying's own list: what its done file says the packing left
	// is said under `packed` there, and counted above.
	const there = isRecord(landed.scratch) ? landed.scratch : {};
	const unlaid = stayedIn({ stayed: there.stayed ?? [], more: there.more });
	const treesLeft = treesLeftIn(done);
	const trees = {
		went: done.trees.length,
		left: (treesLeft?.trees ?? []).slice(0, MOST_NAMED),
		...(treesLeft?.more === undefined ? {} : { more: treesLeft.more }),
	};
	const all = [
		...landed.lacks,
		...scratchLacks(done, landed, stayed, unlaid, shed),
		...(own === undefined || own.entries === 0 ? [] : [ownSaid(own)]),
		...treeLacks(recording, trees),
	];
	const lacks = all.slice(0, MOST_LACKS);
	if (all.length > lacks.length) {
		lacks.push(
			`${all.length - lacks.length} more that this record has no room for.`,
		);
	}
	const ahead = isRecord(done.scratch) ? done.scratch.ahead : undefined;
	const went = heldIn(ahead === undefined ? done.scratch : ahead);
	const came = landed.lacks.length === 0 ? heldIn(landed.scratch) : undefined;
	const counted =
		landed.lacks.length === 0 &&
		ahead !== undefined &&
		aheadLacks(ahead, landed.scratch).length === 0
			? countedIn(landed.scratch).counted
			: undefined;
	const taken =
		landed.lacks.length === 0 && shed?.stays === undefined
			? shed?.taken
			: undefined;
	return {
		session: done.session,
		hypha: done.quest,
		at: new Date(recording.now).toISOString(),
		...(typeof done.at === "string" ? { carry: said(done.at, 64) } : {}),
		...(landed.to === undefined ? {} : { to: landed.to }),
		...(landed.arrived === undefined ? {} : { arrived: landed.arrived }),
		...(went === undefined ? {} : { went }),
		...(came === undefined ? {} : { landed: came }),
		...(counted === undefined ? {} : { counted }),
		...(taken === undefined
			? {}
			: {
					taken: {
						...("file" in taken
							? { file: said(taken.file, 200) }
							: { parts: taken.parts }),
						bytes: taken.bytes,
						sha256: said(taken.sha256, 64),
					},
				}),
		stayed,
		unlaid,
		...(own === undefined || own.entries === 0 ? {} : { own }),
		trees,
		whole: all.length === 0,
		lacks,
	};
}

/** The line a settle says of `record`. */
export function recordLine(record: LeftRecord): RecordLine {
	return {
		kind: "record",
		session: record.session,
		...(record.to === undefined ? {} : { to: record.to }),
		whole: record.whole,
		...(record.whole ? {} : { lacks: record.lacks }),
	};
}

/** The file `session`'s record is kept in, beside its done file in `handover`. */
export function leftRecordAt(handover: string, session: string): string {
	return join(handover, `${session}.left.json`);
}

/**
 * Writes `record` beside its session's done file in `handover`, over
 * any before it. Throws, writing nothing, where the handover is a
 * link or lies under one: a fenced command may write there, and
 * would have this written wherever its link led.
 */
export function writeLeftRecord(handover: string, record: LeftRecord): void {
	unlinked(handover);
	writeWhole(
		leftRecordAt(handover, record.session),
		`${JSON.stringify(record, null, 2)}\n`,
	);
}

/** What a record on disk says, as far as whoever would stop the machine reads it. */
export interface LeftSaidWhole {
	readonly whole: boolean;
	readonly to?: string;
	/** When its landing says its arrival ended whole, where it said so. */
	readonly arrived?: string;
	readonly lacks: readonly string[];
}

/**
 * What the record of `session` in `handover` says of the carry whose
 * done file is stamped `carry`: whether it is whole elsewhere, where
 * it landed and what it lacks. Nothing where no record is there, it
 * reads as none, or it is of another carry or session: a record is
 * written over by the next settle and never taken away, so one an
 * earlier carry left says nothing of this one. It is read as a plain
 * file, through no link, and one that says it is whole and names
 * something it lacks is not whole.
 */
export function leftRecordSaid(
	handover: string,
	session: string,
	carry: unknown,
): LeftSaidWhole | undefined {
	let record: unknown;
	try {
		const text = readPlain(leftRecordAt(handover, session), RECORD_LIMIT);
		record = JSON.parse(text ?? "");
	} catch {
		// Not there, or not a record: nothing is said of this carry.
		return undefined;
	}
	if (!isRecord(record) || record.session !== session) return undefined;
	if (typeof carry !== "string" || record.carry !== said(carry, 64)) {
		return undefined;
	}
	if (typeof record.whole !== "boolean") return undefined;
	const lacks = Array.isArray(record.lacks)
		? record.lacks
				.filter((one): one is string => typeof one === "string")
				.slice(0, MOST_LACKS + 1)
				.map((one) => said(one))
		: [];
	return {
		whole: record.whole && lacks.length === 0,
		...(typeof record.to === "string" ? { to: said(record.to, 100) } : {}),
		...(typeof record.arrived === "string" && timeOf(record.arrived)
			? { arrived: said(record.arrived, 40) }
			: {}),
		lacks,
	};
}
