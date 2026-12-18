/**
 * `pi-carry settle <hypha> --session <id> --landed`, the letting-go
 * of the scratch a carry left (settle-scratch-here.ts), with the
 * record this machine keeps of the session that left it
 * (left-record.ts) written as it ends, and one line said of that
 * record after the letting-go's own.
 *
 * This is the one asking that is handed what the session's landing
 * said, so on a machine left for a worker beside it, it is where
 * the record first holds a landing at all. And it is the one that
 * holds a sum over both ends: where the handed word rests a
 * letting-go (settle-scratch-rests.ts) and no line keeps the
 * scratch whole, the archive the landing took is this machine's own
 * copy by bytes and SHA-256, or the parts it took are this machine's
 * own by the one sum of them, so the scratch that crossed is whole
 * there, and only an entry that stays here says why it isn't.
 *
 * It touches no tree, so what became of the trees is read from what
 * the newest settle of the whole carry kept (left-kept.ts), and
 * where none is kept the record says its trees aren't known let go.
 * What was handed and what was said is kept in turn, for the settle
 * that comes after.
 *
 * No record is written where the letting-go didn't run: asked
 * wrongly, handed nothing, or with no carry of the session here.
 * Whatever becomes of the record, the asking ends with the
 * letting-go's own code.
 */

import { dirname, join } from "node:path";
import { namesHere } from "../machine/machine.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { ownHandover } from "./left-own-handover.ts";
import type { LandingHanded, RecordLine, ScratchShed } from "./left-record.ts";
import { messageOf } from "./message.ts";
import {
	type Carried,
	type CarryAsked,
	carriedHere,
	type RecordedAsked,
	recorded,
} from "./settle-recorded.ts";
import type { LeftLine } from "./settle-scratch.ts";
import {
	type LandedWays,
	landedAnswered,
	waysHere,
} from "./settle-scratch-here.ts";
import { isHanded, restsOn } from "./settle-scratch-rests.ts";
import { answeredOut } from "./shed-ended.ts";

/** One letting-go of a scratch that ran, as its record is asked of it. */
export interface LandedRecording extends CarryAsked {
	/** What the landing's node handed. */
	readonly handed: LandingHanded;
	/** Each line the letting-go said. */
	readonly rows: readonly LeftLine[];
	readonly names?: RecordedAsked["names"];
	readonly now?: number;
}

/** What a letting-go that ran was asked with, and what it said. */
type Ran = Pick<LandedRecording, "hypha" | "session" | "handed" | "rows">;

/**
 * What `rows` say of the scratch of `carried`, and whether `handed`
 * rests a letting-go of it: a line of the scratch itself keeps it
 * whole, and every other is of one entry right in it.
 */
function shedSaid(
	carried: Carried,
	handed: LandingHanded,
	rows: readonly LeftLine[],
): ScratchShed {
	const whole = dirname(dirname(carried.from));
	const rests = restsOn(carried.done, handed, carried.here);
	const kept = rows.find(({ path }) => path === whole);
	const entries = rows.filter(({ path }) => path !== whole);
	if ("why" in rests) return { stays: rests.why, entries };
	if (kept !== undefined) {
		return { stays: kept.why ?? "its letting-go said no why", entries };
	}
	if ("partsTaken" in rests) {
		const { parts, bytes, sha256 } = rests.partsTaken;
		return { entries, taken: { parts, bytes, sha256 } };
	}
	const { file, bytes, sha256 } = rests.taken;
	return { entries, taken: { file, bytes, sha256 } };
}

/**
 * Writes this machine's record of the session whose scratch `asked`
 * let go of, from what was handed and what the letting-go said, and
 * answers the record's line; nothing where this machine's records
 * name no carry of it. Never throws.
 */
export function landedRecord(asked: LandedRecording): RecordLine | undefined {
	const { workspaces, hypha, session, handed } = asked;
	try {
		const carried = carriedHere(asked, asked.names ?? namesHere());
		if (carried === undefined) return undefined;
		const shed = shedSaid(carried, handed, asked.rows);
		return recorded(
			asked,
			carried,
			{
				done: carried.done,
				landing: handed,
				shed,
				settled: carried.kept?.settled,
				own: ownHandover(join(workspaces, hypha)),
				now: asked.now ?? Date.now(),
			},
			{ landed: { handed, shed } },
		);
	} catch (error) {
		return {
			kind: "record",
			session,
			whole: false,
			lacks: [
				`This machine's records of its carry couldn't be read: ${messageOf(error)}`,
			],
		};
	}
}

/**
 * Answers `pi-carry settle … --landed` as {@link landedAnswered}
 * does, by `ways`, and where the letting-go ran, has `record` write
 * the session's record and says its line last. The code is the
 * letting-go's own.
 */
export async function landedRecorded(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	say: (line: object) => void,
	ways: LandedWays,
	record: (ran: Ran) => RecordLine | undefined,
): Promise<number> {
	const rows: LeftLine[] = [];
	const ran: Omit<Ran, "rows">[] = [];
	const code = await landedAnswered(positionals, values, say, {
		read: ways.read,
		shed: async (asking) => {
			const became = await ways.shed({
				...asking,
				say: (line) => {
					// The record is of the scratch's entries; a part is no entry.
					if (line.kind === "scratch") rows.push(line);
					asking.say(line);
				},
			});
			const { hypha, session, handed } = asking;
			if ((became === true || became === "kept") && isHanded(handed)) {
				ran.push({ hypha, session, handed });
			}
			return became;
		},
	});
	const [one] = ran;
	const line = one === undefined ? undefined : record({ ...one, rows });
	if (line !== undefined) say(line);
	return code;
}

/**
 * Answers a settle asked `--landed`, as the process `self`, and exits;
 * nothing where it isn't asked so.
 */
export async function landedAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	landed: boolean | undefined,
	self: number,
): Promise<void> {
	if (landed !== true) return;
	const ways = waysHere(self);
	const workspaces = questWorkspacesRoot();
	await answeredOut((say) =>
		landedRecorded(positionals, values, say, ways, (ran) =>
			landedRecord({ ...ran, workspaces }),
		),
	);
}
