/**
 * Starting a cell for a need no live cell holds, from the session that
 * asked it: weighed over the starts this machine kept
 * (lib/mesh/need-start.ts), written down before the node is asked and
 * again as it ends, and begun by the node's own sprout, as mesh_sprout
 * begins one, so the node's book, its limits and the person's stop of
 * starts hold it as they hold any start.
 *
 * A worker's node itself knows which cell asks and tells the lane it
 * begins that a cell sprouted it, its words a peer's and never the
 * person's. A node asked at its own socket tells a session the person
 * sprouted it unless its sprout says which cell asks, so there the
 * asker is said with the start, and a mycelium from before that word
 * starts nothing (lib/mesh/sprout.ts): no need may be said as the
 * person's. Nor does a cell a need started start one for a need of its
 * own: one need starts one cell, and what that cell can't hold it says
 * to its asker.
 *
 * A start asked at a node's own socket that names no machine begins
 * on the machine its asker sits at, which may be the person's own. So
 * there it says it needs a cloud machine, by the function mesh_sprout
 * says it by, and unlike mesh_sprout it is never asked again without
 * the need: where no cloud machine takes it, no cell begins.
 *
 * A node asked at its own socket names the folder its asker works in,
 * which is a tree on the asker's machine and on no cloud machine. A
 * cloud machine that says it has no such folder is asked once more,
 * for a cell that begins in no repository, and that cell is told which
 * repository its asker's folder is a checkout of: a node asked at its
 * own socket for work placed elsewhere reads a repository named by
 * its host as a folder, so none can be named there for a machine to
 * cut a tree of. Without the second ask the need started no cell.
 *
 * A worker's node hands a lane its seed only where the start names the
 * id its hypha is made under, and tells every other lane its words as
 * prose that asks its model to make the hypha, their note the words
 * copied out. Of 143 new sessions on one worker (16 and 17 December
 * 2026) a first answer took 2.6 s and 10.9 ms for each token written,
 * and that copy was 85% of what a start so told wrote: 12.3 s at the
 * median for a need's cell, against 5.7 s where the harness made the
 * hypha from a seed. So a start at a worker's door names an id it
 * mints, as mesh_sprout does.
 */

import { existsSync } from "node:fs";
import { mintedAt } from "../../../lib/internal/void-line/minted.ts";
import {
	keepNeedStart,
	keptNeedStarts,
	NEED_CELL_SPEND_MOST_USD,
	NEED_STARTS_A_MACHINE,
	NEED_STARTS_A_MACHINE_A_DAY,
	NEED_STARTS_AN_ASKER,
	type NeedSeeded,
	type NeedStartLine,
	type NeedWeighed,
	needCellOf,
	needKey,
	needSeed,
	weighNeedStart,
} from "../../../lib/mesh/need-start.ts";
import { nodeSocket } from "../../../lib/mesh/node.ts";
import { checkoutOf, repositoryKey } from "../../../lib/mesh/scope.ts";
import {
	type RunProgram,
	runProgram,
	type SproutAnswer,
	type Sprouting,
	sprout,
} from "../../../lib/mesh/sprout.ts";
import {
	askedOfACloudMachine,
	tookNoNeed,
} from "../../../lib/mesh/sprout-cloud.ts";
import { seedReaches } from "../../../lib/mesh/sprout-left-out.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";

/**
 * Whether a session with `env` has a node's door to ask a start at:
 * a worker's, or a node's own socket standing where its realm's would.
 * A session with neither starts nothing and is told nothing of a cell.
 */
export function hasADoorToStartAt(env: NodeJS.ProcessEnv): boolean {
	if (startsAtAWorkersDoor(env)) return true;
	const own = nodeSocket(env);
	return own !== undefined && existsSync(own);
}

/**
 * Whether a session with `env` would have its start asked at a
 * worker's door: one is named to it and no socket stands where a
 * node's own would. The node's program asks the node's own socket
 * wherever one stands (mycelium's `worker_socket_for_reads`), and a
 * session begun there is told the person sprouted it unless its
 * sprout names the cell that asks, so a session told a worker socket
 * beside a node's own names its asker as one at a node's own does.
 */
export function startsAtAWorkersDoor(env: NodeJS.ProcessEnv): boolean {
	if (workerSocket(env) === undefined) return false;
	const own = nodeSocket(env);
	return own === undefined || !existsSync(own);
}

/** A need a cell is asked for: what it is told, and its words as asked. */
export interface NeedStartAsked extends NeedSeeded {
	/** The words of what it is about, which it is known again by. */
	readonly words: readonly string[];
}

/** What asking a cell for a need came to. */
export type NeedStarted =
	| {
			readonly went: "started";
			readonly machine: string;
			readonly held: string;
	  }
	/** No answer said it began, and it may have. */
	| { readonly went: "may-have"; readonly reason: string }
	/** A cell was started for the same words within the hour. */
	| { readonly went: "begun"; readonly begun: NeedStartLine }
	/** The asker's needs, or the machine's, have started their number this hour, or this day. */
	| { readonly went: "held"; readonly by: "asker" | "machine" | "day" }
	| { readonly went: "unstarted"; readonly reason: string };

/** Where a start is kept and asked from. */
export interface NeedStarting {
	/** The machine's mesh folder, whose `needs/started/` keeps each start. */
	readonly dir: string;
	/**
	 * The folder the asking session works in, which the cell begins in:
	 * the place the need arose. A cloud machine without it begins the
	 * cell in no repository, told which this folder is a checkout of.
	 * A session with none starts nothing.
	 */
	readonly cwd: string | undefined;
	/**
	 * The asking session's environment, which names its node's door: the
	 * node's program runs with it, so a session asks only its own node.
	 * This process's own, when left out.
	 */
	readonly env?: NodeJS.ProcessEnv;
	/**
	 * The asking session's log, read to learn whether a need started it;
	 * left out, none did.
	 */
	readonly log?: () => readonly unknown[];
	readonly run?: RunProgram;
	readonly signal?: AbortSignal;
	/**
	 * Mints the id the cell's hypha is made under, or none: said only
	 * at a worker's door, whose lane is handed its seed by it. One
	 * dated now, when left out.
	 */
	readonly mints?: () => string | undefined;
}

/**
 * Asks a cell for `asked`, a need no live cell holds, and says what it
 * came to. Nothing is asked of the node where the starts kept say one
 * was made for these words within the hour, or that the asker's needs
 * or the machine's have started their number; nor where the starts
 * can't be read, or this one can't be written down first, since one
 * nobody recorded is one nobody counts; nor from a cell a need itself
 * started. Two askers of the same words at once each write a line and
 * read again, and the one whose line came second gives way.
 */
export async function startCellFor(
	asked: NeedStartAsked,
	how: NeedStarting,
): Promise<NeedStarted> {
	const weighed: NeedWeighed = {
		need: asked.need,
		asker: asked.asker,
		key: needKey(asked.words),
		at: asked.at,
	};
	if (needCellOf(how.log?.() ?? []) !== undefined) {
		return {
			went: "unstarted",
			reason:
				"this cell was itself started for a need, and a need's cell starts none for a need of its own",
		};
	}
	const unread: NeedStarted = {
		went: "unstarted",
		reason:
			"the starts kept on this machine couldn't be read, and none is made that can't be counted",
	};
	const starts = () => keptNeedStarts(how.dir, asked.at).catch(() => undefined);
	const first = await starts();
	if (first === undefined) return unread;
	const before = weighNeedStart(first, weighed);
	if (!before.start) return notStarted(before);
	const cwd = how.cwd;
	if (cwd === undefined)
		return {
			went: "unstarted",
			reason: "this session has no folder yet for the cell to begin in",
		};
	try {
		await keepNeedStart(how.dir, { ...weighed, asking: true });
	} catch {
		// A folder that won't take the line: no start is made uncounted.
		return {
			went: "unstarted",
			reason:
				"the start couldn't be written down on this machine, and none is made that isn't counted",
		};
	}
	const kept = await starts();
	if (kept === undefined) {
		await ended(how.dir, { ...weighed, unstarted: unread.reason });
		return unread;
	}
	const own = kept.findIndex(
		(line) => line.need === asked.need && line.asking === true,
	);
	const ahead = weighNeedStart(own < 0 ? kept : kept.slice(0, own), weighed);
	if (!ahead.start) {
		await ended(how.dir, {
			...weighed,
			unstarted: "another need's start came first",
		});
		return notStarted(ahead);
	}
	const came = await asksTheNode(asked, cwd, how);
	await ended(how.dir, { ...weighed, ...lineOf(came) });
	return came;
}

/** What a need weighed as starting nothing came to. */
function notStarted(
	weighed: Exclude<ReturnType<typeof weighNeedStart>, { start: true }>,
): NeedStarted {
	return weighed.why === "begun"
		? { went: "begun", begun: weighed.begun }
		: { went: "held", by: weighed.why };
}

/** Why a need's start began nothing where this machine's mycelium takes no need on a sprout. */
export const TAKES_NO_NEED =
	"this machine's mycelium takes no need on a sprout, so nothing was started: a need's cell begins on a cloud machine or not at all, never on the machine its asker sits at. Ask again once this machine's mycelium takes --need";

/**
 * Asks the node to sprout the need's cell: from a worker's seat as its
 * node knows the asker, and at a node's own socket naming the asker,
 * so neither tells the cell the person asked. The node's own socket is
 * asked for a cloud machine, and a refusal of that is the answer;
 * only one that has no such folder is asked again, for a cell begun
 * in no repository ({@link inNoRepository}).
 */
async function asksTheNode(
	asked: NeedStartAsked,
	cwd: string,
	how: NeedStarting,
): Promise<NeedStarted> {
	const run = how.run ?? runProgram;
	const { env } = how;
	const words = needSeed(asked);
	// Only where the seed reaches its session: the id goes with it.
	const madeAs = seedReaches(words, "worker")
		? (how.mints ?? (() => mintedAt(Date.now())))()
		: undefined;
	const sprouting: Sprouting = startsAtAWorkersDoor(env ?? process.env)
		? { words, worker: true, ...(madeAs ? { madeAs } : {}) }
		: { words, asker: asked.asker };
	const runs: RunProgram =
		env === undefined
			? run
			: (program, args, options) => run(program, args, { ...options, env });
	const placed = askedOfACloudMachine(sprouting);
	const first = await sprout(placed ?? sprouting, cwd, runs, how.signal);
	const again = placed && inNoRepository(placed, asked, cwd, first);
	const answer = again ? await sprout(again, cwd, runs, how.signal) : first;
	if (answer.ok) {
		const { machine, held } =
			"sprouted" in answer ? answer.sprouted : answer.started;
		return { went: "started", machine, held };
	}
	if (tookNoNeed(answer)) return { went: "unstarted", reason: TAKES_NO_NEED };
	return answer.mayLand
		? { went: "may-have", reason: answer.reason }
		: { went: "unstarted", reason: answer.reason };
}

/** How a machine says it hasn't the folder a start names, before it begins anything. */
const HAS_NO_SUCH_FOLDER = /has no folder .+, which the start names/u;

/** A node's word for work that begins in no repository, in a folder of its own. */
const NO_REPOSITORY = "none";

/**
 * `placed` asked to begin in no repository, where the cloud machine
 * it was asked of `answered` that it has no such folder as `cwd`: the
 * machine judged the start before it began anything, so asking again
 * starts no second cell. Its words then say which repository `cwd` is
 * a checkout of, where its origin names one. Nothing where the answer
 * is anything else, which stands as the answer.
 */
function inNoRepository(
	placed: Sprouting,
	asked: NeedStartAsked,
	cwd: string,
	answered: SproutAnswer,
): Sprouting | undefined {
	if (answered.ok || answered.mayLand) return undefined;
	if (!HAS_NO_SUCH_FOLDER.test(answered.reason)) return undefined;
	const checkout = checkoutOf(cwd);
	const repository = checkout && repositoryKey(checkout);
	return {
		...placed,
		folder: NO_REPOSITORY,
		words: needSeed(repository ? { ...asked, repository } : asked),
	};
}

/** The most characters of a reason a start's line keeps. */
const REASON_MOST = 300;

/** What a start's last line says of how it `came` out. */
function lineOf(
	came: NeedStarted,
): Pick<NeedStartLine, "started" | "mayHave" | "unstarted"> {
	switch (came.went) {
		case "started":
			return { started: { machine: came.machine, held: came.held } };
		case "may-have":
			return { mayHave: came.reason.slice(0, REASON_MOST) };
		case "unstarted":
			return { unstarted: came.reason.slice(0, REASON_MOST) };
		default:
			return {};
	}
}

/** What a lost need's answer says of the cell asked for it. */
export interface StartSaid {
	/**
	 * Whether a cell holds the need now, or may: its asker waits for
	 * that cell and is sent to nobody else to ask who owns it.
	 */
	readonly holds: boolean;
	/** The sentences, opening with a space, after why the need was lost. */
	readonly said: string;
}

/** What every answer naming a started cell says, since a start grants nothing. */
export const START_GRANTS_NOTHING =
	"A cell a need starts holds the work and grants nothing: a yes, ruling or grant still comes only from the person or from the work's owner.";

/**
 * What the asker of a need is told of the cell asked for it, as it
 * `came` out at `now`: where it began and what holds it, that one was
 * begun for the same words already, which number held it back, or why
 * the node began none.
 */
export function startSaid(
	came: NeedStarted,
	asker: string,
	now: number,
): StartSaid {
	const bounds = `It may spend at most $${NEED_CELL_SPEND_MOST_USD}, and is one of at most ${NEED_STARTS_AN_ASKER} cells an hour this peer's needs may start and ${NEED_STARTS_A_MACHINE} this machine's.`;
	const most: Record<"asker" | "machine" | "day", string> = {
		asker: `this peer's needs have started ${NEED_STARTS_AN_ASKER} cells in the last hour`,
		machine: `needs on this machine have started ${NEED_STARTS_A_MACHINE} cells in the last hour`,
		day: `needs on this machine have started ${NEED_STARTS_A_MACHINE_A_DAY} cells in the last day`,
	};
	const waits = `It is told the need's own words, as data, and that ${asker} asked, and answers ${asker} on the mesh once it stands: wait for it, and put this to nobody else in its place.`;
	switch (came.went) {
		case "started":
			return {
				holds: true,
				said: ` So a cell was started for it, with nobody's word: a lane of its own on ${came.machine}, held there as ${came.held}. ${waits} ${bounds} ${START_GRANTS_NOTHING}`,
			};
		case "may-have":
			return {
				holds: true,
				said: ` So a cell was asked for it, with nobody's word, and may have started: ${came.reason}. If it stands, it answers ${asker} on the mesh; the same words asked again within the hour start no second cell. ${bounds} ${START_GRANTS_NOTHING}`,
			};
		case "begun": {
			const minutes = Math.max(0, Math.round((now - came.begun.at) / 60_000));
			const whose = `for a need of ${came.begun.asker}'s`;
			const again = "Once it is on the mesh, this need asked again reaches it.";
			if (came.begun.started !== undefined) {
				const { machine, held } = came.begun.started;
				return {
					holds: true,
					said: ` A cell was started for these words ${minutes} min ago, ${whose}, a lane on ${machine} held there as ${held}, so no second was started. ${again}`,
				};
			}
			// Nothing kept says this one began: only that it was asked for.
			return {
				holds: true,
				said:
					came.begun.mayHave !== undefined
						? ` A cell was asked for these words ${minutes} min ago, ${whose}, and may have started, so no second was asked for. ${again} If none answers within the hour, ask again then.`
						: ` A cell is being asked for these words now, ${whose} put ${minutes} min ago, so no second was asked for. Ask again in a few minutes: this need then reaches that cell, or starts one if none began.`,
			};
		}
		case "held":
			return {
				holds: false,
				said: ` No cell was started for it: ${most[came.by]}, the most they may.`,
			};
		case "unstarted":
			// A node's refusal may say how to sprout by hand, so what that
			// would make is said beside it.
			return {
				holds: false,
				said: ` A cell was asked for it and none started: ${came.reason}. A cell started for it any other way is no need's cell: nothing counts it here or bounds what it spends.`,
			};
		default:
			return { holds: false, said: "" };
	}
}

/**
 * Keeps how a start ended. One that can't be kept leaves its asking
 * line as the newest, which counts as a cell begun: the count errs
 * toward fewer starts, never more.
 */
async function ended(dir: string, line: NeedStartLine): Promise<void> {
	try {
		await keepNeedStart(dir, line);
	} catch {
		// The asking line stands for it, as the doc above says.
	}
}
