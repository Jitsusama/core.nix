/**
 * Starting a cell for a need no live cell holds, from the session that
 * asked it: weighed over the starts this machine kept
 * (lib/mesh/need-start.ts), written down before the node is asked and
 * again as it ends, and begun by the node's own sprout, as mesh_sprout
 * begins one, so the node's book, its limits and the person's stop of
 * starts hold it as they hold any start.
 *
 * It is asked only from a worker's session. There the node itself
 * knows which cell asks and tells the lane it begins that a cell
 * sprouted it, its words a peer's and never the person's. A node asked
 * at its own socket tells a session the person sprouted it, which no
 * need may be said as, so nothing starts there until a node says a
 * need as one.
 */

import {
	keepNeedStart,
	keptNeedStarts,
	NEED_CELL_SPEND_MOST_USD,
	NEED_STARTS_A_MACHINE,
	NEED_STARTS_AN_ASKER,
	type NeedSeeded,
	type NeedStartLine,
	type NeedWeighed,
	needKey,
	needSeed,
	weighNeedStart,
} from "../../../lib/mesh/need-start.ts";
import {
	type RunProgram,
	runProgram,
	sprout,
} from "../../../lib/mesh/sprout.ts";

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
	/** The asker's needs, or the machine's, have started their number this hour. */
	| { readonly went: "held"; readonly by: "asker" | "machine" }
	| { readonly went: "unstarted"; readonly reason: string };

/** Where a start is kept and asked from. */
export interface NeedStarting {
	/** The machine's mesh folder, whose `needs/started/` keeps each start. */
	readonly dir: string;
	/**
	 * The folder the asking session works in, which the cell begins in:
	 * the place the need arose. A session with none starts nothing.
	 */
	readonly cwd: string | undefined;
	/**
	 * The asking session's environment, which names its node's door: the
	 * node's program runs with it, so a session asks only its own node.
	 * This process's own, when left out.
	 */
	readonly env?: NodeJS.ProcessEnv;
	readonly run?: RunProgram;
	readonly signal?: AbortSignal;
}

/**
 * Asks a cell for `asked`, a need no live cell holds, and says what it
 * came to. Nothing is asked of the node where the starts kept say one
 * was made for these words within the hour, or that the asker's needs
 * or the machine's have started their number; nor where the start
 * can't be written down first, since one nobody recorded is one nobody
 * counts. Two askers of the same words at once each write a line and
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
	const before = weighNeedStart(
		await keptNeedStarts(how.dir, asked.at),
		weighed,
	);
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
	const kept = await keptNeedStarts(how.dir, asked.at);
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

/** Asks the node to sprout the need's cell from a worker's seat. */
async function asksTheNode(
	asked: NeedStartAsked,
	cwd: string,
	how: NeedStarting,
): Promise<NeedStarted> {
	const run = how.run ?? runProgram;
	const { env } = how;
	const answer = await sprout(
		{ words: needSeed(asked), worker: true },
		cwd,
		env === undefined
			? run
			: (program, args, options) => run(program, args, { ...options, env }),
		how.signal,
	);
	if (answer.ok) {
		const { machine, held } =
			"sprouted" in answer ? answer.sprouted : answer.started;
		return { went: "started", machine, held };
	}
	return answer.mayLand
		? { went: "may-have", reason: answer.reason }
		: { went: "unstarted", reason: answer.reason };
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
			const lane = came.begun.started
				? `, a lane on ${came.begun.started.machine} held there as ${came.begun.started.held}`
				: "";
			return {
				holds: true,
				said: ` A cell was started for these words ${minutes} min ago, for a need of ${came.begun.asker}'s${lane}, so no second was started. Once it is on the mesh, this need asked again reaches it.`,
			};
		}
		case "held":
			return {
				holds: false,
				said:
					came.by === "asker"
						? ` No cell was started for it: this peer's needs have started ${NEED_STARTS_AN_ASKER} cells in the last hour, the most they may.`
						: ` No cell was started for it: needs on this machine have started ${NEED_STARTS_A_MACHINE} cells in the last hour, the most they may.`,
			};
		case "unstarted":
			return {
				holds: false,
				said: ` A cell was asked for it and none started: ${came.reason}.`,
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
