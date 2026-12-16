/**
 * Gathers what the missions report sets side by side, so the `spend`
 * tool and the measure script read the same records the same way: the
 * ledger's spend by quest, the record of what each quest proposed,
 * and what the machines the person works at are built from.
 *
 * Two hosts are asked as it gathers, each through `gh` and each
 * bounded. GitHub is asked how the pull requests of the quests with
 * spend stand where this machine has not read them, or read them as
 * still open: a quest whose sessions have ended has nobody asking any
 * more, and its row would read «unread» for good. And it is asked
 * where each machine's commit holds each trunk a landing is on
 * (lib/mesh/looks/trunk-held.ts), once a commit. A host that can't be
 * asked leaves the record as it was, so a row says less, never
 * something else. Changes on other hosts are left to the sessions
 * that read them through their review providers.
 */

import { sqlFile } from "../../lib/core/internal/sqlite/sql-file.ts";
import type { BuiltFrom } from "../../lib/mesh/built-from.ts";
import {
	dueToAsk,
	keepStands,
	type OwnChange,
	ownChanges,
	ownQueryFor,
	saidStands,
	standsFrom,
} from "../../lib/mesh/looks/own-landed.ts";
import {
	heldReadOn,
	type MachineHeld,
	machinesReadOn,
} from "../../lib/mesh/looks/reach-read.ts";
import {
	type RunGh,
	type Trunk,
	trunkHeldBy,
	unansweredOf,
} from "../../lib/mesh/looks/trunk-held.ts";
import { trunksOf } from "../../lib/mesh/looks/undelivered.ts";
import {
	dayCounted,
	MISSION_WINDOW_MS,
	type MissionSpend,
	type MissionsInput,
	missionRow,
} from "./missions.ts";

/** The most asks of GitHub one gathering makes about pull requests. */
const MOST_PULL_ASKS = 4;

/** One row of a ledger query's answer. */
type Row = Readonly<Record<string, unknown>>;

/** Answers one read-only query against the ledger with its rows. */
export type MissionsQuery = (sql: string) => Promise<readonly Row[]>;

/** Where and when to gather the missions report. */
export interface MissionsSources {
	/** The moment the window ends, in milliseconds. */
	readonly now: number;
	/** The folder of what each quest proposed (looks/own-changes.ts). */
	readonly ownChanges: string;
	/** The folder of what each commit holds of each trunk. */
	readonly trunkHeld: string;
	/**
	 * The machines that say what they are built from, as the node told
	 * them; undefined where no node answered.
	 */
	readonly built: readonly BuiltFrom[] | undefined;
	/** Runs `gh`; one that answers nothing asks no host. */
	readonly gh: RunGh;
	/** A quest's title, where this machine holds the quest. */
	readonly titleOf?: (quest: string) => string | undefined;
}

/** A query as its file says it, without the comment that opens it. */
function statementOf(sql: string): string {
	return sql
		.split("\n")
		.filter((line) => !line.startsWith("--"))
		.join("\n");
}

/** The query for one side of the spend, with `values` written in. */
function spendQuery(
	file: string,
	values: Readonly<Record<string, number>>,
): string {
	return statementOf(sqlFile(new URL(file, import.meta.url), values));
}

/** The number each quest's rows say under `column`, summed by quest. */
function byQuest(
	rows: readonly Row[],
	column: "cost" | "offers" = "cost",
): Map<string | null, number> {
	const summed = new Map<string | null, number>();
	for (const row of rows) {
		const quest = typeof row.quest === "string" ? row.quest : null;
		const said = row[column];
		const amount = typeof said === "number" && Number.isFinite(said) ? said : 0;
		summed.set(quest, (summed.get(quest) ?? 0) + amount);
	}
	return summed;
}

/**
 * Every quest's spend in the window since `from`, here and as said
 * from other machines, and of it what was spent on `day`, the UTC day
 * the daily count is made of.
 */
async function spendSince(
	query: MissionsQuery,
	from: number,
	day: { readonly from: number; readonly to: number },
): Promise<MissionSpend[]> {
	const [here, said, offers, dayHere, daySaid] = await Promise.all([
		query(spendQuery("./missions-here.sql", { from })).then((rows) =>
			byQuest(rows),
		),
		query(spendQuery("./missions-elsewhere.sql", { from })).then((rows) =>
			byQuest(rows),
		),
		query(spendQuery("./missions-offers.sql", { from })).then((rows) =>
			byQuest(rows, "offers"),
		),
		query(spendQuery("./missions-day-here.sql", day)).then((rows) =>
			byQuest(rows),
		),
		query(spendQuery("./missions-day-elsewhere.sql", { from: day.from })).then(
			(rows) => byQuest(rows),
		),
	]);
	return [...new Set([...here.keys(), ...said.keys()])]
		.map((quest) => ({
			quest,
			here: here.get(quest) ?? 0,
			said: said.get(quest) ?? 0,
			offers: offers.get(quest) ?? 0,
			day: (dayHere.get(quest) ?? 0) + (daySaid.get(quest) ?? 0),
		}))
		.filter((one) => one.here > 0 || one.said > 0);
}

/** What `quest` proposed, or undefined where its record can't be read. */
function proposedBy(dir: string, quest: string): OwnChange[] | undefined {
	try {
		return ownChanges(dir, quest);
	} catch {
		// There and unreadable: the row says it is in part, not empty.
		return undefined;
	}
}

/**
 * Ask GitHub how the pull requests among `changes` that are due stand,
 * and keep what it says, {@link MOST_PULL_ASKS} asks at the most, each
 * of the changes longest unasked that no earlier ask of this gathering
 * named. One it gives no answer for is left as it was, for the quest's
 * own sessions to ask of on their clock.
 */
async function readDue(
	changes: readonly OwnChange[],
	gh: RunGh,
	now: number,
): Promise<void> {
	const asked = new Set<string>();
	for (let ask = 0; ask < MOST_PULL_ASKS; ask++) {
		// One ask's worth is all the due list hands over, so each lap
		// takes its own from what the laps before left.
		const left = changes.filter((change) => !asked.has(change.url));
		const pulls = dueToAsk(left, now).pulls;
		if (pulls.length === 0) return;
		for (const one of pulls) asked.add(one.url);
		const query = ownQueryFor(pulls.map((one) => one.pull));
		const answer = await gh([
			"api",
			"graphql",
			// The query names pull requests of github.com alone.
			"--hostname",
			"github.com",
			"-f",
			`query=${query}`,
		]).catch(() => undefined);
		if (answer === undefined || answer.trim() === "") return;
		let said: unknown;
		try {
			said = JSON.parse(answer);
		} catch {
			// An answer cut short: asked again by whoever gathers next.
			return;
		}
		standsFrom(pulls.length, said, now).forEach((answered, at) => {
			const change = pulls[at];
			if (change === undefined || !saidStands(answered)) return;
			try {
				keepStands(change, answered);
			} catch {
				// Unwritable now: read again by whoever gathers next.
			}
		});
	}
}

/**
 * What every machine in `built` holds of each of `trunks`, less every
 * trunk a machine's host gave no answer of (reach-read.ts): a landing
 * reads as live by the machine furthest behind, so one machine's
 * answer never stands for the one that gave none, and that trunk's
 * landings are not known.
 */
async function heldBy(
	sources: MissionsSources,
	trunks: readonly Trunk[],
): Promise<MachineHeld[]> {
	const built = sources.built ?? [];
	const held = await Promise.all(
		built.map((one) =>
			trunkHeldBy(
				sources.trunkHeld,
				one.commit,
				trunks,
				sources.gh,
				sources.now,
			),
		),
	);
	return heldReadOn(
		built.map((one, at) => ({
			machine: one.machine,
			held: held[at] ?? [],
			unanswered: unansweredOf(sources.trunkHeld, one.commit, trunks),
		})),
	);
}

/** Gather the window's missions: their spend, and what each landed by how far it came. */
export async function gatherMissions(
	query: MissionsQuery,
	sources: MissionsSources,
): Promise<MissionsInput> {
	const from = sources.now - MISSION_WINDOW_MS;
	const spend = await spendSince(query, from, dayCounted(sources.now));
	const named = spend.flatMap((one) =>
		one.quest === null ? [] : [{ ...one, quest: one.quest }],
	);
	const read = () =>
		new Map(
			named.map((one) => [
				one.quest,
				proposedBy(sources.ownChanges, one.quest),
			]),
		);
	await readDue(
		[...read().values()].flatMap((changes) => changes ?? []),
		sources.gh,
		sources.now,
	);
	const proposed = read();
	const all = [...proposed.values()].flatMap((changes) => changes ?? []);
	const trunks = trunksOf(all);
	const machines = await heldBy(sources, trunks);
	const held = machines.flatMap((one) => one.held);
	const reach = machinesReadOn(
		machines,
		new Set(trunks.map((one) => one.repository)),
	);
	const unnamed = spend.find((one) => one.quest === null);
	return {
		now: sources.now,
		rows: named.map((one) =>
			missionRow(
				one,
				proposed.get(one.quest),
				held,
				from,
				sources.titleOf?.(one.quest),
			),
		),
		unnamed: (unnamed?.here ?? 0) + (unnamed?.said ?? 0),
		built: sources.built?.map(({ machine, commit, since }) => ({
			machine,
			commit,
			since,
		})),
		held,
		...(reach ? { reach } : {}),
	};
}
