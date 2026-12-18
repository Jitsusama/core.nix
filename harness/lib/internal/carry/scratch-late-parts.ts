/**
 * The parts of a scratch that land after its arrival came on without
 * them: what the arrival says of them, and when they are laid.
 *
 * A scratch past one archive goes in parts (scratch-parts.ts), which
 * the node of the machine a session left sends by a road of its own
 * once the session is started where it goes: the machine it lands on
 * takes a part only under a done file it holds, and a move is held
 * on none of its bytes. So an arrival finds its parts on their way.
 * It waits for none: where any still to lay isn't whole at its name
 * it says they follow, with how many and how large by its done file,
 * and reads none of them ({@link partsArrived}). Where every one
 * stands, as for an arrival asked again, it lays them as before
 * (scratch-parts-laid.ts).
 *
 * Parts that follow are laid by `pi-carry lays`, as an archive that
 * landed late is (scratch-late.ts), once every part still to lay
 * stands whole at its name ({@link partsStand}): the node stages a
 * part beside its name and moves it in only once its sum holds, so
 * one at its name with the bytes its done file says has landed. A
 * laying sums every part before it lays one, so it is asked only
 * then, and until then the record goes on saying they follow: no
 * count of looks or time ends that, since a node goes on sending
 * for as long as its stream moves, and one that gave up is asked
 * again by the next carry.
 *
 * A laying that itself counted, laid and took away every part
 * says so in the record and home, as one sum of them
 * (scratch-parts-taken.ts): the machine the session left holds its
 * own parts against that sum before it lets go of the files it
 * packed them from (settle-scratch-parts.ts).
 *
 * What it doesn't do: lay the parts that have landed while others
 * are on their way, so the landing machine holds every part and
 * then the scratch and one part, never less; tell a part its node
 * gave up on from one still coming, which only that node knows; or
 * look while the session takes no run, as for an archive; or say
 * that sum for parts an arrival asked again laid itself
 * (arrival-lays.ts), or for a laying taken up where an earlier one
 * stopped, so the machine left then keeps the files beside its parts.
 */

import { lstatSync } from "node:fs";
import { join } from "node:path";
import { count } from "../../ui/count.ts";
import { isRecord } from "../record.ts";
import { carryOf } from "./arrival-holds.ts";
import type { Handover } from "./handover.ts";
import { BULK, saidOf } from "./scratch-goes.ts";
import type { ScratchLaid } from "./scratch-laid.ts";
import { type Part, partsFolderOf } from "./scratch-parts.ts";
import { layParts, notBegun, partsLaid } from "./scratch-parts-laid.ts";
import { rememberedFor, stoodIn } from "./scratch-parts-record.ts";
import { type PartsTaken, partsTakenBy } from "./scratch-parts-taken.ts";

const MIB = 1024 * 1024;

/**
 * How much longer `pi-carry lays` is given for each GiB of parts it
 * lays, past what an archive is given: every byte is summed, then
 * written and flushed, on a disk other sessions write to as well.
 */
const PART_LAID_WITHIN_MS = 2 * 60_000;

/** How an arrival's word of parts still on their way begins. */
export const PARTS_AWAITED = "its parts aren't all here yet";

/** Where a session's parts land, and which carry brought them. */
export interface PartsLanding {
	/** The machine the session left. */
	readonly machine: string;
	/** The hypha's scratch here. */
	readonly scratch: string;
	readonly session: string;
	/** The carry's name, as its done file says it, where it says one. */
	readonly carry?: string | undefined;
}

/** The bytes `parts` hold, by their done file. */
export function partsBytes(parts: readonly Part[]): number {
	return parts.reduce((sum, part) => sum + part.bytes, 0);
}

/**
 * Whether every one of `parts` still to lay stands whole where the
 * node brings it for `landing`: a plain file at its name with the
 * bytes its done file says. The parts an earlier laying of the same
 * carry laid and took away are counted as come.
 */
export function partsStand(
	parts: readonly Part[],
	landing: PartsLanding,
): boolean {
	const folder = partsFolderOf(landing.scratch, landing.machine);
	const record = rememberedFor(landing);
	// Parts whose laying can't be remembered are never taken away.
	const kept = typeof record === "string" ? undefined : record;
	const { next } = stoodIn(kept, parts);
	return parts.slice(next).every((part) => {
		try {
			const stood = lstatSync(join(folder, part.file));
			return stood.isFile() && stood.size === part.bytes;
		} catch {
			// Not there yet, or not to be looked at: either way not landed.
			return false;
		}
	});
}

/**
 * Where the parts of the carry `handover` names land in `scratch`
 * for a session that came from the machine `from`, and which carry
 * brought them.
 */
export function landingOf(awaited: {
	readonly from: string;
	readonly scratch: string;
	readonly handover: Handover;
}): PartsLanding {
	return {
		machine: awaited.from,
		scratch: awaited.scratch,
		session: awaited.handover.session,
		carry: carryOf(awaited.handover.at),
	};
}

/** A late laying of parts, and what its arrival's record says of them. */
export interface PartsLate {
	/** Lays them where they landed for `landing`, as {@link partsLaidLate} does. */
	readonly lay: (
		landing: PartsLanding & { readonly now: number },
	) => ScratchLaid;
	/**
	 * What the record says of them once that laying said `laid` and
	 * ended at `when`: how many, and, where the laying itself took
	 * every one, their sum as taken (scratch-parts-taken.ts).
	 */
	readonly said: (
		laid: ScratchLaid,
		when: string,
	) => { scratchParts?: number; scratchPartsTaken?: PartsTaken };
}

/**
 * One late laying of `parts`, the ones a done file names, which
 * keeps what it took itself for its record to say; of no parts, a
 * laying that says nothing of any.
 */
export function partsLate(parts: readonly Part[] | undefined): PartsLate {
	const took: Part[] = [];
	return {
		lay: (landing) => partsLaidLate(parts ?? [], landing, took),
		said: (laid, when) => {
			if (parts === undefined) return {};
			const taken = partsTakenBy(parts, took, laid, when);
			return {
				scratchParts: parts.length,
				...(taken === undefined ? {} : { scratchPartsTaken: taken }),
			};
		},
	};
}

/**
 * Lays `parts`, which landed for `landing` after its arrival came
 * on, from where an earlier laying of the same carry stood; each
 * part this laying itself took away is added to `took`.
 */
export function partsLaidLate(
	parts: readonly Part[],
	landing: PartsLanding & { readonly now: number },
	took: Part[] = [],
): ScratchLaid {
	const { machine, scratch, now } = landing;
	const record = rememberedFor(landing);
	if (typeof record === "string") return notBegun(record);
	const from = partsFolderOf(scratch, machine);
	return layParts({
		parts,
		from,
		scratch,
		now,
		record,
		took: (part) => took.push(part),
	});
}

/** How much longer a laying of `parts` is given than an archive's. */
export function partsLaidWithin(parts: readonly Part[]): number {
	return Math.ceil(partsBytes(parts) / (1024 * MIB)) * PART_LAID_WITHIN_MS;
}

/** What an arrival says of `parts` that are on their way from `machine`. */
function followSaid(parts: readonly Part[], machine: string): ScratchLaid {
	const bytes = partsBytes(parts);
	const size =
		bytes < MIB ? `${bytes} bytes` : `${(bytes / MIB).toFixed(1)} MiB`;
	const why = `${PARTS_AWAITED}, ${parts.length} of them and ${size} by its done file: ${machine}'s node sends them once the session has started here, and \`pi-carry lays\` lays them once all have landed`;
	const stayed = [{ path: `${BULK}/${machine}/`, why }];
	return { laid: false, files: 0, bytes: 0, ...saidOf(stayed) };
}

/**
 * What an arrival says of the parts its done file names, `named` as
 * a done file's parts are read (scratch-parts.ts): laid, where every
 * one still to lay stands ({@link partsStand}); that they follow,
 * where one doesn't, none of them read; and as the laying says it
 * where the list is none a carry writes. Nothing where the done file
 * names no part.
 */
export function partsArrived(
	named: readonly Part[] | string | undefined,
	landing: PartsLanding & { readonly now: number },
): ScratchLaid | undefined {
	if (named === undefined || typeof named === "string") {
		return partsLaid(named, landing);
	}
	return partsStand(named, landing)
		? partsLaid(named, landing)
		: followSaid(named, landing.machine);
}

/**
 * Whether `scratch`, as a record says one, wasn't laid for want of
 * the parts that left `machine`: ones still on their way, or with
 * `any` ones unlaid for whatever their why.
 */
export function lacksParts(
	scratch: unknown,
	machine: string,
	any: boolean,
): boolean {
	if (!isRecord(scratch) || scratch.laid !== false) return false;
	if (!Array.isArray(scratch.stayed)) return false;
	const under = `${BULK}/${machine}/`;
	return scratch.stayed.some(
		(one: unknown) =>
			isRecord(one) &&
			typeof one.path === "string" &&
			one.path.startsWith(under) &&
			typeof one.why === "string" &&
			(any || one.why.startsWith(PARTS_AWAITED)),
	);
}

/**
 * What a run is told where it begins while what its scratch lacked
 * is being laid and isn't held for that: so many `parts`, or an
 * archive where none are said. A scratch of gigabytes is laid over
 * many seconds, and a run that listed it meanwhile found a fraction
 * of its files with nothing to say the rest were on their way; so it
 * is told what is so and where it reads that the laying has ended.
 * It is told what was laid at the next turn's beginning, in the same
 * run where that run goes on, so the sentence names a turn, not a run.
 */
export function layingSaid(session: string, parts?: number): string {
	const many = parts !== undefined && parts !== 1;
	const what =
		parts === undefined ? "The archive" : `The ${count(parts, "part")}`;
	const laid = many ? "they were" : "it was";
	const unlaid = many ? "they weren't" : "it wasn't";
	return `${what} of this session's scratch ${many ? "have" : "has"} landed and ${many ? "are" : "is"} being laid into it now, which this run wasn't held for: until that ends, files there are missing or part written, so take nothing in that scratch as whole yet. Its arrival's record there (arrivals/${session}.json) names a time once it has ended, as \`scratchLate\` where ${laid} laid and \`scratchTried\` where ${unlaid}, and the session is told what was laid as a turn of it next begins after that.`;
}

/**
 * How a late reading's telling names what it read: `parts` parts,
 * where a record says so many, or an archive.
 */
export function lateNamed(parts: unknown): {
	readonly what: string;
	readonly was: string;
	readonly wasnt: string;
	readonly unlaid: string;
} {
	const one = {
		was: "was",
		wasnt: "wasn't",
		unlaid: "wasn't laid to its end",
	};
	if (typeof parts !== "number" || !Number.isSafeInteger(parts) || parts < 1) {
		return { what: "the archive", ...one };
	}
	const what = `the ${count(parts, "part")}`;
	return parts === 1
		? { what, ...one }
		: {
				what,
				was: "were",
				wasnt: "weren't",
				unlaid: "weren't laid to their end",
			};
}
