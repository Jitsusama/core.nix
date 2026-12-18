/**
 * A pass ahead of a carry: what of a scratch is sent to the machine
 * its session would land on before any carry is ordered, how both
 * machines name it, and what the machine it leaves keeps of it.
 *
 * A carry packs its scratch as its session leaves and the machine it
 * lands on lays it once it came. On 18 December 2026 five gibibytes
 * took 8 to 61 seconds to pack and 16 to 270 to lay, by how many
 * files held them, with the road between: no move of seconds lays a
 * byte after it is asked. So where a landing is named ahead, the
 * scratch is sent there in passes while its session still runs. Each
 * pass packs only what changed since the last one that landed, in
 * parts as a carry's are (scratch-parts.ts), named by a file of its
 * own in the handover, `<session>.ahead.json`. The landing lays each
 * pass in a folder of the harness's own beside the scratch, and the
 * carry, when it comes, brings only what changed since the pass that
 * stands there.
 *
 * The ahead file has a done file's shape where a node reads it
 * (`session`, `scratch.parts`), so one reader serves both, and says
 * the rest under `ahead`: the pass's number, counted from one; the
 * pass it follows, none where it holds the scratch whole; the
 * machine it is for; and the paths gone since. A pass's parts are
 * named for it, `<session>.ahead.<pass>.<n>.tar`, so none is taken
 * for a part of another pass or of a carry.
 *
 * What a pass sent is kept by each file's size, its two times and
 * its place on the disk ({@link signatureOf}), which a file written
 * again changes whatever a command sets its time to. A pass that
 * never landed is not built on: whoever asks a pass says which
 * stands at the landing, and what later passes sent goes again. A
 * path told gone in a pass that never landed is told again, so the
 * folder at the landing never keeps a file its scratch has lost. A
 * file written while it was packed may lie in its part all the
 * same, so it is kept as one the landing may hold, and told gone
 * once the scratch has lost it.
 *
 * A pass says no sum of the whole: a session's files change under
 * it. The sum that counts is the one a carry's done file says, from
 * its last walk with the session's jobs stopped
 * (scratch-counted.ts), which the arrival counts its folder against.
 *
 * What it doesn't do: hold where machines run two harnesses. The
 * last pass crosses under the name a scratch packed whole does, so
 * an arrival from before passes lays what changed as the scratch
 * and says it laid one; only the landing's word, read as the carry
 * is ordered (arrival-takes.ts's `scratchAhead`), keeps one from
 * being sent there, and a `pi-carry` put back between that word
 * and the arrival is not seen. And a pi started before passes
 * names `bulk/` as staying and needed once parts of a pass or a
 * folder one was laid in lie in its scratch (scratch-bulk.ts). So
 * a node asks passes only where every machine and every running
 * pi holds a harness that knows them, and a harness put back
 * leaves the folders and the state its passes wrote for a hand.
 */

import type { BigIntStats } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../record.ts";
import { type Part, partsFolderOf, partsListed } from "./scratch-parts.ts";

/** The most paths a pass names as gone; past it the pass goes whole. */
export const GONE_MOST = 4096;

/**
 * The most bytes the paths a pass names as gone hold in all: a
 * node reads a done file and an ahead file whole up to 4 MiB, and
 * these lie in one beside its parts.
 */
const GONE_BYTES_MOST = 1024 * 1024;

/** The most bytes of a path a pass names as gone. */
const PATH_MOST = 4096;

/** The highest number a pass bears, as the word that names one holds it. */
export const PASS_MOST = 999_999_999;

/** What a pass's name in the handover ends with, after its session. */
const AHEAD_ENDS = ".ahead.json";

/** A machine's name, as a handover's folder bears it. */
const MACHINE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;

/**
 * What a scratch costs a move that packs and lays it, by the
 * figures of 18 December 2026: seconds a gibibyte, and seconds a
 * file.
 */
const MOVED_AT = { gibibyte: 5.4, file: 0.0015 } as const;

/** The seconds of a move a scratch may cost before a pass is worth asking. */
const WORTH_PAST_SECONDS = 2;

const GIBIBYTE = 1024 ** 3;

/** What a pass says of itself, beside its parts. */
export interface Ahead {
	/** Its number, counted from one for a session and a landing. */
	readonly pass: number;
	/** The number of the pass it follows; 0 where it holds the scratch whole. */
	readonly after: number;
	/** The machine it is sent to. */
	readonly to: string;
	/** The paths gone from the scratch since the pass it follows. */
	readonly gone: readonly string[];
	/**
	 * Set where it holds nothing of the scratch, which then goes
	 * whole with its carry: a pass that names its session's trees
	 * alone, for a scratch that is worth none.
	 */
	readonly bare?: true;
}

/** A pass as its file names it: itself, and its parts in their order. */
export interface AheadSaid extends Ahead {
	readonly parts: readonly Part[];
}

/** The name of the file that names `session`'s pass, in its handover. */
export function aheadFileOf(session: string): string {
	return `${session}${AHEAD_ENDS}`;
}

/** The name of part `n`, counted from one, of `session`'s pass `pass`. */
export function aheadPartOf(session: string, pass: number, n: number): string {
	return `${session}.ahead.${pass}.${n}.tar`;
}

/**
 * The folder the passes `session` sent from `machine` are laid in,
 * under the scratch at `scratch` on the machine it would land on:
 * beside its parts, under the harness's own name there.
 */
export function aheadFolderOf(
	scratch: string,
	machine: string,
	session: string,
): string {
	return join(partsFolderOf(scratch, machine), `${session}.ahead`);
}

/**
 * Whether `name` is a part of one of `session`'s passes, as
 * {@link aheadPartOf} names one, and no other session's.
 */
export function isAheadPartOf(session: string, name: string): boolean {
	const opens = `${session}.ahead.`;
	if (!name.startsWith(opens)) return false;
	return /^[1-9][0-9]*\.[1-9][0-9]*\.tar$/.test(name.slice(opens.length));
}

/**
 * The ahead file's text for `session`'s pass `said` of `quest`'s
 * scratch, with what its trees were named as, `trees`, after all
 * else where they were: whoever cuts trees ahead reads that key,
 * and nothing here does.
 */
export function aheadWritten(
	session: string,
	quest: string,
	said: AheadSaid,
	trees?: unknown,
): string {
	const { parts, ...ahead } = said;
	const file = { session, quest, scratch: { parts }, ahead };
	const named = trees === undefined ? file : { ...file, trees };
	return `${JSON.stringify(named)}\n`;
}

/** Whether `count` is a whole number no less than `least`. */
function isCount(count: unknown, least: number): count is number {
	return (
		typeof count === "number" && Number.isSafeInteger(count) && count >= least
	);
}

/**
 * Whether `path` is one a pass may name as gone: a path of the
 * scratch by slashes, with none first or last, that climbs nowhere.
 */
export function isGonePath(path: unknown): path is string {
	if (typeof path !== "string" || path === "" || path.includes("\u0000")) {
		return false;
	}
	if (Buffer.byteLength(path) > PATH_MOST) return false;
	return path
		.split("/")
		.every((piece) => piece !== "" && piece !== "." && piece !== "..");
}

/**
 * The pass `said` names for `session`, as an ahead file read whole;
 * or why it is none a pass writes, so no part of it is laid.
 */
export function aheadNamedIn(
	said: unknown,
	session: string,
): AheadSaid | string {
	const file = "its ahead file";
	if (!isRecord(said) || said.session !== session) {
		return `${file} is not this session's`;
	}
	const { ahead, scratch } = said;
	if (!isRecord(ahead) || !isRecord(scratch)) {
		return `${file} names no pass as a pass is written`;
	}
	const { pass, after, to, gone } = ahead;
	if (!isCount(pass, 1) || !isCount(after, 0) || after >= pass) {
		return `${file} numbers its pass as no pass is numbered`;
	}
	if (pass > PASS_MOST) return `${file} numbers its pass past any a pass bears`;
	if (typeof to !== "string" || !MACHINE.test(to)) {
		return `${file} names no machine it is for`;
	}
	if (!Array.isArray(gone) || gone.length > GONE_MOST) {
		return `${file} names what is gone in no list a pass writes`;
	}
	if (!gone.every(isGonePath)) {
		return `${file} names as gone a path that is none of a scratch`;
	}
	const named = (n: number) => aheadPartOf(session, pass, n);
	const parts = partsListed(scratch.parts, named, file) ?? [];
	if (typeof parts === "string") return parts;
	if (ahead.bare === undefined) {
		// One that holds the scratch whole empties the folder it is laid in.
		if (after === 0 && parts.length === 0) {
			return `${file} says it holds the scratch whole and names no part of it`;
		}
		return { pass, after, to, gone, parts };
	}
	const nothing = parts.length === 0 && gone.length === 0 && after === 0;
	if (ahead.bare !== true || !nothing) {
		return `${file} says it holds nothing of the scratch as no pass says it`;
	}
	return { pass, after, to, gone, parts, bare: true };
}

/**
 * What tells a file written again from the one a pass sent: its
 * size, when it was last written and last changed, to the
 * nanosecond, and its place on the disk.
 */
export function signatureOf(stat: BigIntStats): string {
	return `${stat.size}.${stat.mtimeNs}.${stat.ctimeNs}.${stat.ino}`;
}

/** What a folder bears where a file bears what tells it written again. */
export const A_FOLDER = "folder";

/**
 * A file or a folder as a walk found it: a file's bytes, what tells
 * it written again, and when it was last written, in seconds, as
 * its part says it.
 */
export interface Standing {
	readonly size: number;
	readonly signature: string;
	readonly modified: number;
}

/**
 * A file or a folder as a pass sent it, and the pass that did; its
 * time is the latest any pass since the last whole one sent it with.
 */
export interface SentFile extends Standing {
	readonly pass: number;
}

/**
 * Whether what a pass sent as `was` stands in the way of `found` at
 * the landing, which lays over no folder, nothing that is no plain
 * file, and no file written later than the one that comes: one of
 * them is a folder and the other none, or its time went back.
 */
function inItsWay(was: SentFile, found: Standing): boolean {
	const folder = (one: Standing) => one.signature === A_FOLDER;
	return folder(was) !== folder(found) || found.modified < was.modified;
}

/** What the machine a session runs on keeps of the passes it sent. */
export interface Sent {
	/** The machine they were sent to. */
	readonly to: string;
	/** The last pass written, landed or not. */
	readonly pass: number;
	/** The last pass that sent the scratch whole, which those after build on. */
	readonly base: number;
	/** The last pass known to have landed whole; 0 where none has. */
	readonly landed: number;
	/**
	 * Each file sent, by its path, as its latest pass sent it; one a
	 * pass left out since bears no signature, so it goes again.
	 */
	readonly files: ReadonlyMap<string, SentFile>;
	/** Each path told gone, with the pass that told it. */
	readonly gone: ReadonlyMap<string, number>;
	/**
	 * Set where the last pass held nothing of the scratch and named
	 * its session's trees alone: none a later pass builds on.
	 */
	readonly bare?: true;
}

/** What a pass is to send. */
export interface Changed {
	/** The number of the pass it follows; 0 where it sends the scratch whole. */
	readonly after: number;
	/** The paths of the files that go in it. */
	readonly goes: ReadonlySet<string>;
	/** The paths it names as gone, sorted. */
	readonly gone: readonly string[];
}

/**
 * What a pass sends of `now`, the files and folders that go as a
 * walk found them, after the passes `sent` remembers: each no pass
 * sent, each written again since, and each a pass sent that isn't
 * known to have landed; and as gone, each path a pass sent that
 * the walk no longer found, each that goes where what was sent
 * would stand in its way, and each a pass not known to have landed
 * named. The scratch whole, following nothing, where no pass is
 * remembered, none has landed since the last that went whole, or
 * more paths are gone than a pass names, by their count or their
 * bytes.
 */
export function changedSince(
	now: ReadonlyMap<string, Standing>,
	sent: Sent | undefined,
): Changed {
	const whole = { after: 0, goes: new Set(now.keys()), gone: [] };
	const stands = sent?.landed ?? 0;
	if (sent === undefined || stands < Math.max(sent.base, 1)) return whole;
	const goes = new Set<string>();
	const gone = new Set<string>();
	for (const [path, found] of now) {
		const was = sent.files.get(path);
		if (
			was === undefined ||
			was.pass > stands ||
			was.signature !== found.signature
		) {
			goes.add(path);
			if (was !== undefined && inItsWay(was, found)) gone.add(path);
		}
	}
	for (const path of sent.files.keys()) if (!now.has(path)) gone.add(path);
	for (const [path, pass] of sent.gone) if (pass > stands) gone.add(path);
	let named = 0;
	for (const path of gone) named += Buffer.byteLength(path);
	if (gone.size > GONE_MOST || named > GONE_BYTES_MOST) return whole;
	return { after: stands, goes, gone: [...gone].sort() };
}

/** The number of the pass that follows those `sent` remembers. */
export function nextPass(sent: Sent | undefined): number {
	return (sent?.pass ?? 0) + 1;
}

/**
 * `sent` once its pass `pass` is known to have landed whole: a
 * number past its last pass is none of its own and changes nothing.
 */
export function landedAt(sent: Sent, pass: number): Sent {
	if (pass > sent.pass || pass <= sent.landed) return sent;
	return { ...sent, landed: pass };
}

/**
 * What is kept once pass `pass` to `to` sent `changed` of `now`,
 * after `sent`: each file that went as the walk found it, but for
 * those in `unsent`, which its packing left out and the next pass
 * sends; each it named gone, with this pass; and of what was kept
 * before, the files that still stand unchanged. A file left out
 * is kept with no signature, whether a pass sent it before or not:
 * its part may hold it as it was being written, so the landing may
 * hold it, and a later pass names it gone once the walk no longer
 * finds it. A pass that sent the scratch whole keeps nothing from
 * before, and is the one later passes build on.
 */
export function sentAfter(
	sent: Sent | undefined,
	now: ReadonlyMap<string, Standing>,
	changed: Changed,
	{ to, pass }: Pick<Ahead, "to" | "pass">,
	unsent: ReadonlySet<string> = new Set(),
): Sent {
	const before = changed.after === 0 ? undefined : sent;
	const files = new Map<string, SentFile>();
	for (const [path, found] of now) {
		const was = before?.files.get(path);
		if (!changed.goes.has(path)) {
			if (was !== undefined) files.set(path, was);
		} else if (!unsent.has(path)) {
			const modified = Math.max(found.modified, was?.modified ?? 0);
			files.set(path, { ...found, modified, pass });
		} else if (was !== undefined) {
			// The landing may hold it as an earlier pass sent it.
			files.set(path, { ...was, signature: "" });
		} else if (found.signature !== A_FOLDER) {
			// The landing may hold it as this pass's part does.
			files.set(path, { ...found, signature: "", pass });
		}
	}
	const gone = new Map(changed.gone.map((path) => [path, pass]));
	const base = before?.base ?? pass;
	return { to, pass, base, landed: before?.landed ?? 0, files, gone };
}

/** `sent` as the text its record holds. */
export function sentWritten(sent: Sent): string {
	const files = [...sent.files].map(([path, one]) => [
		path,
		one.size,
		one.signature,
		one.pass,
		one.modified,
	]);
	const { to, pass, base, landed } = sent;
	const gone = [...sent.gone];
	const bare = sent.bare ? { bare: true } : {};
	const kept = { to, pass, base, landed, files, gone, ...bare };
	return `${JSON.stringify(kept)}\n`;
}

/**
 * What the record `text` remembers of the passes sent to `to`;
 * nothing where none was written, it is of another machine, or it
 * can't be read as one, so the next pass sends the scratch whole.
 */
export function sentRead(
	text: string | undefined,
	to: string,
): Sent | undefined {
	if (text === undefined) return undefined;
	let read: unknown;
	try {
		read = JSON.parse(text);
	} catch {
		// No record a pass wrote: nothing is remembered.
		return undefined;
	}
	if (!isRecord(read) || read.to !== to) return undefined;
	const { pass: last, base, landed } = read;
	if (!isCount(last, 1) || !isCount(base, 1) || !isCount(landed, 0)) {
		return undefined;
	}
	if (base > last || landed > last) return undefined;
	if (!Array.isArray(read.files) || !Array.isArray(read.gone)) return undefined;
	const files = new Map<string, SentFile>();
	for (const one of read.files) {
		if (!Array.isArray(one)) return undefined;
		const [path, size, signature, pass, modified] = one;
		if (typeof path !== "string" || typeof signature !== "string") {
			return undefined;
		}
		if (!isCount(size, 0) || !isCount(pass, 1)) return undefined;
		if (!isCount(modified, 0)) return undefined;
		files.set(path, { size, signature, pass, modified });
	}
	const gone = new Map<string, number>();
	for (const one of read.gone) {
		if (!Array.isArray(one)) return undefined;
		const [path, pass] = one;
		if (typeof path !== "string" || !isCount(pass, 1)) return undefined;
		gone.set(path, pass);
	}
	const kept = { to, pass: last, base, landed, files, gone };
	return read.bare === true ? { ...kept, bare: true } : kept;
}

/**
 * Whether a scratch of `files` files holding `bytes` is worth a
 * pass: packing and laying it at the move would cost that move more
 * than two seconds, by the figures above. One under that goes with
 * its carry as it always has.
 */
export function worthAhead(files: number, bytes: number): boolean {
	const seconds =
		(bytes / GIBIBYTE) * MOVED_AT.gibibyte + files * MOVED_AT.file;
	return seconds > WORTH_PAST_SECONDS;
}
