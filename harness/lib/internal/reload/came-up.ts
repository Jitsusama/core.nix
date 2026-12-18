/**
 * Whether a session that asked to be started again came up, counted
 * for each harness laid.
 *
 * A session on a worker machine takes a harness its node laid by
 * asking the node to start its pi again and quitting, and writes an
 * entry in its log as it goes (extensions/reload-workflow/room.ts).
 * The pi that goes can never say whether another came after it, and
 * what lists sessions sees one that ended as it started again as one
 * that ended. On 17 December 2026 the harness stepped three times in
 * an hour, each step starting every resting session on its machines
 * again, and nothing said how many of those starts failed.
 *
 * So the pi that comes up says so: beginning on a log whose newest
 * such entry nothing has answered, it writes a mark naming the harness
 * asked for and the one it runs. A log then says of each start asked
 * what became of it, and a machine's logs say it for each harness.
 * Nothing here reads a disk: a caller feeds it a log's lines.
 */

import { isRecord } from "../record.ts";
import { OWN_START_WITHIN_MS, RESTARTING } from "./started-again.ts";

/** The entry a pi writes as it comes up on a log that asked for its start. */
export const CAME_UP = "reload-came-up";

/**
 * From how long after its session went a pi that comes up keeps the
 * time between in its mark, for the session to be told it was down.
 * Of 197 starts in one worker machine's logs on 18 December 2026,
 * 193 came up within eight seconds and the other four took from 145
 * seconds to ten minutes, so two minutes is past every start that
 * went well and short of every one that didn't.
 */
export const LONG_DOWN_MS = 2 * 60_000;

/** What that entry says. */
export interface CameUp {
	/** The harness the session asked to be started again on. */
	readonly laid: string;
	/** The harness the pi that came up runs. */
	readonly runs: string;
	/** When the session asked, as its own entry says it. */
	readonly asked: string;
	/** When this pi found itself up. */
	readonly at: string;
	/**
	 * The milliseconds between the two, kept only where the session was
	 * long down: `LONG_DOWN_MS` or more.
	 */
	readonly downMs?: number;
}

/** A custom entry's data, where `entry` is one written under `name`. */
function dataOf(entry: unknown, name: string): Record<string, unknown> | null {
	if (!isRecord(entry) || entry.type !== "custom") return null;
	if (entry.customType !== name) return null;
	return isRecord(entry.data) ? entry.data : {};
}

/**
 * What a pi that began at `began`, running the harness at `runs`,
 * writes as it begins on `branch`: the mark answering the newest start
 * its session asked for, or nothing where there is none to answer.
 * There is none where the log asked for no start, where the newest
 * ask says the session stayed or is answered already, and where this
 * pi began before the ask was made, since it is then the pi that
 * asked, reloaded or still running, and no start at all. A mark made
 * `LONG_DOWN_MS` or more after the ask keeps the time between.
 */
export function cameUpOn(
	branch: readonly unknown[],
	runs: string,
	began: number,
	now: number,
): CameUp | undefined {
	for (let at = branch.length - 1; at >= 0; at--) {
		const entry = branch[at];
		if (dataOf(entry, CAME_UP) !== null) return undefined;
		const asked = dataOf(entry, RESTARTING);
		if (asked === null) continue;
		if (asked.stayed === true || typeof asked.laid !== "string") {
			return undefined;
		}
		const went = Date.parse(String(asked.at));
		if (!(began >= went)) return undefined;
		const down = now - went;
		return {
			laid: asked.laid,
			runs,
			asked: String(asked.at),
			at: new Date(now).toISOString(),
			...(down >= LONG_DOWN_MS ? { downMs: down } : {}),
		};
	}
	return undefined;
}

/**
 * What became of one start a session asked for: a pi `came-up` on the
 * harness asked for, or on `another`; one came up only `late`, past
 * the time a start is the session's own, so something else began it;
 * the session `stayed`, its quit not having held, and said so; it
 * `went-on` in the pi that asked, which took a turn or asked again
 * with no start between; `never`, where its log says nothing after;
 * or it is still `coming`, asked too lately to judge.
 */
export type Became =
	| "came-up"
	| "another"
	| "late"
	| "stayed"
	| "went-on"
	| "never"
	| "coming";

/** One start a session asked for, and what became of it. */
export interface Restart {
	/** The harness asked for, by the commit its name ends on. */
	readonly laid: string;
	/** When it was asked, as the entry says it. */
	readonly asked: string;
	readonly became: Became;
}

/** The commit a laid harness's folder is named for: the end of its name. */
export function commitOf(root: string): string {
	return root.split("/").at(-1)?.split("-").at(-1) || root;
}

/**
 * What the starts a session asked for on a harness tree of its own
 * are counted under: such a start is for no harness laid, and the pi
 * it makes says itself whether it runs the tree
 * (extensions/reload-workflow/tree-start.ts).
 */
export const ON_A_TREE = "a tree";

/** A start asked for that nothing in the log has answered yet. */
interface Open {
	readonly laid: string;
	/** Whether it was asked onto a tree, whatever harness is laid. */
	readonly tree: boolean;
	readonly asked: string;
	/** Whether a message reached the log since: the pi that asked took a turn. */
	turned: boolean;
}

/** One log's starts, read a line at a time. */
export class RestartsRead {
	private readonly restarts: Restart[] = [];
	private open: Open | undefined;

	/** Read one line of the log. A line that is no entry says nothing. */
	take(line: string): void {
		if (this.open === undefined && !line.includes(RESTARTING)) return;
		let entry: unknown;
		try {
			entry = JSON.parse(line);
		} catch {
			// A line cut short by a pi that died writing it is no entry.
			return;
		}
		const asked = dataOf(entry, RESTARTING);
		if (asked !== null) {
			this.asked(asked);
			return;
		}
		const open = this.open;
		if (open === undefined) return;
		const up = dataOf(entry, CAME_UP);
		if (up !== null) {
			this.close(cameUpAs(open, up));
		} else if (isRecord(entry) && entry.type === "message") {
			open.turned = true;
		}
	}

	/** What the log said, an ask still unanswered judged as of `now`. */
	done(now: number): Restart[] {
		const open = this.open;
		if (open !== undefined) {
			const since = now - Date.parse(open.asked);
			const quiet = since < OWN_START_WITHIN_MS ? "coming" : "never";
			this.close(open.turned ? "went-on" : quiet);
		}
		return this.restarts;
	}

	/** An entry the session wrote as it asked, or as its quit failed. */
	private asked(data: Record<string, unknown>): void {
		if (data.stayed === true) {
			if (this.open !== undefined) this.close("stayed");
			return;
		}
		// Only a running pi asks again: the one that asked before never left.
		if (this.open !== undefined) this.close("went-on");
		if (typeof data.laid !== "string") return;
		const tree = isRecord(data.asked) && typeof data.asked.tree === "string";
		this.open = {
			laid: tree ? ON_A_TREE : commitOf(data.laid),
			tree,
			asked: String(data.at),
			turned: false,
		};
	}

	private close(became: Became): void {
		const open = this.open;
		if (open === undefined) return;
		this.restarts.push({ laid: open.laid, asked: open.asked, became });
		this.open = undefined;
	}
}

/** What a mark says became of the start it answers. */
function cameUpAs(open: Open, up: Record<string, unknown>): Became {
	const took = Date.parse(String(up.at)) - Date.parse(open.asked);
	if (!(took < OWN_START_WITHIN_MS)) return "late";
	if (open.tree) return "came-up";
	return commitOf(String(up.runs)) === open.laid ? "came-up" : "another";
}

/** How the starts asked for one laid harness went. */
export interface LaidCount extends Record<Became, number> {
	/** The harness, by its commit. */
	readonly laid: string;
	/** When the first of them was asked. */
	readonly first: string;
	/** How many starts were asked for it. */
	begun: number;
}

/** The starts counted for each harness laid, the first asked first. */
export function countByLaid(restarts: readonly Restart[]): LaidCount[] {
	const counts = new Map<string, LaidCount>();
	const ordered = [...restarts].sort((a, b) => a.asked.localeCompare(b.asked));
	for (const { laid, asked, became } of ordered) {
		let one = counts.get(laid);
		if (one === undefined) {
			one = {
				laid,
				first: asked,
				begun: 0,
				"came-up": 0,
				another: 0,
				late: 0,
				stayed: 0,
				"went-on": 0,
				never: 0,
				coming: 0,
			};
			counts.set(laid, one);
		}
		one.begun += 1;
		one[became] += 1;
	}
	return [...counts.values()];
}

/** How each way a start can go is said after its number, in the order said. */
const SAID: readonly (readonly [Became, string])[] = [
	["came-up", "came up on it"],
	["another", "came up on another harness"],
	["late", "came up only later, by another start"],
	["stayed", "stayed, the quit not having held"],
	["went-on", "went on in the pi that asked"],
	["never", "never came up"],
	["coming", "asked too lately to judge"],
];

/**
 * One line for a laid harness. Where no pi that came up on it wrote
 * its mark, nothing of it is read: a harness from before the mark
 * writes none, so every start onto it would read as failed.
 */
export function sayCount(one: LaidCount): string {
	const begun = `${one.laid}: ${one.begun} ${one.begun === 1 ? "restart" : "restarts"} begun`;
	if (one["came-up"] === 0) {
		const quit = one.stayed === 0 ? "" : `; ${one.stayed} stayed and said so`;
		return `${begun}; not read, since no pi that came up on it wrote its mark, as a harness from before the mark writes none${quit}.`;
	}
	const parts = SAID.filter(([became]) => one[became] > 0).map(
		([became, words]) => `${one[became]} ${words}`,
	);
	return `${begun}: ${parts.join(", ")}.`;
}
