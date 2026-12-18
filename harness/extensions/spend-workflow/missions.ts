/**
 * What each mission spent in seven days, set against what it landed
 * that is live where the person works: the rows, and how they read.
 *
 * Joel, 12 November: «is every dollar giving me value.» 16 December:
 * «every time i try we make tiny progress and then burn tokens on not
 * delivering anything.» The ledger knew what each quest cost and the
 * record of what each quest proposed knew what it merged, and nothing
 * set one against the other, or said whether a merge had reached a
 * machine he works at. So a mission that spent the most and delivered
 * nothing read the same as one that shipped.
 *
 * A row is a quest with spend in the window: its dollars in this
 * machine's logs, its dollars as sessions on other machines said them,
 * and its changes that reached trunk in the same window, by how far
 * each has come (lib/mesh/looks/reach.ts): live, merged and not live,
 * or not known. The missions with nothing live come first, the one
 * that spent most first among them.
 *
 * Three things a row can't say, which the report says beside it
 * rather than leaving a figure to be read as whole. Spend on other
 * machines is each session's own count as it said it on the mesh. The
 * record of what a quest proposed is kept on the machine its sessions
 * ran on when they proposed it, and reaches this one only as a file
 * that machine wrote beside the quest's record
 * (lib/mesh/looks/changes-shared.ts). So a row with spend said from a
 * machine whose file isn't here, or whose file says it holds less
 * than its machine's sessions proposed, may lack what those sessions
 * proposed, and so may one whose sessions called the proposing tool
 * here while this machine keeps no change of theirs: both read «in
 * part», never as a mission that landed nothing. A machine that is
 * gone wrote no file, so its missions stay in part. And live is a
 * merge held by the commit a machine is built from: a change in a
 * repository no machine here is built from stays not known, never
 * not live. A machine whose build could not be held against any
 * landing is left out of «live», and the head names it in the words a
 * session's own reading does (lib/mesh/looks/reach-read.ts), so
 * «live» is never read as true of it.
 *
 * A lead's row would read as near nothing where its work was built on
 * hyphae of their own, so each row says the one hypha it is under and
 * a row with rows beneath it says what they came to, at every depth
 * (./missions-under.ts).
 *
 * One line of the head is the day's count, of the whole UTC day before
 * the reading: of the missions that spent on it, how many rows this
 * machine's record is the whole of, and what those with nothing live
 * in the window spent on it. It is what is read each day to tell
 * whether the rows are becoming readable and the spend on nothing
 * live is falling; the window's own figures move too slowly to say.
 */

import { isCodeGround } from "../../lib/mesh/looks/grounds.ts";
import {
	type OwnChange,
	repositoryOf,
} from "../../lib/mesh/looks/own-landed.ts";
import {
	type Landed,
	landingsReached,
	type TrunkHeld,
} from "../../lib/mesh/looks/reach.ts";
import {
	type CodeHeld,
	type ReachRead,
	reachReadSaid,
} from "../../lib/mesh/looks/reach-read.ts";

/** How long the window a row counts runs. */
export const MISSION_WINDOW_MS = 7 * 24 * 60 * 60_000;

/** The most landings a row names under itself. */
const MOST_NAMED = 3;

/** The widest a quest's title is printed. */
const TITLE_WIDTH = 44;

/** What one quest's sessions took in the window, here and as said elsewhere. */
export interface MissionSpend {
	/** The quest, or null for spend whose session named none. */
	readonly quest: string | null;
	/** Dollars in this machine's own logs. */
	readonly here: number;
	/** Dollars sessions on other machines said they took. */
	readonly said: number;
	/**
	 * The machines whose sessions said those dollars; a machine with no
	 * name is said as the empty name, which no file is ever from.
	 */
	readonly saidBy: readonly string[];
	/** How many times its sessions called the proposing tool in logs here. */
	readonly offers: number;
	/** Dollars of it, here and said, spent on the day counted ({@link dayCounted}). */
	readonly day: number;
}

/**
 * The day a reading at `now` counts: the whole UTC day before the one
 * `now` falls on, from its first moment up to the next day's.
 */
export function dayCounted(now: number): {
	readonly from: number;
	readonly to: number;
} {
	const at = new Date(now);
	const [year, month, date] = [
		at.getUTCFullYear(),
		at.getUTCMonth(),
		at.getUTCDate(),
	];
	return {
		from: Date.UTC(year, month, date - 1),
		to: Date.UTC(year, month, date),
	};
}

/** What a machine can read of the changes a quest proposed. */
export interface MissionChanges {
	/**
	 * The changes: this machine's own with what the quest's other
	 * machines said they proposed after them; undefined where this
	 * machine's record is there and couldn't be read.
	 */
	readonly changes: readonly OwnChange[] | undefined;
	/** How many of them this machine's own tools kept. */
	readonly here: number;
	/**
	 * The other machines whose file beside the quest's record says the
	 * whole of what their sessions proposed, every row of it kept here.
	 */
	readonly filed: ReadonlySet<string>;
	/** How many files beside the quest's record weren't read as a machine's. */
	readonly unread: number;
}

/** One change a mission landed, as a row names it. */
export interface Delivered {
	readonly url: string;
	/** What its host calls it, where the record keeps that. */
	readonly title?: string;
	/** When it reached trunk, in milliseconds. */
	readonly at: number;
}

/**
 * What the rows beneath a row came to, at EVERY DEPTH beneath it by
 * `parent`, its own left out: counts and dollars, never a list
 * (./missions-under.ts).
 */
export interface MissionsUnder {
	/** How many rows are beneath it. */
	readonly quests: number;
	/** Their dollars in this machine's logs. */
	readonly here: number;
	/** Their dollars as sessions on other machines said them. */
	readonly said: number;
	/** How many landings of theirs are live. */
	readonly live: number;
	/** How many are merged and no further. */
	readonly merged: number;
	/** How many nothing here can place. */
	readonly unknown: number;
	/** How many changes of theirs are still open. */
	readonly open: number;
	/** How many of their changes' hosts this machine has not yet read. */
	readonly unread: number;
	/**
	 * Whether every row beneath it is whole; never where the row sits
	 * in a loop of hyphae each under the next.
	 */
	readonly whole: boolean;
}

/** One mission's row. */
export interface MissionRow {
	readonly quest: string;
	/** The quest's title, where this machine holds the quest. */
	readonly title?: string;
	readonly here: number;
	readonly said: number;
	/** Dollars of them spent on the day counted ({@link dayCounted}). */
	readonly day: number;
	/** Landings in the window that a machine the person works at holds. */
	readonly live: readonly Delivered[];
	/** Landings in the window known to be merged and no further. */
	readonly merged: readonly Delivered[];
	/** Landings in the window nothing here can place. */
	readonly unknown: readonly Delivered[];
	/** Changes it proposed that are still open. */
	readonly open: number;
	/** Changes it proposed whose host this machine has not yet read. */
	readonly unread: number;
	/**
	 * Whether what this machine reads is the whole of what the quest
	 * proposed, as far as anything here tells: its own record could be
	 * read and holds a change wherever the quest's sessions called the
	 * proposing tool here, and every machine whose sessions said spend
	 * for it wrote a file beside the quest's record that says the whole
	 * of what they proposed.
	 */
	readonly whole: boolean;
	/** Why it isn't the whole, where it isn't. */
	readonly partly?: string;
	/**
	 * The whole id of the one hypha it is under, as its record says:
	 * the hypha leading it, else its asker's, else the one its work
	 * split from. Left out where its record names none.
	 */
	readonly parent?: string;
	/** What the rows beneath it came to; left out where none is. */
	readonly under?: MissionsUnder;
}

/** What a machine the person works at is built from, as the report says it. */
export interface BuiltSaid {
	readonly machine: string;
	readonly commit: string;
	/** When it first ran a system of that commit, in milliseconds. */
	readonly since: number;
}

/** Everything the report is made of. */
export interface MissionsInput {
	/** The moment the window ends, in milliseconds. */
	readonly now: number;
	readonly rows: readonly MissionRow[];
	/** Spend in the window whose session named no quest. */
	readonly unnamed: number;
	/**
	 * How many rows name an asker or a maker that no hypha this machine
	 * keeps answers to, or sit in a loop of hyphae each under the next.
	 */
	readonly unplaced: number;
	/** The machines that say what they are built from; undefined where no node answered. */
	readonly built: readonly BuiltSaid[] | undefined;
	/** What their builds hold of each repository's trunk. */
	readonly held: readonly TrunkHeld[];
	/**
	 * The machines the landings were held against and those they could
	 * not be; nothing where there is no landing or no machine.
	 */
	readonly reach?: ReachRead;
	/**
	 * The harness code each machine's living sessions run, where a
	 * landing is held against it: empty where no living session says
	 * any, and left out where no landing is held against the harness's
	 * code.
	 */
	readonly running?: readonly (CodeHeld & { readonly machine: string })[];
}

/** A landing as a row names it. */
function delivered(landing: Landed): Delivered {
	const title = landing.change.stands?.title;
	return {
		url: landing.change.url,
		at: landing.at,
		...(title === undefined ? {} : { title }),
	};
}

/** What a row's spend comes to, here and said. */
function spentOn(row: Pick<MissionRow, "here" | "said">): number {
	return row.here + row.said;
}

/**
 * Why what `read` holds isn't the whole of what the quest proposed, or
 * nothing where it is, as far as anything here tells.
 */
function whyInPart(
	spend: MissionSpend,
	read: MissionChanges,
): string | undefined {
	const why: string[] = [];
	if (read.changes === undefined) why.push("its record here couldn't be read");
	if (spend.offers > 0 && read.here === 0) {
		why.push("its sessions here proposed and no change of theirs is kept here");
	}
	const others = spend.saidBy.length;
	const silent = spend.saidBy.filter((one) => !read.filed.has(one)).length;
	if (silent > 0) {
		const which =
			others === 1
				? "the other machine it ran on"
				: `${silent} of the ${others} other machines it ran on`;
		const unread =
			read.unread > 0 ? `, ${read.unread} of the files there unread` : "";
		why.push(`no whole record here from ${which}${unread}`);
	}
	return why.length === 0 ? undefined : why.join("; ");
}

/**
 * The row of one quest: its spend, and of the changes `read` of what
 * it proposed, those that reached trunk at or after `from` by how far
 * each has come. Changes undefined is a record that is there and
 * couldn't be read, which makes no row whole.
 */
export function missionRow(
	spend: MissionSpend & { readonly quest: string },
	read: MissionChanges,
	held: readonly TrunkHeld[],
	from: number,
	title?: string,
): MissionRow {
	const { changes } = read;
	const landed = landingsReached(changes ?? [], held)
		.filter((one) => one.at >= from)
		.sort((a, b) => b.at - a.at);
	const of = (reach: Landed["reach"]) =>
		landed.filter((one) => one.reach === reach).map(delivered);
	const counted = (changes ?? []).filter(
		(one) => one.stands?.state !== "closed",
	);
	const partly = whyInPart(spend, read);
	return {
		quest: spend.quest,
		...(title === undefined ? {} : { title }),
		here: spend.here,
		said: spend.said,
		day: spend.day,
		live: of("reached"),
		merged: of("merged-only"),
		unknown: of("unknown"),
		open: counted.filter((one) => one.stands?.state === "open").length,
		unread: counted.filter((one) => one.stands === undefined).length,
		whole: partly === undefined,
		...(partly === undefined ? {} : { partly }),
	};
}

/**
 * `rows` in the order they are read: the missions with nothing live
 * first, then the rest, the one that spent most first in each, and
 * the quest's id where two spent the same.
 */
export function missionsOrdered(rows: readonly MissionRow[]): MissionRow[] {
	return [...rows].sort(
		(a, b) =>
			Number(a.live.length > 0) - Number(b.live.length > 0) ||
			spentOn(b) - spentOn(a) ||
			a.quest.localeCompare(b.quest),
	);
}

/** What the rows come to, as the report's head and a day's count say it. */
export interface MissionsCount {
	readonly missions: number;
	readonly here: number;
	readonly said: number;
	/** The missions with no landing live in the window, and their dollars. */
	readonly nothingLive: { readonly missions: number; readonly spent: number };
	/** The rows this machine's record is the whole of. */
	readonly whole: number;
	/**
	 * The day's count: of the missions that spent on the UTC day `on`,
	 * how many there are, what they spent on it, how many rows this
	 * machine's record is the whole of, and those with no landing live
	 * in the window with what they spent on it.
	 */
	readonly day: {
		readonly on: string;
		readonly missions: number;
		readonly spent: number;
		readonly whole: number;
		readonly nothingLive: {
			readonly missions: number;
			readonly spent: number;
		};
	};
}

/** The count of `rows`, read at `now`. */
export function missionsCounted(
	rows: readonly MissionRow[],
	now: number,
): MissionsCount {
	const dry = rows.filter((row) => row.live.length === 0);
	const sum = (of: readonly MissionRow[], key: "here" | "said" | "day") =>
		of.reduce((total, row) => total + row[key], 0);
	const onDay = rows.filter((row) => row.day > 0);
	const dryOnDay = onDay.filter((row) => row.live.length === 0);
	return {
		day: {
			on: new Date(dayCounted(now).from).toISOString().slice(0, 10),
			missions: onDay.length,
			spent: sum(onDay, "day"),
			whole: onDay.filter((row) => row.whole).length,
			nothingLive: {
				missions: dryOnDay.length,
				spent: sum(dryOnDay, "day"),
			},
		},
		missions: rows.length,
		here: sum(rows, "here"),
		said: sum(rows, "said"),
		nothingLive: {
			missions: dry.length,
			spent: sum(dry, "here") + sum(dry, "said"),
		},
		whole: rows.filter((row) => row.whole).length,
	};
}

/** Dollars as the spend reports print them. */
function money(value: number): string {
	return value >= 100
		? `$${Math.round(value).toLocaleString("en-US")}`
		: `$${value.toFixed(2)}`;
}

/** The months as a day is said with one, January first. */
const MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");

/** A moment's UTC day, as «13 Dec». */
function dayOf(at: number): string {
	const day = new Date(at);
	return `${day.getUTCDate()} ${MONTHS[day.getUTCMonth()]}`;
}

/** A moment as its UTC day and minute, as «16 Dec 02:14Z». */
function minuteOf(at: number): string {
	return `${dayOf(at)} ${new Date(at).toISOString().slice(11, 16)}Z`;
}

/** Text cut to `max` characters, the cut marked. */
function elide(text: string, max: number): string {
	return text.length <= max ? text : `${text.slice(0, max - 1)}…`;
}

/** The words a host puts between a repository's name and a change's number. */
const CHANGE_WORDS: ReadonlySet<string> = new Set([
	"pull",
	"pulls",
	"merge_requests",
	"c",
	"-",
]);

/** A change as a row names it: its title, or its repository and number. */
function named(change: Delivered): string {
	if (change.title !== undefined) return `«${elide(change.title, 70)}»`;
	const number = /\/(\d+)\/?$/.exec(change.url)?.[1];
	const repository = repositoryOf(change.url)
		.split("/")
		.filter((part) => part !== "" && !CHANGE_WORDS.has(part))
		.at(-1);
	return number === undefined || repository === undefined
		? change.url
		: `${repository}#${number}`;
}

/** What is known of how far trunk is held, as the head says it. */
function heldSaid(input: MissionsInput): string[] {
	if (input.built === undefined) {
		return [
			"  no mycelium node answered, so nothing says what any machine is built from: every landing is not known",
		];
	}
	if (input.built.length === 0) {
		return [
			"  no machine says what it is built from, so every landing is not known",
		];
	}
	// Where every landing is held against the harness's code and no
	// machine says any, none is read on, and the builds still stand.
	const read = input.reach?.read.length ? input.reach.read : undefined;
	const machines = input.built
		.filter((one) => read === undefined || read.includes(one.machine))
		.map(
			(one) =>
				`${one.machine} (commit ${one.commit.slice(0, 8)}, run since ${minuteOf(one.since)})`,
		);
	const points = input.held
		.filter((one) => !isCodeGround(one.repository))
		.map(
			(one) =>
				`${one.repository.split("/").at(-1)} as of ${minuteOf(one.made)}`,
		);
	const reach = reachReadSaid(input.reach, true);
	return [
		...(points.length > 0 && machines.length > 0
			? [
					`  live: merged onto trunk no later than the trunk held by ${machines.join(" and ")}`,
					`  trunk held: ${points.join(", ")}; a change in any other repository is not known`,
				]
			: [
					"  the host of no landing here knows the commit a machine is built from, or it couldn't be asked: every landing is not known",
				]),
		...runningSaid(input.running),
		...(reach === "" ? [] : [`  ${reach}`]),
	];
}

/**
 * What a change to the harness is held against, as the head says it:
 * the code each machine's living sessions run, or that none says
 * any. Nothing where no landing is held against the harness's code.
 */
function runningSaid(running: MissionsInput["running"]): string[] {
	if (running === undefined) return [];
	if (running.length === 0) {
		return [
			"  harness: no living session on those machines says the code it runs, so whether a change to the harness is live is not known",
		];
	}
	const code = running.map(
		(one) =>
			`${one.machine} (commit ${one.commit.slice(0, 8)}, loaded since ${minuteOf(one.loaded)}, ${one.repository.split("/").at(-1)} as of ${minuteOf(one.made)})`,
	);
	return [
		`  harness: a change to the harness alone is live once a living session runs it, on ${code.join(" and ")}; one that also moved the system is live when both hold it`,
	];
}

/** The landings a row names under itself, newest first, by how far each came. */
function landingsSaid(row: MissionRow): string[] {
	const lines = [
		...row.live.map((one) => `live, merged ${dayOf(one.at)}: ${named(one)}`),
		...row.merged.map(
			(one) => `merged ${dayOf(one.at)}, not live: ${named(one)}`,
		),
		...row.unknown.map(
			(one) => `merged ${dayOf(one.at)}, not known as live: ${named(one)}`,
		),
	];
	const more = lines.length - MOST_NAMED;
	return [
		...lines.slice(0, MOST_NAMED),
		...(more > 0 ? [`and ${more} more`] : []),
	].map((line) => `      ${line}`);
}

/** What a row or the rows under one spent, here and as said elsewhere. */
function spentSaid(spent: Pick<MissionRow, "here" | "said">): string {
	return spent.said > 0
		? `${money(spent.here)} + ${money(spent.said)} said`
		: money(spent.here);
}

/** The line of what the rows under a lead's row came to; none where none is under it. */
function underSaid(under: MissionsUnder | undefined): string[] {
	if (under === undefined) return [];
	const counts = [
		`live ${under.live}`,
		`merged, not live ${under.merged}`,
		...(under.unknown > 0 ? [`not known ${under.unknown}`] : []),
		`open ${under.open}`,
		...(under.unread > 0 ? [`unread ${under.unread}`] : []),
		...(under.whole
			? []
			: ["in part: a row under it is in part or sits in a loop with it"]),
	];
	const hyphae = under.quests === 1 ? "1 hypha" : `${under.quests} hyphae`;
	return [
		`      under it, at every depth: ${hyphae} spent ${spentSaid(under)} · ${counts.join(" · ")}`,
	];
}

/** One row, and under it the landings it names and what the rows under it came to. */
function rowSaid(row: MissionRow): string[] {
	const spent = spentSaid(row);
	const counts = [
		`live ${row.live.length}`,
		`merged, not live ${row.merged.length}`,
		...(row.unknown.length > 0 ? [`not known ${row.unknown.length}`] : []),
		`open ${row.open}`,
		...(row.unread > 0 ? [`unread ${row.unread}`] : []),
		...(row.whole ? [] : [`in part: ${row.partly ?? "why isn't known"}`]),
	];
	const title =
		row.title === undefined ? "" : `  ${elide(row.title, TITLE_WIDTH)}`;
	return [
		`  ${row.quest}${title}`,
		`      ${spent} · ${counts.join(" · ")}`,
		...landingsSaid(row),
		...underSaid(row.under),
	];
}

/**
 * The report: what the window and the rows come to, what «live» was
 * held against, then the rows, at most `limit` of them, the missions
 * with nothing live first.
 */
export function formatMissions(input: MissionsInput, limit: number): string {
	const rows = missionsOrdered(input.rows);
	const count = missionsCounted(rows, input.now);
	const from = input.now - MISSION_WINDOW_MS;
	const { day } = count;
	const on = `  on ${dayOf(dayCounted(input.now).from)} (UTC)`;
	const head = [
		`Missions with spend from ${minuteOf(from)} to ${minuteOf(input.now)}, against what each landed that is live`,
		...heldSaid(input),
		`  ${count.missions} missions spent ${money(count.here + count.said)}: ${money(count.here)} in this machine's logs, ${money(count.said)} as sessions on other machines said it`,
		`  nothing live: ${count.nothingLive.missions} missions, ${money(count.nothingLive.spent)}`,
		`  rows this machine's record is the whole of: ${count.whole} of ${count.missions}, with what each hypha's other machines wrote beside it; a row «in part» says why, as sessions on a machine that is gone, and may have landed more than it says`,
		...(input.unplaced > 0
			? [
					`  rows that name an asker or a maker no hypha here answers to, or that sit in a loop: ${input.unplaced}`,
				]
			: []),
		...(input.unnamed > 0
			? [`  spend whose session named no mission: ${money(input.unnamed)}`]
			: []),
		day.missions === 0
			? `${on}: no mission spent`
			: `${on}: ${day.missions} missions spent ${money(day.spent)}; this machine's record is the whole of ${day.whole} of them; nothing live in seven days: ${day.nothingLive.missions} of them, ${money(day.nothingLive.spent)}`,
	];
	const shown = rows.slice(0, Math.max(0, limit));
	const dry = shown.filter((row) => row.live.length === 0);
	const wet = shown.filter((row) => row.live.length > 0);
	const left = rows.length - shown.length;
	return [
		...head,
		...(dry.length > 0 ? ["", "Nothing live", ...dry.flatMap(rowSaid)] : []),
		...(wet.length > 0 ? ["", "Something live", ...wet.flatMap(rowSaid)] : []),
		...(left > 0 ? ["", `${left} more, ask for a larger limit`] : []),
	].join("\n");
}
