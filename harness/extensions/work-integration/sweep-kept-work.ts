/**
 * What the sweep outside every host does with the work kept for
 * sessions that ended, once it is past its days: the refs that hold
 * ended trees' work, the folders moved out of trees set aside, and on
 * a room the trees its arrivals put aside for a session carried back.
 *
 * The rule and the listing are the library's
 * (`lib/core/work/kept-work/`); here they are given this machine's
 * folders, its git and its signs, and what they say is written once
 * in the sweep's log and as lines for the runner's journal, each
 * worded to follow the runner's own name. Each taking has a line of
 * its own, naming the thing whole, its commit where it has one and
 * its size where it has that: once it is gone the line is the only
 * word left of it.
 *
 * A machine takes nothing until a run of it has named a thing that
 * would go. That run names each, the first few in the journal and
 * each in the log, takes none and leaves a mark beside the notes
 * saying when; the run after takes them. A run that finds nothing
 * past its days leaves no mark, however many came before it: the
 * kept work is younger than its days on every machine the rule is
 * first laid on, and a mark made over nothing would let the first
 * real taking follow no listing. Once the mark stands, each run
 * whose reading of living hyphae was whole writes it anew, and a
 * run that finds it older than the week
 * a session counts as living lists again and takes none: a machine
 * off that long reads every hypha as left until its sessions are
 * back, and the run after has them. A mark that can't be written
 * has the next run list again. A repository's refs have a first run
 * of their own (`aside-refs.ts`), so one git couldn't list when the
 * machine's mark was made is still named before any ref in it goes.
 *
 * Each taking is logged as it begins, so a run that dies in one
 * leaves a word of it, and the run begins none once it has spent
 * its minutes.
 *
 * Only the sweeper outside every host runs it, since only that one
 * paces what it removes, and only in a run that had its turn. A
 * failure here fails no run: the sweep before it is whole, nothing
 * went that shouldn't, and a run after this one asks again.
 */

import { lstatSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Exec } from "../../lib/core/exec/index.ts";
import type { SweptAside } from "../../lib/core/work/events.ts";
import {
	ASIDE_CHECKOUTS,
	asideRefsKept,
	noteAsideCheckout,
	notesFromLog,
} from "../../lib/core/work/kept-work/aside-refs.ts";
import {
	type KeptWorkSaid,
	keptWorkGoes,
	type LivingRead,
	type TookKept,
} from "../../lib/core/work/kept-work/goes.ts";
import { movedOutKept } from "../../lib/core/work/kept-work/moved-out.ts";
import { KEPT_OUT } from "../../lib/core/work/set-aside/folders.ts";
import { oneLine, strandedDir } from "../../lib/core/work/stranded.ts";
import { heldLine } from "../../lib/core/work/sweep-held.ts";
import {
	SESSIONLESS_HYPHA_MS,
	SWEEP_NUMBERS,
} from "../../lib/core/work/sweep-numbers.ts";
import { earlierTreesKept } from "../../lib/internal/carry/earlier-kept.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { roomShared } from "../../lib/internal/room/place.ts";
import { unattendedExec } from "../../lib/internal/sandbox/unattended-exec.ts";
import { cutTreeDir } from "../../lib/internal/work-records.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";
import { count } from "../../lib/ui/count.ts";
import { logSweep } from "./sweep.ts";
import { heldFor, heldNow } from "./sweep-held.ts";
import { useSigns } from "./use-signs.ts";

/** What a run is given to judge and take the kept work. */
export interface KeptWorkRun {
	/** Reads which hyphae have a living session on this machine. */
	living: () => Promise<LivingRead> | LivingRead;
	/** The pause a paced run makes before each take. */
	between?: () => Promise<void>;
	/** Why the run should take nothing more now. */
	standsDownFor?: () => string | undefined;
	/** Runs git; unattended and held to the fence's guard by default. */
	exec?: Exec;
	/** The work state folder; this machine's by default. */
	state?: string;
	/** The folder the broker cuts trees in; this machine's by default. */
	trees?: string;
	/**
	 * A room's folder for trees its arrivals put aside; this machine's
	 * where it is a room, and nothing where it is none.
	 */
	returned?: string;
	/** The room's folder of trees, which a tree put aside names its place under. */
	roomTrees?: string;
	/** Writes one line to the sweep's log. */
	log?: (line: Record<string, unknown>) => void;
	/** Now, in milliseconds since the epoch. */
	now?: number;
}

/** A mebibyte, in bytes. */
const MIB = 1024 * 1024;

/**
 * The file, beside the notes, that says when a run last judged the
 * kept work with its reading whole; none until a run of the machine
 * has named a thing that would go.
 */
const LISTED = ".listed";

/** How far ahead of the clock a mark may say and still stand. */
const AHEAD_MS = 60_000;

/** Why a run only lists: none before it named a thing, or none did in over a week. */
type Lists = "first" | "gap";

/**
 * Why the run at `now` only lists, by the mark at `mark`, or nothing
 * where it may take: no mark that says a moment is no run known, and
 * one from over a week ago, or from ahead of the clock, is a gap.
 */
function listsBy(mark: string, now: number): Lists | undefined {
	let at: number;
	try {
		if (!lstatSync(mark).isFile()) return "first";
		at = Number(readFileSync(mark, "utf8").trim());
	} catch {
		// No mark, or one that can't be read: no run is known.
		return "first";
	}
	if (!Number.isFinite(at) || at <= 0) return "first";
	const since = now - at;
	return since > SESSIONLESS_HYPHA_MS || since < -AHEAD_MS ? "gap" : undefined;
}

/** The most things a first run's journal line names; the log names each. */
const LISTED_SAID = 5;

/**
 * Note each checkout in `asides` as one whose repository holds a ref
 * under `refs/pi-aside/`, as a sweep says where the work of the trees
 * it took went, so a later run reads that repository for the ref. A
 * note that can't be written is left out: the sweep's log names the
 * checkout too.
 */
export function noteAsides(
	asides: readonly Pick<SweptAside, "checkout">[],
	state: string = stateDir("work"),
): void {
	for (const { checkout } of asides) {
		// Typed a string, and still looked at: what a provider's
		// module hands a sweep is checked nowhere else.
		if (typeof checkout !== "string") continue;
		try {
			noteAsideCheckout(join(state, ASIDE_CHECKOUTS), checkout);
		} catch {
			// The sweep took the tree all the same, and says where its
			// work went in its own log.
		}
	}
}

/** One taking, as the journal says it. */
function tookLine(took: TookKept, days: number): string {
	const at = took.commit === undefined ? "" : `, at ${took.commit}`;
	const held =
		took.files === undefined || took.bytes === undefined
			? ""
			: `, holding ${count(took.files, "file")} in ${(took.bytes / MIB).toFixed(1)} MiB`;
	return `took the ${took.kind} ${took.name}${at}${held}: it was kept for a session that ended, ${took.days} days ago, which is past the ${days} days such work is kept, and no hypha it was kept for has a living session here`;
}

/** What a run that spent its minutes on kept work stood down at. */
const SPENT = `the ${SWEEP_NUMBERS.keptWorkMinutes} minutes a run gives kept work`;

/** A thing a first run found, as its line names it. */
function listedOne(one: TookKept): string {
	const at = one.commit === undefined ? "" : `, at ${one.commit}`;
	return `the ${one.kind} ${one.name}${at}, kept ${one.days} days`;
}

/** Why the things a run listed were not taken, as its line opens them. */
function listedBecause(lists: Lists | undefined): string {
	if (lists === "first") {
		return "no run here has named kept work that would go, so this one takes none and names what would go";
	}
	if (lists === "gap") {
		return `no run judged kept work here for over ${SWEEP_NUMBERS.sessionlessHyphaDays} days, so this one takes none and names what would go`;
	}
	return "what lies in a repository no run had read is named this run and not taken";
}

/** What stands and what stays, as the journal says it in one line. */
function standsLine(said: KeptWorkSaid, lists: Lists | undefined): string {
	const parts = [
		`${count(said.stands, "piece")} of work kept for ended sessions ${said.stands === 1 ? "stands" : "stand"}, each kept ${said.days} days from its making`,
		`${said.due} past that`,
		`${said.took.length} taken this run`,
	];
	const more = said.keptMore === undefined ? "" : ` and ${said.keptMore} more`;
	if (said.kept.length > 0) {
		parts.push(
			`${said.kept.length + (said.keptMore ?? 0)} past it ${said.kept.length + (said.keptMore ?? 0) === 1 ? "stays" : "stay"} (${said.kept.map((one) => `${one.name}: ${one.why}`).join("; ")}${more})`,
		);
	}
	if (said.listed !== undefined && said.listed.length > 0) {
		const unnamed = said.listed.length - LISTED_SAID + (said.listedMore ?? 0);
		parts.push(
			`${listedBecause(lists)}, each in sweep.log: ${said.listed.slice(0, LISTED_SAID).map(listedOne).join("; ")}${unnamed > 0 ? `; and ${unnamed} more` : ""}`,
			"a run after this one takes them",
		);
	}
	if (said.left !== undefined) {
		parts.push(`${said.left} wait for a run after this one`);
	}
	if (said.stoodDownFor === SPENT) {
		// An end and not a rest, so it says who takes what is left.
		parts.push(`stood down at ${SPENT}`, "a run after this one takes the rest");
	} else if (said.stoodDownFor !== undefined) {
		parts.push(`stood down for ${said.stoodDownFor}`);
	}
	return parts.join("; ");
}

/**
 * List the work kept for ended sessions, take what is past its days
 * and nothing keeps, log it and give the journal's lines: none where
 * nothing stands and nothing went unread.
 */
export async function takeKeptWorkAndLog(run: KeptWorkRun): Promise<string[]> {
	const state = run.state ?? stateDir("work");
	const trees = run.trees ?? cutTreeDir();
	const log = run.log ?? logSweep;
	const notes = join(state, ASIDE_CHECKOUTS);
	const lines: string[] = [];
	// Under the hold on the whole sweep it lists nothing either: the
	// run that lists is the run a taking follows, so a held one would
	// begin the day the rule waits out.
	const held = heldNow(state);
	if (held !== undefined) return [heldLine("kept work", held)];
	const now = run.now ?? Date.now();
	const began = performance.now();
	const late = () =>
		performance.now() - began > SWEEP_NUMBERS.keptWorkMinutes * 60_000
			? SPENT
			: undefined;
	try {
		const fromLog = await notesFromLog(notes, join(state, "sweep.log"));
		const refs = await asideRefsKept(
			notes,
			run.exec ?? unattendedExec(undefined, { fenced: true }),
		);
		const busyAmong = useSigns().busyAmong;
		const folders = movedOutKept({
			dir: strandedDir(trees),
			keptOut: join(dirname(trees), KEPT_OUT),
			busyAmong,
		});
		const room = roomShared();
		const returned = run.returned ?? room?.aside;
		const roomTrees = run.roomTrees ?? room?.trees;
		const earlier =
			returned === undefined
				? []
				: earlierTreesKept({
						aside: returned,
						busyAmong,
						...(roomTrees === undefined ? {} : { trees: roomTrees }),
					});
		const mark = join(notes, LISTED);
		const lists = listsBy(mark, now);
		const said = await keptWorkGoes({
			things: [...refs.things, ...folders, ...earlier],
			living: run.living,
			now,
			...(lists === undefined ? {} : { lists: true }),
			...(run.between ? { between: run.between } : {}),
			// The hold first, so one laid under the run stops its next take.
			standsDownFor: () => heldFor(state) ?? run.standsDownFor?.() ?? late(),
			// Before anything of it goes, so a run that dies in the
			// taking leaves a word of what it was taking.
			taking: (thing) => log({ keptWorkTaking: thing }),
		});
		for (const took of said.took) lines.push(tookLine(took, said.days));
		if (said.stands > 0) lines.push(standsLine(said, lists));
		for (const { checkout, why } of refs.unread) {
			lines.push(
				`couldn't list the refs that hold ended trees' work in ${oneLine(checkout)} (${oneLine(why)}), so none of them is judged; a run after this one asks again`,
			);
		}
		// A first reading of the log that noted no checkout is no line
		// of its own: a sweep that kept nothing writes its one line.
		if (
			said.stands > 0 ||
			refs.unread.length > 0 ||
			refs.dropped.length > 0 ||
			(fromLog ?? 0) > 0
		) {
			log({
				keptWork: said,
				...(refs.unread.length > 0 ? { keptWorkUnread: refs.unread } : {}),
				...(refs.dropped.length > 0
					? { keptWorkNotesDropped: refs.dropped }
					: {}),
				...(fromLog === undefined ? {} : { keptWorkNotedFromLog: fromLog }),
			});
		}
		// Only a run whose reading of living hyphae was whole named what
		// would go: one that wasn't kept every thing that names a hypha
		// unjudged, so it is no run a taking may follow.
		if (said.unread === undefined) {
			refs.named();
		}
		// And of a machine no run has marked, only one that named a
		// thing that would go: the removing path meets real work dry
		// once before it takes any.
		const namedOne = (said.listed?.length ?? 0) > 0;
		// Nor a run a hold was laid under: it marks no run as made.
		const marks = lists !== "first" || namedOne;
		if (said.unread === undefined && marks && heldNow(state) === undefined) {
			try {
				mkdirSync(notes, { recursive: true });
				writeWhole(mark, `${now}\n`);
			} catch (error) {
				const why = oneLine(
					error instanceof Error ? error.message : String(error),
				);
				lines.push(
					`couldn't mark this run of the rule as made (${why}), so a run after this one may list again and take none`,
				);
			}
		}
	} catch (error) {
		const why = oneLine(error instanceof Error ? error.message : String(error));
		log({ keptWorkUnjudged: why });
		lines.push(
			`couldn't judge the work kept for ended sessions (${why}); a run after this one asks again`,
		);
	}
	return lines;
}
