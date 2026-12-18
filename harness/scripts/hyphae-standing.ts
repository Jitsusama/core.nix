/**
 * The hyphae that stand with no end, for the daily measure.
 *
 * A hypha's mission says what its cell is for and what ends it, or
 * that nothing does: its cell stands as a keeper, an owner or a lead
 * (lib/internal/quest/fields/mission.ts). A cell that stands is a
 * desk where its purpose is a round other cells bring it, and the aim
 * is that each such round becomes a program its asker runs, so the
 * hypha states an end and leaves this count. Until 18 December 2026
 * the count was a cell's hand on the person's laptop once a day,
 * since a run from another machine reads none of the hyphae there.
 *
 * This counts, from the presences this machine's mesh holds, each
 * hypha a cell is on, once: how many state an end, how many stand and
 * as what, and how many state no mission that can be read here. A
 * cell's presence says its hypha's mission only where its own machine
 * keeps the hypha's README, and a cell on a room often sits on a
 * hypha kept elsewhere; so where a presence says none, the README
 * this machine keeps of that hypha is read in its place. On a room
 * that keeps few READMEs the count is therefore a part, and it is
 * whole on the machine that keeps them all.
 *
 * It judges nothing: whether a standing cell's purpose is a round a
 * program could do is a reading, made by whoever reads the list. A
 * hypha is named by its address alone, and no purpose's words are
 * said. A session that ended, or that is gone by the mesh's one
 * answer of who is there (liveness.ts), is no cell; a parked cell is
 * one, since a keeper put down until it is woken still keeps.
 *
 * Node runs it as it stands, for a cell that wants the count now:
 *
 *   node scripts/hyphae-standing.ts
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isSessionId } from "../lib/core/session/roster.ts";
import { questsDir, stateDir } from "../lib/internal/paths.ts";
import { shownReadme } from "../lib/internal/quest/documents/quest-doc.ts";
import {
	type Mission,
	missionFrom,
	type Standing,
} from "../lib/internal/quest/fields/mission.ts";
import { isRecord } from "../lib/internal/record.ts";
import { questAddress } from "../lib/mesh/address.ts";
import { isQuestId } from "../lib/mesh/hyphae.ts";
import { homeNodeSocket, sessionsAt } from "../lib/mesh/node.ts";
import { presenceFrom } from "../lib/mesh/presence.ts";
import { count, verb } from "../lib/ui/count.ts";
import type { Counted, LeftOut } from "./counts-shared.ts";
import { sessionsGone } from "./purpose-count.ts";
import { meshRealm } from "./talk-sorted.ts";

/** The name its rows are offered under in the folder of counts. */
export const STANDING_COUNT = "hyphae-standing";

/** What a hypha stands as, in the order the list says them. */
const AS: readonly Standing[] = ["keeper", "owner", "lead"];

/** One hypha that stands with no end. */
export interface HyphaStanding {
	/** The hypha's address. */
	readonly hypha: string;
	readonly as: Standing;
	/** The cells on it, parked or not. */
	readonly cells: number;
	/** Those of them put down until something wakes them. */
	readonly parked: number;
}

/** What the measure says of the hyphae that stand. */
export interface HyphaeStanding {
	/** When the presences were read, as an ISO time. */
	readonly at: string;
	/** The hyphae a cell is on. */
	readonly hyphae: number;
	/** Those whose mission states what ends it. */
	readonly ends: number;
	/** Those that state no mission this machine can read. */
	readonly unstated: number;
	/** The cells on no hypha, which are in no other figure. */
	readonly onNone: number;
	/** Those that stand: keepers, then owners, then leads. */
	readonly standing: readonly HyphaStanding[];
}

/** What is read of one presence. */
interface Cell {
	readonly session: string;
	/** When it was written, to keep the newest of one session's. */
	readonly at: number;
	readonly parked: boolean;
	readonly quest?: string;
	readonly mission?: Mission;
}

/** A session's presence that doesn't say it ended, as far as the count reads it. */
function cellOf(value: unknown): Cell | undefined {
	const presence = presenceFrom(value);
	if (presence === undefined || !isSessionId(presence.session)) {
		return undefined;
	}
	if (presence.ended !== undefined) return undefined;
	const at = isRecord(value) ? Date.parse(String(value.at)) : Number.NaN;
	const { quest, mission } = presence;
	return {
		session: presence.session,
		at: Number.isNaN(at) ? 0 : at,
		parked: presence.state === "parked",
		...(quest !== undefined && isQuestId(quest) ? { quest } : {}),
		...(mission === undefined ? {} : { mission }),
	};
}

/** Each session of `presences` once, by its newest presence. */
function cellsOf(presences: readonly unknown[]): Cell[] {
	const newest = new Map<string, Cell>();
	for (const one of presences) {
		const cell = cellOf(one);
		if (cell === undefined) continue;
		const held = newest.get(cell.session);
		if (held === undefined || cell.at > held.at) {
			newest.set(cell.session, cell);
		}
	}
	return [...newest.values()];
}

/** One hypha's cells while the presences are read. */
interface Tally {
	cells: number;
	parked: number;
	/** The mission the newest of its cells' presences says, if any does. */
	mission?: Mission;
	saidAt: number;
}

/**
 * Count the hyphae the cells of `presences` are on, each presence as
 * its file's JSON gives it, read at `now`. The sessions of `gone` are
 * left out. A hypha none of whose cells says a mission is read from
 * `kept`, the README this machine keeps of it.
 */
export function hyphaeStanding(
	presences: readonly unknown[],
	gone: ReadonlySet<string>,
	kept: (quest: string) => Mission | undefined,
	now: number,
): HyphaeStanding {
	const cells = cellsOf(presences).filter((cell) => !gone.has(cell.session));
	const tallies = new Map<string, Tally>();
	let onNone = 0;
	for (const cell of cells) {
		if (cell.quest === undefined) {
			onNone += 1;
			continue;
		}
		const tally = tallies.get(cell.quest) ?? {
			cells: 0,
			parked: 0,
			saidAt: -1,
		};
		tallies.set(cell.quest, tally);
		tally.cells += 1;
		if (cell.parked) tally.parked += 1;
		if (cell.mission !== undefined && cell.at > tally.saidAt) {
			tally.mission = cell.mission;
			tally.saidAt = cell.at;
		}
	}
	let ends = 0;
	let unstated = 0;
	const standing: HyphaStanding[] = [];
	for (const [quest, tally] of tallies) {
		const end = (tally.mission ?? kept(quest))?.end;
		if (end === undefined) {
			unstated += 1;
		} else if ("standing" in end) {
			standing.push({
				hypha: questAddress(quest),
				as: end.standing,
				cells: tally.cells,
				parked: tally.parked,
			});
		} else {
			ends += 1;
		}
	}
	return {
		at: new Date(now).toISOString(),
		hyphae: tallies.size,
		ends,
		unstated,
		onNone,
		standing: standing.sort(
			(one, other) =>
				AS.indexOf(one.as) - AS.indexOf(other.as) ||
				one.hypha.localeCompare(other.hypha),
		),
	};
}

/** How many of `report`'s standing hyphae stand as `as`. */
const standAs = (report: HyphaeStanding, as: Standing): number =>
	report.standing.filter((one) => one.as === as).length;

/** The measure's section: hyphae's addresses and counts, and no purpose's words. */
export function formatStanding(report: HyphaeStanding): string {
	const lines = ["## Hyphae That Stand With No End", ""];
	const onNone =
		report.onNone === 0
			? ""
			: ` ${count(report.onNone, "more cell")} ${verb(report.onNone, "is", "are")} on no hypha.`;
	if (report.hyphae === 0) {
		lines.push(`This machine's mesh holds no cell on a hypha.${onNone}`, "");
		return lines.join("\n");
	}
	const stand = report.standing.length;
	lines.push(
		`Of ${count(report.hyphae, "hypha", "hyphae")} with a cell on this machine's mesh, ${report.ends} ${verb(report.ends, "states", "state")} what ends it, ${stand} ${verb(stand, "stands", "stand")} with no end by design (${count(standAs(report, "keeper"), "keeper")}, ${count(standAs(report, "owner"), "owner")}, ${count(standAs(report, "lead"), "lead")}) and ${report.unstated} ${verb(report.unstated, "states", "state")} no mission this machine can read. The aim is none standing whose purpose is a round a program could do. Read from this machine's mesh at ${report.at}.${onNone}`,
		"",
	);
	if (stand > 0) {
		lines.push(
			"| Hypha | Stands as | Cells | Of them parked |",
			"|---|---|---:|---:|",
			...report.standing.map(
				(one) => `| ${one.hypha} | ${one.as} | ${one.cells} | ${one.parked} |`,
			),
			"",
		);
	}
	lines.push(
		"Known wrong: what a hypha stands as is what its cell wrote of itself, so a cell that states an end and still does a round with none is not here, and an owner of a thing is here beside a keeper of a round; a hypha whose cell's machine keeps no README of it, and of which this machine keeps none either, reads as stating no mission; it is read when the measure runs, not over the day.",
		"",
	);
	return lines.join("\n");
}

/**
 * The rows of `report` for the folder of counts: the day and each
 * standing hypha, or why none is offered. They are offered only where
 * `realm` says the mesh read is the work realm's.
 */
export function standingCounted(
	day: string,
	report: HyphaeStanding,
	realm: () => string | undefined = meshRealm,
): Counted | LeftOut {
	if (realm() !== "work") {
		return {
			name: STANDING_COUNT,
			leftOut: "this machine's mesh is not the work realm's",
		};
	}
	const rows: Record<string, string | number>[] = [
		{
			kind: "day",
			day,
			hyphae: report.hyphae,
			ends: report.ends,
			standing: report.standing.length,
			unstated: report.unstated,
			"on-none": report.onNone,
			keeper: standAs(report, "keeper"),
			owner: standAs(report, "owner"),
			lead: standAs(report, "lead"),
		},
	];
	for (const one of report.standing) {
		rows.push({
			kind: "hypha",
			hypha: one.hypha,
			as: one.as,
			cells: one.cells,
			parked: one.parked,
		});
	}
	return { name: STANDING_COUNT, day, rows };
}

/** Each presence file in `folder` as its JSON gives it; none where it has none. */
function presencesIn(folder: string): unknown[] {
	let files: string[];
	try {
		files = readdirSync(folder).filter((file) => file.endsWith(".json"));
	} catch (error) {
		if ((error as NodeJS.ErrnoException).code === "ENOENT") return [];
		throw error;
	}
	return files.flatMap((file) => {
		try {
			return [JSON.parse(readFileSync(join(folder, file), "utf8"))];
		} catch {
			// Gone or torn since it was listed: no presence to read.
			return [];
		}
	});
}

/**
 * The mission the README kept under `quests` states for a hypha, or
 * nothing: where none is kept, it can't be read, it states none whole
 * or its hypha is kept home, which says nothing of itself.
 */
const keptUnder =
	(quests: string) =>
	(quest: string): Mission | undefined => {
		let text: string;
		try {
			text = readFileSync(join(quests, quest, "README.md"), "utf8");
		} catch {
			return undefined;
		}
		const shown = shownReadme(text);
		return shown === undefined || shown.home
			? undefined
			: missionFrom(shown.frontMatter._extra);
	};

/** Where a day's count reads from, each given by a case in the real one's place. */
export interface StandingFrom {
	readonly now?: number;
	/** The folder of the mesh whose presences are read. */
	readonly mesh?: string;
	/** The folder of the hyphae this machine keeps. */
	readonly quests?: string;
	readonly realm?: () => string | undefined;
	/** The sessions of the presences that are gone. */
	readonly gone?: (presences: readonly unknown[]) => Promise<Set<string>>;
}

/**
 * The section and what it offers the folder of counts for `day`,
 * read now from the presences of this machine's first realm. A
 * failure is said in the section's place rather than costing the
 * morning its whole report, and its rows are left out in fixed words,
 * since a failure's own may name a path.
 */
export async function standingOfDay(
	day: string,
	from: StandingFrom = {},
): Promise<{ readonly section: string; readonly counted: Counted | LeftOut }> {
	const {
		now = Date.now(),
		mesh = stateDir("mesh-workflow"),
		quests = questsDir(),
		realm = meshRealm,
		gone = (presences) =>
			sessionsGone(presences, () => sessionsAt(homeNodeSocket())),
	} = from;
	try {
		const presences = presencesIn(join(mesh, "presence"));
		const report = hyphaeStanding(
			presences,
			await gone(presences),
			keptUnder(quests),
			now,
		);
		return {
			section: formatStanding(report),
			counted: standingCounted(day, report, realm),
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			section: `## Hyphae That Stand With No End\n\nNot counted this time: ${why}\n`,
			counted: {
				name: STANDING_COUNT,
				leftOut: "it wasn't counted this time",
			},
		};
	}
}

if (import.meta.main) {
	const day = new Date(Date.now() - 24 * 60 * 60 * 1000)
		.toISOString()
		.slice(0, 10);
	process.stdout.write((await standingOfDay(day)).section);
}
