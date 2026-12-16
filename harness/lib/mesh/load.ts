/**
 * Load: how much of a cell's hour goes to what other cells send it,
 * counted where it lands, so a cell can tell when it is interrupted
 * past what lets it work.
 *
 * Joel, 12 November: "you can't overload any session too much. And they
 * don't get work done." "Think about them like a CPU that's getting
 * interrupted." Attention weighs one message and damping one sender
 * (attention.ts, damping.ts); nothing counted the whole of what a cell
 * took in. On 15 December the one measure there was read the messages'
 * folder, which says who a message was sent to and never what reached
 * a cell's context or whether it cost it a run.
 *
 * So what happens to a cell is counted as marks, one for each note
 * handed into its context, each run it begins and each model call of
 * that run, and the marks of an hour add up to its load:
 *
 * - heard: messages handed over in full, each read whole by the model;
 * - awaited: those of them the cell had asked for: an answer to what it
 *   sent, or word from the cell it rests blocked on. What is left of
 *   heard is what others chose to send it, which is what interrupts;
 * - beside: those of them that bear on nothing the cell holds, where
 *   the harness that handed them said so (a log from before it did says
 *   nothing, which reads as none);
 * - glanced: messages that reached it as one line;
 * - shed: messages kept out of its context while it was over a bar;
 * - asked: notes that asked a run of it, started or steered into one;
 * - runs, and byOthers: the runs it began, and those of them another
 *   cell's message started;
 * - calls, and forOthers: the model calls it made, and those of them
 *   made in a run another cell's message started.
 *
 * The share of its calls made for others is the share of its turns
 * spent answering rather than working. A question steered into a run
 * under way costs calls this counts as the cell's own, so the share is
 * a floor. It is said and holds no bar: an idle cell woken to answer
 * spends every call of that hour on others and is not overloaded.
 *
 * A cell is over a bar when an hour took more of it than the bars
 * allow ({@link overBar}). The bars are read from the record, and the
 * figures behind each are beside it: the logs of the 50 cells on one
 * cloud machine from 9 to 15 December, 2,517 cell-hours, read on 16
 * December with `scripts/cell-load.ts 2026-12-15 --days 7`. Of the
 * 46,451 messages those cells were handed in full, 37,603 were ones
 * they had not asked for.
 */

/** Who started a run: another cell's message, the cell itself, or its person. */
export type Starter = "others" | "own" | "person";

/** One thing that happened to a cell, with when, in milliseconds. */
export type LoadMark =
	| {
			readonly kind: "handed";
			readonly at: number;
			/** Messages handed over in full. */
			readonly heard: number;
			/** Of those, how many the cell had asked for. */
			readonly awaited: number;
			/** Of those, how many bear on nothing the cell holds. */
			readonly beside: number;
			/** Messages handed over with them as one line each. */
			readonly glanced: number;
			/** Whether the note asked a run of the cell. */
			readonly asked: boolean;
	  }
	| { readonly kind: "shed"; readonly at: number; readonly shed: number }
	| { readonly kind: "ran"; readonly at: number; readonly by: Starter }
	| { readonly kind: "called"; readonly at: number; readonly by: Starter };

/** What a span of a cell's time took of it. */
export interface Load {
	readonly heard: number;
	readonly awaited: number;
	readonly beside: number;
	readonly glanced: number;
	readonly shed: number;
	readonly asked: number;
	readonly runs: number;
	readonly byOthers: number;
	readonly calls: number;
	readonly forOthers: number;
}

/** One UTC hour of a cell. */
export interface HourLoad extends Load {
	/** The hour, as `2026-12-16T04`. */
	readonly hour: string;
}

/** A load nothing has been counted into. */
export const NO_LOAD: Load = {
	heard: 0,
	awaited: 0,
	beside: 0,
	glanced: 0,
	shed: 0,
	asked: 0,
	runs: 0,
	byOthers: 0,
	calls: 0,
	forOthers: 0,
};

/** An hour, in milliseconds. */
export const LOAD_HOUR_MS = 60 * 60 * 1000;

/** How many characters of an ISO time name its hour. */
const HOUR_CHARS = "2026-12-16T04".length;

/** The UTC hour a time falls in, as `2026-12-16T04`. */
export function hourOf(at: number): string {
	return new Date(at).toISOString().slice(0, HOUR_CHARS);
}

/** A load with one mark counted into it. */
export function counted(load: Load, mark: LoadMark): Load {
	switch (mark.kind) {
		case "handed":
			return {
				...load,
				heard: load.heard + mark.heard,
				awaited: load.awaited + mark.awaited,
				beside: load.beside + mark.beside,
				glanced: load.glanced + mark.glanced,
				asked: load.asked + (mark.asked ? 1 : 0),
			};
		case "shed":
			return { ...load, shed: load.shed + mark.shed };
		case "ran":
			return {
				...load,
				runs: load.runs + 1,
				byOthers: load.byOthers + (mark.by === "others" ? 1 : 0),
			};
		case "called":
			return {
				...load,
				calls: load.calls + 1,
				forOthers: load.forOthers + (mark.by === "others" ? 1 : 0),
			};
	}
}

/** The marks added up by the UTC hour each fell in, earliest first. */
export function byHour(marks: Iterable<LoadMark>): HourLoad[] {
	const hours = new Map<string, Load>();
	for (const mark of marks) {
		const hour = hourOf(mark.at);
		hours.set(hour, counted(hours.get(hour) ?? NO_LOAD, mark));
	}
	return [...hours]
		.sort(([a], [b]) => a.localeCompare(b))
		.map(([hour, load]) => ({ hour, ...load }));
}

/**
 * The share of a cell's model calls made in runs another cell's message
 * started, from 0 to 1, or nothing where it made no call.
 */
export function answeringShare(
	load: Pick<Load, "calls" | "forOthers">,
): number | undefined {
	return load.calls > 0 ? load.forOthers / load.calls : undefined;
}

/** The messages a cell was handed in full that it had not asked for. */
export function unasked(load: Pick<Load, "heard" | "awaited">): number {
	return load.heard - load.awaited;
}

/**
 * The most messages a cell had not asked for that it is handed in full
 * in an hour before it is over the bar. The week's hours fall in two
 * heaps with this between them: 53% took 5 or fewer, 12% took 6 to 15,
 * and 35% took more, a quarter of all hours 27 or more and the most 92.
 * Forty of the 50 cells never passed 15 in any hour; the ten that did
 * passed it in 888 hours, six of them taking 3,197 to 8,850 each in
 * the week. It is also the web's own aim since 16 November, that no
 * cell hears more than 15 messages an hour.
 */
export const MOST_UNASKED_AN_HOUR = 15;

/**
 * The most runs other cells' messages start in a cell in an hour before
 * it is over the bar. In the week's hours half had none, a quarter 2 or
 * more, a twentieth 6 or more, and the most was 21: past 6 a cell
 * begins a run for someone else more often than every ten minutes.
 */
export const MOST_RUNS_FOR_OTHERS_AN_HOUR = 6;

/** Which bar a load is over. */
export type Bar = "unasked" | "runs";

/** The bars a span's load is over, none when it is within them all. */
export function overBar(load: Load): Bar[] {
	return [
		...(unasked(load) > MOST_UNASKED_AN_HOUR ? (["unasked"] as const) : []),
		...(load.byOthers > MOST_RUNS_FOR_OTHERS_AN_HOUR
			? (["runs"] as const)
			: []),
	];
}

/** A cell's marks of the last hour, and what they add up to. */
export interface LoadWindow {
	/** Count one mark. */
	mark(mark: LoadMark): void;
	/** What the hour before `now` took of the cell. */
	lastHour(now?: number): Load;
	/** Every mark still held, earliest first, for a start to take up. */
	held(): readonly LoadMark[];
}

/** A window that holds the marks of the hour before each look. */
export function createLoadWindow(): LoadWindow {
	let marks: LoadMark[] = [];
	const forget = (now: number) => {
		marks = marks.filter((mark) => now - mark.at < LOAD_HOUR_MS);
	};
	return {
		mark(mark) {
			marks.push(mark);
		},
		lastHour(now = Date.now()) {
			forget(now);
			return marks.reduce(counted, NO_LOAD);
		},
		held: () => marks,
	};
}
