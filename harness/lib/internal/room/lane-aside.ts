/**
 * An ended session's folder that holds more than a capture keeps,
 * set aside whole with a note, until its quiet days have passed or a
 * living session asks for it back.
 *
 * A capture keeps a session's notes and unpushed work in its hypha's
 * record, never a build (`lane-capture.ts`), so a folder holding more
 * was refused at every pass of the machine's sweep and stood for
 * good: on 18 December 2026 four such folders held over 17 GB on one
 * machine, and one held 20 GB on another. Nothing can keep such a
 * folder but the disk it lies on. So it is moved whole, on that disk,
 * into a place of the sweep's own in the room's work folder, with
 * a note beside it, `<name>.note.json`, written before the move: where
 * it stood, the session it was made for and how its sessions ended,
 * why its capture was refused, when it was moved and since when it is
 * quiet.
 *
 * A folder no record speaks for is set aside here the same way,
 * for lying unwritten seven days (`lane-unrecorded.ts`): its note
 * says so in place of a capture's refusal, names the session its
 * records name or none, and bears `unrecorded`. From there it is
 * kept, counted and taken by this file as any other.
 *
 * It goes whole only by that note: once {@link QUIET_FOR_MS} have
 * passed since the later of its move and the last time a pass found
 * something standing in it, and the note counts as many days in
 * which a pass of this machine found nothing standing in it, one a
 * calendar day (UTC) at most and none on the day it was moved or
 * stood in. So a machine stopped for a week takes none at its first
 * pass after, when no session could have asked: wall time alone
 * never makes one due. And it goes only once the work its
 * repositories hold that no remote has is kept whole in the sweep's
 * place for keeps and read back (`lane-aside-work.ts`): at the first
 * pass that finds the folder with no keep its note names, and again
 * before it goes, each time said in its note and, where this machine
 * keeps its hypha's record, in that hypha's Journey. One whose work
 * can't be kept or read back stays aside, said in the list with why
 * and its bytes. A folder there with no note that reads,
 * or whose note names another folder, never goes by its days.
 * Nothing here reads a folder's own dates, so none goes for its age
 * before it was moved aside and noted.
 *
 * A living session gets it back by the note: asked for by its name,
 * it is moved back whole to where the note says it stood, and the
 * note goes. Whoever asks is the folder's session from then on, so it
 * stays while that session lives (`lanes-pass.ts`).
 *
 * Known wrong: a pass cut short between the move and the line in the
 * hypha's Journey leaves the folder aside with its note and no line;
 * something that stood in the folder between two passes and left is
 * not seen, so its days are not begun again; and a folder whose
 * removal was cut short is finished by the next pass that takes.
 * On a cloud room a session's commands run with no fence at all
 * unless the session is a strict one, so any other session of the
 * account writes the room's disk whole, this place and its keeps
 * with it (a run on one showed so on 18 December 2026): the note and
 * the mark are proof against accident, never against a session of
 * that account, which could remove the folder by itself. The line
 * of a keep is said in the hypha's Journey once, as the keep is
 * made: where the Journey didn't take it, only the note and the line
 * that the folder goes say where the keep lies. The line that a
 * folder goes is written in the Journey before its keep is told, so
 * where the keep can't be told (its folder can't be written) the
 * folder stays and the Journey holds a line saying it went, once a
 * pass, until the keep can be written.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmdirSync,
	rmSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { WRITING, writeWhole } from "../write-whole.ts";
import { laneShaped } from "./lane.ts";
import { KEPT_FOR_MS } from "./lane-aside-keep.ts";
import { type AsideWork, KEEP_NOTE, looseSaid } from "./lane-aside-work.ts";

/** What the note beside a folder set aside is named after it. */
export const NOTE_END = ".note.json";

/** What a file beside a folder set aside is named once its removal begins. */
export const GOES_MARK = ".goes";

/**
 * The note written in a keep as its folder goes: when, the day before
 * which nothing takes the keep, and where this machine kept the
 * record of its hypha. The keep's days are counted from it
 * (`lane-aside-keep-goes.ts`).
 */
export const WENT_NOTE = "went.json";

/** How long a folder set aside stands quiet before it goes whole. */
export const QUIET_FOR_MS = 7 * 24 * 60 * 60 * 1000;

const DAY_MS = 24 * 60 * 60 * 1000;

const DAY_SHAPE = /^\d{4}-\d{2}-\d{2}$/;

/** The calendar day (UTC) a time falls on. */
const dayOf = (ms: number): string => new Date(ms).toISOString().slice(0, 10);

/** What a folder's note says a pass kept of the git work in it. */
export interface NoteKept {
	/** When a pass last kept it, or found none to keep. */
	readonly on: string;
	/** The repositories asked, and those of them work was kept of. */
	readonly repositories: number;
	readonly held: number;
	/**
	 * The folder the keep lies in, the bytes it holds and the day
	 * before which nothing takes it; absent where no repository held
	 * work no remote has.
	 */
	readonly at?: string;
	readonly bytes?: number;
	readonly noneBefore?: string;
}

/** What the note beside a folder set aside says of it. */
export interface LaneNote {
	/** Where it stood, under the room's trees. */
	readonly stood: string;
	readonly machine: string;
	/** The session it was made for, or the first its records name. */
	readonly session: string;
	/** How its sessions' work there ended, in words. */
	readonly whose: string;
	/** Where this machine keeps the record of the hypha its lines are written in. */
	readonly record?: string;
	/** Why its capture was refused. */
	readonly why: string;
	/** When it was moved aside, and since when nothing was found standing in it. */
	readonly movedAt: string;
	readonly quietSince: string;
	/**
	 * The days counted since then in which a pass found nothing
	 * standing in it, and the last day (UTC) counted; none on the day
	 * it was moved or stood in.
	 */
	readonly quietDays?: number;
	readonly countedOn?: string;
	/** The bytes it held as the pass that moved it counted them, and whether it held more. */
	readonly bytes?: number;
	readonly more?: boolean;
	/** What a pass kept of the git work in it; absent until one has. */
	readonly kept?: NoteKept;
	/** How a living session asks for it back. */
	readonly back: string;
	/**
	 * That it was set aside as a folder no record spoke for, unwritten
	 * seven days, and not as an ended session's: `session` is then the
	 * one its records named, or empty where they named none.
	 */
	readonly unrecorded?: true;
	/**
	 * Why such a folder is still to be put back where it stood: the
	 * readings made once it is moved weren't finished, or one of them
	 * said so and it couldn't be. It never goes while its note says so.
	 */
	readonly owed?: string;
}

/** Whose the folder with `note` was, as a line says it after the folder's name. */
export function whoseSaid(note: Pick<LaneNote, "session">): string {
	return note.session === ""
		? "which no record on its machine names a session for"
		: `which a spawn made for session ${note.session}`;
}

/** A folder in the place folders are set aside in, as a pass reads it. */
export interface AsideRow {
	readonly at: string;
	readonly name: string;
	/** Its note, where one that names it reads. */
	readonly note?: LaneNote;
	/**
	 * Whether its quiet days have passed (`due`) or not (`waits`), no
	 * note that names it reads (`unnoted`), or its removal had begun
	 * (`going`).
	 */
	readonly is: "waits" | "due" | "unnoted" | "going";
	/** How it stands, in words for a list. */
	readonly says: string;
	/** What came of it this pass, where something did. */
	readonly came?: string;
}

/** The note's path for the folder `name` set aside in `place`. */
export const noteAt = (place: string, name: string): string =>
	join(place, `${name}${NOTE_END}`);

const text = (value: unknown): value is string => typeof value === "string";

const count = (value: unknown): value is number =>
	typeof value === "number" && Number.isInteger(value) && value >= 0;

/** What a note's `kept` says, or nothing where it isn't whole. */
function keptRead(kept: unknown): NoteKept | undefined {
	if (!isRecord(kept)) return undefined;
	const { on, repositories, held, at, bytes, noneBefore } = kept;
	if (!(text(on) && count(repositories) && count(held))) return undefined;
	const lies = text(at) && count(bytes) && text(noneBefore);
	// Work kept nowhere the note names is no keep: the pass keeps it again.
	if (held > 0 && !lies) return undefined;
	return {
		on,
		repositories,
		held,
		...(lies ? { at, bytes, noneBefore } : {}),
	};
}

/** The note at `path`, or nothing where none that is whole reads there. */
export function noteRead(path: string): LaneNote | undefined {
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(path, "utf8"));
	} catch {
		// None there, or none this reads: no note.
		return undefined;
	}
	if (!isRecord(kept)) return undefined;
	const { stood, machine, session, whose, why, movedAt, quietSince, back } =
		kept;
	const whole =
		[stood, machine, session, whose, why, movedAt, quietSince, back].every(
			text,
		) &&
		text(quietSince) &&
		!Number.isNaN(Date.parse(quietSince));
	if (!whole) return undefined;
	return {
		stood: String(stood),
		machine: String(machine),
		session: String(session),
		whose: String(whose),
		why: String(why),
		movedAt: String(movedAt),
		quietSince: String(quietSince),
		back: String(back),
		...(text(kept.record) ? { record: kept.record } : {}),
		...(typeof kept.bytes === "number" ? { bytes: kept.bytes } : {}),
		...(kept.more === true ? { more: true } : {}),
		...(typeof kept.quietDays === "number" &&
		Number.isInteger(kept.quietDays) &&
		kept.quietDays > 0
			? { quietDays: kept.quietDays }
			: {}),
		...(text(kept.countedOn) && DAY_SHAPE.test(kept.countedOn)
			? { countedOn: kept.countedOn }
			: {}),
		...(keptRead(kept.kept) === undefined ? {} : { kept: keptRead(kept.kept) }),
		...(kept.unrecorded === true ? { unrecorded: true } : {}),
		...(text(kept.owed) ? { owed: kept.owed } : {}),
	};
}

/** How a list says the git work of a folder with `note` stands. */
export function keptSaid(note: LaneNote): string {
	const { kept } = note;
	if (kept === undefined) return "its git work is not kept yet";
	return kept.at === undefined
		? `no repository of the ${kept.repositories} in it held work no remote has on ${kept.on}`
		: `the work ${kept.held} of its ${kept.repositories} repositories held that no remote has is kept at ${kept.at}, ${kept.bytes} bytes`;
}

const noteText = (note: LaneNote): string =>
	`${JSON.stringify(note, null, 2)}\n`;

/** Writes `note` as the note of the folder `name` set aside in `place`, durably. */
export const noteKept = (place: string, name: string, note: LaneNote): void =>
	writeWhole(noteAt(place, name), noteText(note), { durable: true });

/** The folder `name` set aside in `place` as its note has it at `now`, where it lies there. */
const asideNamed = (
	place: string,
	name: string,
	now: number,
	quietMs?: number,
): AsideRow | undefined =>
	asidesRead(place, now, quietMs).find((one) => one.name === name);

/**
 * Moves the folder lying at `from` whole into `place` under `name`,
 * its note written beside it first; answers where both lie, or why
 * it wasn't moved, the folder then lying where it did and no note
 * left.
 */
export function setAside(
	from: string,
	place: string,
	name: string,
	note: LaneNote,
): { readonly at: string; readonly note: string } | { readonly why: string } {
	const at = join(place, name);
	const notePath = noteAt(place, name);
	try {
		mkdirSync(place, { recursive: true });
		if (existsSync(at) || existsSync(`${at}${GOES_MARK}`)) {
			return { why: `something lies already at ${at}, where it is set aside` };
		}
		writeWhole(notePath, noteText(note), { durable: true });
		if (noteRead(notePath) === undefined) {
			throw new Error("its note didn't read back");
		}
		renameSync(from, at);
		return { at, note: notePath };
	} catch (error) {
		rmSync(notePath, { force: true });
		return {
			why: `it couldn't be set aside at ${at} (${oneLine(messageOf(error))})`,
		};
	}
}

/**
 * Moves a folder set aside at `at` back whole to `stood` and takes
 * its note away; answers nothing, or why it stays aside, its note
 * then kept. Nothing lies at its name unless something was made there
 * since, and a rename onto that would hide it.
 */
export function asideUndone(
	at: string,
	notePath: string,
	stood: string,
): string | undefined {
	try {
		if (existsSync(stood)) throw new Error("something lies at its name now");
		renameSync(at, stood);
		rmSync(notePath, { force: true });
		return undefined;
	} catch (error) {
		return `it couldn't be moved back to ${stood} (${oneLine(messageOf(error))}), so it stays whole at ${at} with its note`;
	}
}

/** How many whole days lie between two times. */
const daysOf = (ms: number): number => Math.floor(Math.max(0, ms) / DAY_MS);

/**
 * Every folder of a lane's shape in `place`, as its note has it at
 * `now`: reading only, so nothing is moved, written or removed. It
 * throws where the place stands and can't be listed.
 */
export function asidesRead(
	place: string,
	now: number,
	quietMs: number = QUIET_FOR_MS,
): AsideRow[] {
	let names: string[];
	try {
		names = readdirSync(place);
	} catch (error) {
		// No such folder: nothing was ever set aside here.
		if (isRecord(error) && error.code === "ENOENT") return [];
		throw error;
	}
	const days = daysOf(quietMs);
	return names
		.filter(laneShaped)
		.sort()
		.map((name): AsideRow => {
			const at = join(place, name);
			const note = noteRead(noteAt(place, name));
			if (names.includes(`${name}${GOES_MARK}`)) {
				return {
					at,
					name,
					is: "going",
					says: "its removal was begun by a pass before this one, and cut short",
					...(note === undefined ? {} : { note }),
				};
			}
			if (
				note === undefined ||
				join(dirname(note.stood), name) !== note.stood
			) {
				return {
					at,
					name,
					is: "unnoted",
					says: `no note that names it reads at ${noteAt(place, name)}, so it never goes by its days`,
				};
			}
			const quiet = now - Date.parse(note.quietSince);
			// A day is one the clock passed and a pass counted, both.
			const counted = Math.min(note.quietDays ?? 0, daysOf(quiet));
			const due = quiet >= quietMs && counted >= days;
			return {
				at,
				name,
				note,
				is: due ? "due" : "waits",
				says: `quiet ${counted} of the ${days} days it goes after, since ${note.quietSince}`,
			};
		});
}

/**
 * Begins the quiet days of the folder `row` names again at `now`,
 * since something stands in it; answers why its note couldn't be
 * written, or nothing.
 */
export function quietAgain(
	place: string,
	row: AsideRow,
	now: number,
): string | undefined {
	if (row.note === undefined) return undefined;
	try {
		noteKept(place, row.name, {
			...row.note,
			quietSince: new Date(now).toISOString(),
			quietDays: 0,
			countedOn: dayOf(now),
		});
		return undefined;
	} catch (error) {
		return oneLine(messageOf(error));
	}
}

/**
 * Counts today as a quiet day of the folder `row` names, for a pass
 * that found nothing standing in it: once a calendar day (UTC) at
 * most, and never the day it was moved or stood in. Answers the row
 * as its note then has it, or as it waited with why the day couldn't
 * be counted.
 */
export function quietDayCounted(
	place: string,
	row: AsideRow,
	now: number,
	quietMs: number = QUIET_FOR_MS,
): AsideRow {
	const { note } = row;
	if (note === undefined || row.is === "going") return row;
	const today = dayOf(now);
	const last = note.countedOn ?? dayOf(Date.parse(note.quietSince));
	if (today <= last) return row;
	try {
		const quietDays = (note.quietDays ?? 0) + 1;
		noteKept(place, row.name, { ...note, quietDays, countedOn: today });
		return asideNamed(place, row.name, now, quietMs) ?? row;
	} catch (error) {
		return {
			...row,
			is: "waits",
			says: `${row.says}; today couldn't be counted in its note (${oneLine(messageOf(error))})`,
		};
	}
}

/** What keeping the git work of a folder set aside needs of its machine. */
export interface AsideKeeping {
	readonly place: string;
	/**
	 * Keeps the work the folder's repositories hold that no remote
	 * has, afresh and read back, and answers what goes unkept with the
	 * folder and where the rest is kept; or why it stays aside: a
	 * repository that couldn't be read, kept or read back.
	 */
	readonly work: (
		folder: string,
		note: LaneNote,
	) => Promise<AsideWork | string>;
	/** Writes a line in the Journey of the hypha whose record is given. */
	readonly journal: (record: string, line: string) => boolean;
	readonly now: () => number;
}

/** What taking a folder set aside needs of its machine. */
export interface AsideGoing extends AsideKeeping {
	/** Why something stands in a folder, read strictly, or nothing. */
	readonly standsIn: (folder: string) => Promise<string | undefined>;
	/** Removes the one name from the place, leaving a mark beside it while it goes. */
	readonly remove: (place: string, name: string) => void;
	readonly quietMs?: number;
}

/** How the line of a folder whose git work couldn't be kept opens, in the list and for the pass's count. */
export const UNKEPT_CAME = "kept aside: its git work isn't kept";

/** What came of keeping the git work of a folder set aside. */
export interface AsideKept {
	/** The folder's row as its note has it now, with what came of the keep. */
	readonly row: AsideRow;
	/** What goes unkept with it and where the rest is kept; absent where it couldn't be kept. */
	readonly work?: AsideWork;
	/** That a keep was written now, which its note didn't name before. */
	readonly fresh?: true;
}

/** Whether the hypha whose record lies at `record` is kept on this machine. */
const recordHere = (record: string | undefined): record is string =>
	record !== undefined && existsSync(join(record, "README.md"));

/** The bytes a note says its folder held, for a line that says why it stays. */
const heldSaid = (note: LaneNote): string =>
	note.bytes === undefined
		? "bytes not counted"
		: `${note.more ? "over " : ""}${note.bytes} bytes`;

/**
 * Keeps the git work of the folder `row` names, afresh and read
 * back, and writes what was kept and where in its note; a keep its
 * note didn't name before is said in its hypha's Journey too, where
 * this machine keeps that record. Answers the row as its note then
 * has it, with what goes unkept; or, where the work couldn't be kept
 * or the note written, the row saying why with the folder's bytes,
 * its note as it was. It never throws.
 */
export async function asideKept(
	keeping: AsideKeeping,
	row: AsideRow,
): Promise<AsideKept> {
	const { note } = row;
	if (note === undefined) return { row };
	const stays = (why: string): AsideKept => ({
		row: {
			...row,
			came: `${UNKEPT_CAME}: ${why}; it holds ${heldSaid(note)}`,
		},
	});
	try {
		const work = await keeping.work(row.at, note);
		if (typeof work === "string") return stays(work);
		const { keep } = work;
		const before = note.kept;
		const same =
			before !== undefined &&
			before.at === keep?.at &&
			before.repositories === work.repositories;
		if (same) return { row, work };
		const kept: NoteKept = {
			on: new Date(keeping.now()).toISOString(),
			repositories: work.repositories,
			held: keep?.held ?? 0,
			...(keep === undefined
				? {}
				: { at: keep.at, bytes: keep.bytes, noneBefore: keep.noneBefore }),
		};
		noteKept(keeping.place, row.name, { ...note, kept });
		const now = { ...row, note: { ...note, kept } };
		if (keep === undefined) return { row: now, work };
		const line = `The git work in the folder ${note.stood} on ${note.machine}, ${whoseSaid(note)} and this machine's sweep set aside whole at ${row.at}, is kept whole at ${keep.at} and read back: ${keep.held} of its ${work.repositories} repositories held work no remote has, each one's commits no remote's branch it views holds, of every ref of its own and its stash, as a bundle whose pack git read whole, its uncommitted changes, files never added included, as a patch git read back, and the files a history guard moved aside in it as files, ${keep.bytes} bytes in all. ${join(keep.at, KEEP_NOTE)} names each with how it comes back. Nothing takes the keep before ${keep.noneBefore}.`;
		const said = recordHere(note.record) && keeping.journal(note.record, line);
		return {
			row: {
				...now,
				came: `its git work is kept whole at ${keep.at}, ${keep.bytes} bytes${said ? "" : "; its hypha's Journey didn't take the line that says so"}`,
			},
			work,
			fresh: true,
		};
	} catch (error) {
		return stays(oneLine(messageOf(error)));
	}
}

/** What came of a folder set aside that a pass came to take. */
export interface AsideWent {
	readonly went: boolean;
	readonly came: string;
}

/**
 * Takes the folder `row` names, whose quiet days have passed, or
 * finishes its removal where one had begun; answers what came of it.
 * Its note is read afresh and who stands in it asked first: a note
 * that no longer says its days have passed, or anything standing in
 * it, keeps it, the second beginning its days again. The line that it
 * goes is written in its hypha's Journey before it does, where this
 * machine still keeps that record. The work its repositories hold
 * that no remote has is kept afresh first ({@link asideKept}), and
 * the keep told when its folder went: a folder whose work couldn't
 * be kept, read back or noted stays aside, and one whose keep was
 * written at this very asking, unlike any before, stays a pass
 * more. It never throws.
 */
export async function asideGoes(
	going: AsideGoing,
	row: AsideRow,
): Promise<AsideWent> {
	const { place } = going;
	const kept = (why: string): AsideWent => ({
		went: false,
		came: `kept aside: ${why}`,
	});
	try {
		if (row.is === "going") {
			going.remove(place, row.name);
			rmSync(noteAt(place, row.name), { force: true });
			return {
				went: true,
				came: "gone: its removal, which a pass before this one began, is finished",
			};
		}
		const now = going.now();
		const fresh = asideNamed(place, row.name, now, going.quietMs);
		if (fresh?.note === undefined || fresh.is !== "due") {
			return kept(fresh?.says ?? "it lies there no more");
		}
		if (!lstatSync(fresh.at).isDirectory()) {
			return kept("what lies there is no real folder");
		}
		const stood = await going.standsIn(fresh.at);
		if (stood !== undefined) {
			const unsaid = quietAgain(place, fresh, now);
			return kept(
				unsaid === undefined
					? `${stood}, so its quiet days begin again`
					: `${stood}, and its note couldn't be written to begin its quiet days again (${unsaid})`,
			);
		}
		const { work, row: asked, fresh: named } = await asideKept(going, fresh);
		if (work === undefined) {
			return { went: false, came: asked.came ?? "kept aside" };
		}
		if (named) {
			// The keep its note names was written now, unlike any before:
			// something in the folder moved since, or no pass kept it
			// yet. The line that says where it is kept stands a pass
			// before the folder goes, as at the first keep.
			return {
				went: false,
				came: `${asked.came ?? "its git work is kept whole"}; that keep was written now, unlike any before, so it goes at a pass after this one`,
			};
		}
		const { note } = fresh;
		// Its keep's thirty days begin again as the folder goes.
		const noneBefore = new Date(now + KEPT_FOR_MS).toISOString();
		const keep =
			work.keep === undefined ? undefined : { ...work.keep, noneBefore };
		const told = { ...work, ...(keep === undefined ? {} : { keep }) };
		const line = `The folder ${note.stood} on ${note.machine}, ${whoseSaid(note)} and this machine's sweep moved aside whole to ${fresh.at} on ${note.movedAt} since ${note.why}, is taken whole now: ${fresh.says}, and nobody asked for it back. ${looseSaid(told)} Nothing else of it is kept.`;
		if (recordHere(note.record) && !going.journal(note.record, line)) {
			return kept("its hypha's Journey didn't take the line that it goes");
		}
		if (keep !== undefined) {
			// The keep is told only once the line that its folder goes is
			// taken, and before the folder is removed, so that a removal cut
			// short still has it and a folder that stays has none.
			const went = { folder: fresh.at, went: new Date(now).toISOString() };
			const record = note.record === undefined ? {} : { record: note.record };
			writeWhole(
				join(keep.at, WENT_NOTE),
				`${JSON.stringify({ ...went, noneBefore, ...record }, null, 2)}\n`,
				{ durable: true },
			);
			try {
				// The folder that note was written through, empty now.
				rmdirSync(join(keep.at, WRITING));
			} catch {
				// Something of another write lies in it still: it stays.
			}
		}
		going.remove(place, fresh.name);
		rmSync(noteAt(place, fresh.name), { force: true });
		return {
			went: true,
			came: `gone: ${fresh.says}, and nobody asked for it back${keep === undefined ? "" : `; its git work is kept at ${keep.at}, which nothing takes before ${noneBefore}`}`,
		};
	} catch (error) {
		return kept(oneLine(messageOf(error)));
	}
}

/**
 * Takes away each note, and each mark of a removal, in `place` whose
 * folder lies there no more: one went whole as its pass was cut
 * short, or was moved back before its note was.
 */
export function notesAloneCleared(place: string): void {
	let names: string[];
	try {
		names = readdirSync(place);
	} catch {
		// Nothing to list: no note to clear.
		return;
	}
	for (const end of [NOTE_END, GOES_MARK]) {
		for (const one of names.filter((name) => name.endsWith(end))) {
			if (names.includes(one.slice(0, -end.length))) continue;
			rmSync(join(place, one), { force: true });
		}
	}
}

/** What a session asking for a folder back is asked with. */
export interface GivingBack {
	readonly place: string;
	/** The room's folder of trees. */
	readonly trees: string;
	/** The folder's name, as it stood under the trees. */
	readonly name: string;
	/** The session asking. */
	readonly asker: string;
	/** Why the asker is no living session by the node's word, or nothing where it lives. */
	readonly lives: (session: string) => Promise<string | undefined>;
	/**
	 * Keeps that the session asked, before the folder is moved, so a
	 * pass reads it as the folder's session; a throw gives nothing back.
	 */
	readonly asked?: (session: string) => void;
	/** Writes a line in the Journey of the hypha whose record is given. */
	readonly journal?: (record: string, line: string) => boolean;
}

/**
 * Gives the folder `name` back to where its note says it stood, for
 * a living session that asks; answers where it stands again and its
 * note, or why it wasn't given back, the folder then lying aside as
 * it did. It never throws.
 */
export async function givenBack(
	asked: GivingBack,
): Promise<
	{ readonly back: string; readonly note: LaneNote } | { readonly why: string }
> {
	const { place, trees, name, asker } = asked;
	try {
		if (!laneShaped(name)) {
			return {
				why: `${JSON.stringify(name)} is no name of a session's folder`,
			};
		}
		const at = join(place, name);
		if (existsSync(`${at}${GOES_MARK}`)) {
			return { why: `the removal of ${at} has begun, so it is not whole` };
		}
		if (!existsSync(at)) return { why: `no folder lies set aside at ${at}` };
		const notePath = noteAt(place, name);
		const note = noteRead(notePath);
		if (note === undefined || note.stood !== join(trees, name)) {
			return {
				why: `no note at ${notePath} says it stood at ${join(trees, name)}, so where it goes back isn't known`,
			};
		}
		const dead = await asked.lives(asker);
		if (dead !== undefined) {
			return {
				why: `session ${asker || "(none named)"} is no living session here (${dead}), and only a living session is given a folder back`,
			};
		}
		asked.asked?.(asker);
		const unmoved = asideUndone(at, notePath, note.stood);
		if (unmoved !== undefined) return { why: unmoved };
		if (note.record !== undefined) {
			try {
				asked.journal?.(
					note.record,
					`The folder ${note.stood} on ${note.machine}, which this machine's sweep moved aside whole on ${note.movedAt}, is given back whole to where it stood: session ${asker} asked for it, and it stays while that session lives.`,
				);
			} catch {
				// The folder is back whether or not a Journey says so.
			}
		}
		return { back: note.stood, note };
	} catch (error) {
		return { why: oneLine(messageOf(error)) };
	}
}
