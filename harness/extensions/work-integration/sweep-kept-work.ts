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
 * A machine's first run of it takes nothing. It names each thing
 * that would go, the first few in the journal and each in the log,
 * and leaves a mark beside the notes; the run after takes them. A
 * mark that can't be written has the next run list again.
 *
 * Only the sweeper outside every host runs it, since only that one
 * paces what it removes, and only in a run that had its turn. A
 * failure here fails no run: the sweep before it is whole, nothing
 * went that shouldn't, and a run after this one asks again.
 */

import { lstatSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Exec } from "../../lib/core/exec/index.ts";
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
import { earlierTreesKept } from "../../lib/internal/carry/earlier-kept.ts";
import { roomShared, stateDir } from "../../lib/internal/paths.ts";
import { unattendedExec } from "../../lib/internal/sandbox/unattended-exec.ts";
import { cutTreeDir } from "../../lib/internal/work-records.ts";
import { count } from "../../lib/ui/count.ts";
import { logSweep } from "./sweep.ts";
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
	/** Writes one line to the sweep's log. */
	log?: (line: Record<string, unknown>) => void;
	/** Now, in milliseconds since the epoch. */
	now?: number;
}

/** A mebibyte, in bytes. */
const MIB = 1024 * 1024;

/** The file, beside the notes, whose standing says this machine's first run was made. */
const LISTED = ".listed";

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
	asides: readonly { checkout?: unknown }[],
	state: string = stateDir("work"),
): void {
	for (const { checkout } of asides) {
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

/** A thing a first run found, as its line names it. */
function listedOne(one: TookKept): string {
	const at = one.commit === undefined ? "" : `, at ${one.commit}`;
	return `the ${one.kind} ${one.name}${at}, kept ${one.days} days`;
}

/** What stands and what stays, as the journal says it in one line. */
function standsLine(said: KeptWorkSaid): string {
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
			`this machine's first run of the rule takes none and names what would go, each in sweep.log: ${said.listed.slice(0, LISTED_SAID).map(listedOne).join("; ")}${unnamed > 0 ? `; and ${unnamed} more` : ""}`,
			"a run after this one takes them",
		);
	}
	if (said.left !== undefined) {
		parts.push(`${said.left} wait for a run after this one`);
	}
	if (said.stoodDownFor !== undefined) {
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
		const returned = run.returned ?? roomShared()?.aside;
		const earlier =
			returned === undefined
				? []
				: earlierTreesKept({ aside: returned, busyAmong });
		const mark = join(notes, LISTED);
		const first = lstatSync(mark, { throwIfNoEntry: false })?.isFile() !== true;
		const said = await keptWorkGoes({
			things: [...refs.things, ...folders, ...earlier],
			living: run.living,
			...(first ? { lists: true } : {}),
			...(run.now === undefined ? {} : { now: run.now }),
			...(run.between ? { between: run.between } : {}),
			...(run.standsDownFor ? { standsDownFor: run.standsDownFor } : {}),
		});
		for (const took of said.took) lines.push(tookLine(took, said.days));
		if (said.stands > 0) lines.push(standsLine(said));
		for (const { checkout, why } of refs.unread) {
			lines.push(
				`couldn't list the refs that hold ended trees' work in ${oneLine(checkout)} (${oneLine(why)}), so none of them is judged; a run after this one asks again`,
			);
		}
		if (said.stands > 0 || refs.unread.length > 0 || fromLog !== undefined) {
			log({
				keptWork: said,
				...(refs.unread.length > 0 ? { keptWorkUnread: refs.unread } : {}),
				...(fromLog === undefined ? {} : { keptWorkNotedFromLog: fromLog }),
			});
		}
		if (first) {
			try {
				mkdirSync(notes, { recursive: true });
				writeFileSync(mark, "", { flag: "wx" });
			} catch (error) {
				const why = oneLine(
					error instanceof Error ? error.message : String(error),
				);
				lines.push(
					`couldn't mark this machine's first run of the rule as made (${why}), so the run after this one lists again and takes none`,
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
