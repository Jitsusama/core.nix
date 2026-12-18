/**
 * `pi-carry trees-ahead <hypha> --session <id> --from <machine>
 * [--dropped]`: cuts the trees a session's ahead file names on the
 * machine it will land on, before any carry of it is ordered
 * (trees-ahead-cut.ts), and takes away those cut for it that the
 * file names no more. With `--dropped` the landing is not taken,
 * so the file isn't read and every tree cut for the session from
 * that machine is taken away: the launcher runs this form before
 * the pass that drops the landing, while its file still stands.
 *
 * It is a form of its own, apart from the pass that lays a
 * session's scratch ahead, because the two run under different
 * hands on a cloud machine. A pass is laid in the session's fence,
 * which may write the hypha's scratch and nothing else, so it can
 * cut no tree: a tree is a worktree of a checkout the fence guards.
 * The machine's launcher therefore runs this form beside the pass,
 * outside that fence, handing it the pass's three names and nothing
 * else of the fenced side. So everything it acts on beyond those
 * names is a claim: it reads the ahead file's `trees` key alone,
 * from a file held to {@link AHEAD_FILE_BYTES}, through the checks
 * an arrival makes of a done file's trees (trees-ahead.ts), and
 * what a tree names is cut detached at a commit the guarded
 * checkout holds or a remote of it gives, with no branch made.
 *
 * Where no file stands, or it names no trees, every tree cut ahead
 * for the session from that machine is taken away: a pass that was
 * dropped leaves no file. A file that stands and can't be read, or
 * is no JSON, as one cut short at the bound is, says neither: the
 * ask is answered as failed and what stands cut ahead stays.
 *
 * The pass calls {@link treesCutBeside} itself once it is laid
 * (scratch-ahead-asked.ts). On a person's own machine, where a
 * pass is laid unfenced, that cuts the trees; in a fence it cuts
 * none, and says those the launcher's run cut before it as
 * standing.
 *
 * It says one JSON line and exits 0 whatever came of each tree,
 * since a tree left is made by its arrival as it always was; it
 * exits 1 only where the cut itself stopped. The line says back
 * what the asker named, a path among it, and the start of what git
 * said of a failure: whoever reads it reads a fenced session's
 * words.
 */

import { homedir } from "node:os";
import { join } from "node:path";
import { type Exec, spawnExec, withCallSignal } from "../../core/exec/index.ts";
import { readPlainSaying } from "../../core/work/plain-file.ts";
import { isMachineName, thisMachine } from "../machine/machine.ts";
import { stateDir } from "../paths.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { cutTreeDir } from "../work-records.ts";
import { handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { messageOf } from "./message.ts";
import { treesAheadIn } from "./trees-ahead.ts";
import {
	type AheadLine,
	type CuttingAhead,
	treesCutAhead,
	unwritable,
} from "./trees-ahead-cut.ts";
import { noProgramOfTheirs } from "./trees-ahead-git.ts";
import {
	AHEAD_STAND_MOST,
	aheadAgedOut,
	aheadStanding,
} from "./trees-ahead-kept.ts";

/** The most of an ahead file that is read, as the pass that writes it reads it. */
const AHEAD_FILE_BYTES = 4 * 1024 * 1024;

/** How many different reasons a line says trees were left or kept for. */
const WHYS_SAID = 3;

/** A session's id, or a hypha's, as a file's name may hold it. */
const PLAIN = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** How to ask it, said where it was asked wrongly. */
const ASK_HOW =
	"Say whose trees are cut ahead: pi-carry trees-ahead <hypha> --session <id> --from <machine> [--dropped].";

/** The words of an ask that are set or not: `--dropped`, and `--whole`, which it never takes. */
interface TreesAheadMarks {
	readonly whole?: boolean | undefined;
	readonly dropped?: boolean | undefined;
}

/** Where an ask is answered: this machine's folders, its name and its clock. */
export interface TreesAheadAt {
	readonly exec: Exec;
	readonly home: string;
	/** Where the work tool cuts trees. */
	readonly trees: string;
	/** The folder quests' scratches lie in here. */
	readonly workspaces: string;
	/** The folder, in this machine's state, what was cut is written down in. */
	readonly records: string;
	/** This machine's name. */
	readonly machine: string;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** The disk a folder lies on; as the system reads it, unless a test says. */
	readonly disk?: CuttingAhead["disk"];
}

/** Whose trees: the hypha, the session and the machine it runs on. */
export interface TreesAheadOf {
	readonly quest: string;
	readonly session: string;
	readonly from: string;
	/** What its ahead file says under `trees`; left out, none are named. */
	readonly trees?: unknown;
}

/** What came of a session's trees named ahead, as one line says it. */
export interface TreesAheadSaid {
	/** How many were cut by this ask. */
	readonly cut: number;
	/** How many stood cut ahead already. */
	readonly stands: number;
	/** How many are left to their arrival. */
	readonly left: number;
	/** How many, named no more, were taken away. */
	readonly taken: number;
	/** How many, named no more, stay all the same. */
	readonly kept: number;
	/** The bytes of the files those cut by this ask were cut with. */
	readonly bytes: number;
	/** Why trees were left or kept, each reason once, the first few. */
	readonly why?: readonly string[];
	/** How many trees of other sessions, named by no pass for a day, were taken away. */
	readonly aged?: number;
}

/**
 * Where what was cut for `of`'s session is written down. The hypha
 * is in its place because whoever asks is held to a hypha's scratch
 * and to nothing else: an ask that names another hypha's session
 * then reads a record of its own, and takes away no tree that
 * session's own passes cut.
 */
export const cutAheadRecord = (
	records: string,
	of: Pick<TreesAheadOf, "quest" | "session" | "from">,
): string => join(records, of.from, of.quest, `${of.session}.json`);

/** `lines` counted, with the reasons trees were left or kept. */
export function treesAheadCounted(lines: readonly AheadLine[]): TreesAheadSaid {
	const count = (did: AheadLine["did"]) =>
		lines.filter((line) => line.did === did).length;
	const whys = [
		...new Set(lines.flatMap((line) => ("why" in line ? [line.why] : []))),
	];
	return {
		cut: count("cut"),
		stands: count("stands"),
		left: count("left"),
		taken: count("taken"),
		kept: count("kept"),
		bytes: lines.reduce(
			(sum, line) => sum + (line.did === "cut" ? line.bytes : 0),
			0,
		),
		...(whys.length === 0 ? {} : { why: whys.slice(0, WHYS_SAID) }),
	};
}

/**
 * Cuts the trees `of` names on this machine and takes away those
 * cut for its session that it names no more; answers what came of
 * them, counted. What `of.trees` says is read as a claim.
 */
export async function treesCutFor(
	of: TreesAheadOf,
	at: TreesAheadAt,
): Promise<TreesAheadSaid> {
	const record = cutAheadRecord(at.records, of);
	// Every git of it, so no program a repository names is started.
	const { exec, kept } = noProgramOfTheirs(at.exec);
	// First, so what no pass names any more makes room for what one does;
	// and never in a fence, which can take no tree away.
	const aged =
		unwritable(at.trees) === undefined
			? await aheadAgedOut({ ...at, exec }, record)
			: 0;
	const lines = await treesCutAhead(treesAheadIn({ trees: of.trees }), {
		exec,
		home: at.home,
		trees: at.trees,
		handover: handoverOf(at.workspaces, of.quest, of.from),
		from: of.from,
		session: of.session,
		record,
		now: at.now,
		more: AHEAD_STAND_MOST - aheadStanding(at.records, at.home),
		...(at.disk === undefined ? {} : { disk: at.disk }),
	});
	const counted = treesAheadCounted(lines);
	// Only where a tree was left or kept: the look for a checkout reads
	// folders beside a tree's place, and a git kept from one of those
	// left nothing uncut.
	const refused = counted.left + counted.kept > 0 ? kept() : undefined;
	return {
		...counted,
		// First, since a git kept from running is why the rest came to be said.
		...(refused === undefined
			? {}
			: { why: [refused, ...(counted.why ?? [])].slice(0, WHYS_SAID) }),
		...(aged === 0 ? {} : { aged }),
	};
}

/**
 * What the ahead file of `of`'s session says under `trees`: nothing
 * where no file stands or it names none, which takes its trees
 * away. Throws where a file stands that says neither, so nothing
 * is taken away on a file that couldn't be read.
 */
function namedInFile(of: TreesAheadOf, at: TreesAheadAt): unknown {
	const file = join(
		handoverOf(at.workspaces, of.quest, of.from),
		`${of.session}.ahead.json`,
	);
	const found = readPlainSaying(file, AHEAD_FILE_BYTES);
	if (found.kind === "none") return undefined;
	if (found.kind !== "plain") {
		throw new Error(
			`its ahead file ${found.kind === "other" ? "is no plain file" : `couldn't be read (${found.code})`}, so what stands cut ahead stays as it is`,
		);
	}
	let read: unknown;
	try {
		read = JSON.parse(found.text);
	} catch {
		throw new Error(
			"its ahead file is no JSON, or is past the size one is read to, so what stands cut ahead stays as it is",
		);
	}
	return typeof read === "object" && read !== null && "trees" in read
		? read.trees
		: undefined;
}

/**
 * What `pi-carry trees-ahead`, asked `positionals`, `values` and
 * `marks`, says through `say` and exits with. Asked `--dropped`,
 * it reads no ahead file and takes away every tree cut for the
 * session, which its line says with `dropped`.
 */
export async function treesAheadAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	at: TreesAheadAt,
	say: (line: object) => void,
	marks: TreesAheadMarks = {},
): Promise<number> {
	const [, quest, ...more] = positionals;
	const { session, from, ...others } = values;
	const extra =
		more.length > 0 || Object.values(others).some((word) => word !== undefined);
	if (
		extra ||
		marks.whole === true ||
		quest === undefined ||
		!PLAIN.test(quest) ||
		session === undefined ||
		!PLAIN.test(session) ||
		!isMachineName(from)
	) {
		say({ kind: "failed", why: ASK_HOW });
		return ASKED_WRONGLY;
	}
	if (from === at.machine) {
		say({
			kind: "failed",
			why: `${session} runs on ${from}, this machine, where its trees stand already.`,
		});
		return ASKED_WRONGLY;
	}
	const of = { quest, session, from };
	const dropped = marks.dropped === true;
	try {
		const trees = await treesCutFor(
			dropped ? of : { ...of, trees: namedInFile(of, at) },
			at,
		);
		say({
			kind: "trees-ahead",
			session,
			from,
			...(dropped ? { dropped } : {}),
			...trees,
		});
		return 0;
	} catch (error) {
		say({
			kind: "failed",
			why: `The trees named ahead for ${session} weren't all cut or taken away: ${messageOf(error)}`,
		});
		return 1;
	}
}

/** This machine, as an ask run on it is answered: its gits say what they say in English. */
const here = (): TreesAheadAt => ({
	exec: spawnExec({ env: { LC_ALL: "C" } }),
	home: homedir(),
	trees: cutTreeDir(),
	workspaces: questWorkspacesRoot(),
	records: stateDir("carry-ahead-trees"),
	machine: thisMachine(),
	now: Date.now(),
});

/**
 * How long an ask has before its gits are stopped, in milliseconds.
 * A machine's launcher runs it before the pass that lays a scratch
 * ahead and waits for it, and any run with that pass's words reaches
 * it, so a cut that hung would hold the pass and the move behind it.
 */
const ASK_WITHIN_MS = 120_000;

/**
 * Cuts the trees `of` names on this machine for the pass that was
 * just laid here, or takes away those cut for its session where
 * `of` names none, as {@link treesCutFor} does, its gits stopped
 * {@link ASK_WITHIN_MS} in. Throws where `of`'s session runs on
 * this machine, whose trees stand already.
 */
export async function treesCutBeside(
	of: TreesAheadOf,
	at: TreesAheadAt = here(),
): Promise<TreesAheadSaid> {
	if (of.from === at.machine) {
		throw new Error(
			`${of.session} runs on ${of.from}, this machine, where its trees stand already`,
		);
	}
	return withCallSignal(AbortSignal.timeout(ASK_WITHIN_MS), () =>
		treesCutFor(of, at),
	);
}

/**
 * Answers `trees-ahead` and exits, where `positionals` ask it; else
 * nothing. Its gits are stopped {@link ASK_WITHIN_MS} in, and each
 * tree not cut by then is said left to its arrival. `marks` are the
 * ask's `--whole` and `--dropped`.
 */
export async function treesAheadAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	marks: TreesAheadMarks = {},
): Promise<void> {
	if (positionals[0] !== "trees-ahead") return;
	// What is printed and not yet taken is lost at an exit.
	const taken: Promise<void>[] = [];
	const code = await withCallSignal(AbortSignal.timeout(ASK_WITHIN_MS), () =>
		treesAheadAnswered(
			positionals,
			values,
			here(),
			(line) => {
				const text = `${JSON.stringify(line)}\n`;
				taken.push(
					new Promise((resolve) => process.stdout.write(text, () => resolve())),
				);
			},
			marks,
		),
	);
	await Promise.all(taken);
	process.exit(code);
}
