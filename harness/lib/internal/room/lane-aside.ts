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
 * It goes whole only by that note: once {@link QUIET_FOR_MS} have
 * passed since the later of its move and the last time a pass found
 * something standing in it, and the note counts as many days in
 * which a pass of this machine found nothing standing in it, one a
 * calendar day (UTC) at most and none on the day it was moved or
 * stood in. So a machine stopped for a week takes none at its first
 * pass after, when no session could have asked: wall time alone
 * never makes one due. And it goes only where every repository in it
 * holds no work no remote has (`lane-aside-work.ts`); one that does
 * stays aside, said in the list, until something keeps that work
 * first. A folder there with no note that reads,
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
 * On a cloud room a fenced command of the account writes the room's
 * disk whole, this place with it (a run on one showed so on 18
 * December 2026), so the note and the mark are proof against
 * accident, never against a session of that account, which could
 * remove the folder by itself. A folder holding work no remote has
 * stands aside for good until a head keeps that work first.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { laneShaped } from "./lane.ts";
import { type AsideLoose, looseSaid } from "./lane-aside-work.ts";

/** What the note beside a folder set aside is named after it. */
export const NOTE_END = ".note.json";

/** What a file beside a folder set aside is named once its removal begins. */
export const GOES_MARK = ".goes";

/** How long a folder set aside stands quiet before it goes whole. */
export const QUIET_FOR_MS = 7 * 24 * 60 * 60 * 1000;

const DAY_MS = 24 * 60 * 60 * 1000;

const DAY_SHAPE = /^\d{4}-\d{2}-\d{2}$/;

/** The calendar day (UTC) a time falls on. */
const dayOf = (ms: number): string => new Date(ms).toISOString().slice(0, 10);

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
	/** How a living session asks for it back. */
	readonly back: string;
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
	};
}

const noteText = (note: LaneNote): string =>
	`${JSON.stringify(note, null, 2)}\n`;

/** Writes `note` as the note of the folder `name` set aside in `place`, durably. */
const noteKept = (place: string, name: string, note: LaneNote): void =>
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

/** What taking a folder set aside needs of its machine. */
export interface AsideGoing {
	readonly place: string;
	/** Why something stands in a folder, read strictly, or nothing. */
	readonly standsIn: (folder: string) => Promise<string | undefined>;
	/**
	 * What goes unkept with a folder, or why it stays aside: work in a
	 * repository of it that no remote has, or one that couldn't be asked.
	 */
	readonly work: (folder: string) => Promise<AsideLoose | string>;
	/** Writes a line in the Journey of the hypha whose record is given. */
	readonly journal: (record: string, line: string) => boolean;
	/** Removes the one name from the place, leaving a mark beside it while it goes. */
	readonly remove: (place: string, name: string) => void;
	readonly now: () => number;
	readonly quietMs?: number;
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
 * machine still keeps that record. A folder with work in a
 * repository of it that no remote has, or with a repository that
 * couldn't be asked, stays aside. It never throws.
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
		const loose = await going.work(fresh.at);
		if (typeof loose === "string") return kept(loose);
		const { note } = fresh;
		const line = `The folder ${note.stood} on ${note.machine}, which a spawn made for session ${note.session} and this machine's sweep moved aside whole to ${fresh.at} on ${note.movedAt} since ${note.why}, is taken whole now: ${fresh.says}, and nobody asked for it back. ${looseSaid(loose)} Nothing of it is kept.`;
		const record = note.record;
		if (
			record !== undefined &&
			existsSync(join(record, "README.md")) &&
			!going.journal(record, line)
		) {
			return kept("its hypha's Journey didn't take the line that it goes");
		}
		going.remove(place, fresh.name);
		rmSync(noteAt(place, fresh.name), { force: true });
		return {
			went: true,
			came: `gone: ${fresh.says}, and nobody asked for it back`,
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
