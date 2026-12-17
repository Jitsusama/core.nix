/**
 * The day's runs across machines as a count a run asked from another
 * machine may read (`counts-shared.ts`).
 *
 * The measure's own section says each reason a run failed or was
 * refused as its node wrote it, a sentence, which may name a folder,
 * a quest or an act. None of that leaves the measure: here a reason
 * is one word of a fixed list ({@link whyWord}), and a machine is
 * named only where this machine's node lists it, so what is written
 * holds numbers, listed machines and the section's own words alone.
 * A reason no pattern knows is counted as `other`, never passed on.
 */

import type { Counted } from "./counts-shared.ts";
import type { RunsReport } from "./runs-by-pair.ts";

/** The section's name in the folder of counts. */
export const RUNS_COUNT = "runs-by-pair";

/**
 * What a node's sentence of why says, by the word it is counted
 * under: the first that matches. Each pattern is a turn of phrase
 * the node's source writes (`mycelium/src/acts`, `node/run_dialled.rs`,
 * `link/asks`); a sentence reworded there falls to `other` until its
 * pattern follows. The words are the section's own, in the list
 * `counts-shared.ts` fixes for it.
 */
const WHYS: readonly (readonly [RegExp, string])[] = [
	[/\bdeclares no acts?\b/, "act-not-declared"],
	[/\bruns \S+ no sooner than\b/, "act-held-apart"],
	[/\bruns \S+ now, asked by\b/, "act-going"],
	[/\bis no (?:room|machine) beside\b/, "names-no-machine"],
	[/\bthe most it runs at once\b/, "too-many-going"],
	[/\bruns nothing (?:for|over)\b/, "asker-not-given-it"],
	[/\bno link\b/, "no-link"],
];

/** Why a run failed or was refused, as the one word it is counted under. */
export function whyWord(why: string): string {
	return WHYS.find(([says]) => says.test(why))?.[1] ?? "other";
}

/** A row of the count. */
type Row = Counted["rows"][number];

/** `reasons` by the word each is counted under, the most first. */
function byWord(kind: string, reasons: ReadonlyMap<string, number>): Row[] {
	const counts = new Map<string, number>();
	for (const [why, count] of reasons) {
		const word = whyWord(why);
		counts.set(word, (counts.get(word) ?? 0) + count);
	}
	return [...counts]
		.sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
		.map(([why, count]) => ({ kind, why, count }));
}

/**
 * The runs `report` holds for `day`, as rows of numbers and fixed
 * words: each pair by how its runs ended, each reason as a word with
 * its count, and what each machine's node refused, with why as the
 * word its node's name for the refusal is counted under.
 * A machine is said by name only where `machines`, those this
 * machine's node lists, holds it, and else as another machine.
 */
export function runsCounted(
	report: RunsReport,
	day: string,
	machines: ReadonlySet<string> | undefined,
): Counted {
	const machine = (name: string) =>
		name === "a made machine" || machines?.has(name) === true
			? name
			: "another machine";
	const pairs = report.rows.map(
		(row): Row => ({
			kind: "pair",
			from: machine(row.from),
			on: machine(row.on),
			through: row.through === "" ? "direct" : machine(row.through),
			began: row.began,
			acts: row.acts,
			"ended-0": row.ok,
			"asker-let-go": row.letGo,
			"exit-126": row.fenced,
			"other-exit": row.exited,
			stopped: row.stopped,
			failed: row.failed,
			"no-end": row.open,
		}),
	);
	const there = report.there;
	return {
		name: RUNS_COUNT,
		day,
		rows: [
			...pairs,
			...byWord("failed-for", report.failed),
			...byWord("refused-here", report.refused ?? new Map()),
			...(there === undefined
				? []
				: [
						...there.by.map(
							(one): Row => ({
								kind: "refused-there",
								machine: machine(one.machine),
								why: one.why,
								count: one.count,
							}),
						),
						{
							kind: "machines",
							counted: there.counted,
							uncounted: there.uncounted,
							...(there.left > 0 ? { left: there.left } : {}),
						},
					]),
		],
	};
}
