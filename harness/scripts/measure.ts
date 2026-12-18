/**
 * The measure, run with no pi session, as a timer does: the `spend`
 * tool's audit and the learning sensor's count, written as one report.
 *
 * It measures a day unless `--week` asks for a week. A day's audit
 * holds the last 24 hours against the 24 before: spend, cache
 * rewrites, the always-on context each repository pays for, the tools
 * that failed most and how much of the quest files sessions read. Then
 * come the turns that made one tool call, a row a day for the week,
 * each tool declared against whether it was called that day, what
 * each line said into the void cost to route, what each quest spent
 * in seven days against what it landed that is live (missions.ts),
 * on a day's measure the context found through the network against
 * the context questions put to a hub (context-count.ts),
 * and what this machine's idle cells and their wakes cost on the UTC
 * day before. Its
 * sensor counts the refusals, guard blocks and habits that recurred
 * over the last seven days, day by day, so a harness change shows as
 * a bend in the days after it lands rather than a week later. A
 * day's measure ends with the runs this machine's mycelium node began
 * the UTC day before, by the pair of machines each was asked from and
 * ran on, and each reason one failed or was refused, and last how
 * many cells a cell started that day, by the hyphae the machine
 * keeps, and how many of them on the telling that a session's work
 * had outgrown one cell (splits-on-sign.ts), then that day's
 * overlaps between cells: the hyphae sessions were told they share
 * and whether each said what it holds, who found what was settled and
 * how long it took (overlaps-day.ts), and after it how many of
 * that day's recalls here named a record another machine keeps, with
 * how long this machine's node took over each (recalls-elsewhere.ts),
 * and what that day's sessions were told of their own record, judged
 * against the bars that telling is held to (readings-day.ts), then
 * the strains of the mycelium's own this machine's sessions sensed
 * that day and what came of each (strains-of-realm.ts).
 * It then writes the counts a run asked from another machine may
 * read, a file a section, into the `counts` folder of the package's
 * state, and says which it wrote and which it left out
 * (counts-shared.ts). Run by its timer, a day's measure then ends
 * on the realm's waits on one named cell or machine for that day
 * and the asks that reached the person on it, each machine its node
 * lists as ready asked for its own count (waits-of-realm.ts,
 * asks-of-realm.ts). A
 * week's measure is the audit's week and the sensor over the same
 * seven days, by ISO week.
 *
 * Right after the audit either says how many live cells say what
 * they are for, beside the lines typed asking one (purpose-count.ts).
 *
 * It indexes the session logs into the ledger first, as the tool
 * does before it answers, under the keepers' lease, then reads the
 * ledger read-only. When a pass in a session holds the lease, it waits
 * up to ten minutes for it, then skips the indexing and reads what that
 * pass has written so far. The one
 * thing a session would add, which tools load on demand, is left
 * out, since only a running pi knows.
 *
 * Before the sensor come the waits this machine's sessions said on one
 * named cell or machine over the last seven days, a row a day
 * (`waits-on-one.ts`).
 *
 * Where this machine's node lists machines, the report also holds
 * those whose node is more than an hour behind the newest build a
 * machine runs, as they stand when the measure is made, after the
 * one-call turns (`behind-green.ts`).
 *
 * Either measure also holds, before what the void cost, the asks
 * that reached the person over the last seven days, day by day, by
 * what he did with each (ask-sensor.ts).
 *
 * Before what the void cost, either measure says the calls this
 * machine's sessions had refused or failed over the seven whole days
 * before, a row a day, with how many went sore and how many of those
 * a session put to the network (`own-pain.ts`).
 *
 * Just before the idle cells a day's measure says what each
 * receptor of this machine's mycelium nodes fed its cells: how many
 * cells sense each source and how often one was told of a change
 * (`receptors-fed.ts`).
 *
 * After the sensor a day's measure says what the mesh took of each
 * cell's hours the UTC day before: the most one cell heard in an hour,
 * the cell-hours over a bar, what was handed over that bears on
 * nothing the cell holds, and the busiest five's share of talk, by
 * this machine's logs and by the presences it holds (`cell-load.ts`),
 * then what the most-addressed cells were sent that day, by what it
 * asks of them, and how much of the day a program wrote
 * (`talk-sorted.ts`), which hyphae a cell is on stand with no
 * end, as keeper, owner or lead (`hyphae-standing.ts`), and how many
 * lines he typed that day asked a cell where it stands, what holds it
 * or what it is for (`asks-of-cells.ts`).
 *
 * The report goes to the `measure` folder of the package's state
 * directory, named for the day it ends (`-week` added for a week),
 * unless `--out` names a file. The path is printed.
 *
 * Node runs it as it stands, stripping the types; the project's
 * tsconfig refuses the syntax stripping can't take, so it stays so:
 *
 *   node scripts/measure.ts [--week] [--out <file>] [--top N]
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { formatAudit, type Span } from "../extensions/spend-workflow/audit.ts";
import { gatherAudit } from "../extensions/spend-workflow/audit-input.ts";
import {
	indexSessionLogs,
	PASS_STOPPED,
	sessionsDir,
} from "../extensions/spend-workflow/indexer.ts";
import {
	claimLease,
	readStamp,
	stampedPass,
} from "../extensions/spend-workflow/keeper.ts";
import {
	openLedgerReader,
	openTurnStore,
} from "../lib/core/observability/index.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { toldLedgerTools } from "../lib/ledger/index.ts";
import { renderReport as renderAsks, senseAsks } from "./ask-sensor.ts";
import { askedOfDay, askedRealmSection } from "./asks-of-cells.ts";
import { asksOffered, asksRealmSection } from "./asks-of-realm.ts";
import { type Ask, ask, section as behindGreen } from "./behind-green.ts";
import { loadSection } from "./cell-load.ts";
import { contextSection } from "./context-count.ts";
import { type Counted, type LeftOut, shareCounts } from "./counts-shared.ts";
import { declaredCalled, formatDeclaredCalled } from "./declared-called.ts";
import { standingOfDay } from "./hyphae-standing.ts";
import { countHere, formatIdleCells } from "./idle-cells.ts";
import { renderReport, sense } from "./learning-sensor.ts";
import { missionsSection } from "./missions.ts";
import { formatOneCall, oneCallTurns } from "./one-call.ts";
import { overlapsSection } from "./overlaps-day.ts";
import { painsSection } from "./own-pain.ts";
import { formatPurposeCount, purposeCountHere } from "./purpose-count.ts";
import { toldOfDay } from "./readings-day.ts";
import { recallsSection } from "./recalls-elsewhere.ts";
import { receptorsSection } from "./receptors-fed.ts";
import { runsOfDay } from "./runs-by-pair.ts";
import { lastWholeDay, splitsSection } from "./splits-on-sign.ts";
import { strainsOfDay, strainsRealmSection } from "./strains-of-realm.ts";
import { talkOfDay } from "./talk-sorted.ts";
import { formatVoidCost, voidCost } from "./void-cost.ts";
import { realmSection } from "./waits-of-realm.ts";
import { waitsOfSpan } from "./waits-on-one.ts";
import { leftOfDay } from "./what-left.ts";

/** How far back a day's sensor looks, so each day reads beside six more. */
const SENSED_DAYS = 7;
const DAY_MS = 86_400_000;

/**
 * How long a measure waits for a pass in a session to finish before it
 * reads the ledger as that pass leaves it: most passes take seconds,
 * and a backlog's took 24 minutes on 25 November.
 */
const LEASE_WAIT_MS = 10 * 60_000;

/** How often a waiting measure looks whether the lease is free. */
const LEASE_LOOK_MS = 15_000;

/** Write the span's report and answer where it went. */
export async function measure(opts: {
	now: number;
	span: Span;
	out?: string;
	top?: number;
	/**
	 * What asks this machine's node and git for the nodes behind; the
	 * section is left out unless given, so a measure made for its other
	 * figures waits on no machine.
	 */
	nodes?: Ask;
	/**
	 * What reads a day's waits on one named cell or machine from every
	 * machine of the realm; a day's measure ends on it only where given,
	 * so a measure made for its other figures asks no machine a run.
	 */
	realm?: (day: string) => Promise<string>;
	/** How long to wait for a pass holding the lease; ten minutes unless given. */
	leaseWaitMs?: number;
	/** How often to look whether the lease is free; fifteen seconds unless given. */
	leaseLookMs?: number;
}): Promise<string> {
	const ledgerDir = stateDir("observability");
	mkdirSync(ledgerDir, { recursive: true });
	const ledger = join(ledgerDir, "ledger.db");
	// Under the keepers' lease, or not at all: a keeper's pass holds the
	// ledger's write lock for minutes, and a measure indexing beside it
	// met that lock on every try (25 November). Behind a pass under way
	// it waits a while for that pass, then reads the ledger as it
	// stands.
	const lost = new AbortController();
	const release = await leaseWithin(
		ledgerDir,
		opts.leaseWaitMs ?? LEASE_WAIT_MS,
		opts.leaseLookMs ?? LEASE_LOOK_MS,
		() => lost.abort(),
	);
	let passed = false;
	if (release !== undefined) {
		try {
			const store = await openTurnStore(ledger);
			try {
				await stampedPass(ledgerDir, "measure", () =>
					indexSessionLogs(
						store,
						join(ledgerDir, "ledger-watermarks.json"),
						undefined,
						lost.signal,
						toldLedgerTools().relays,
					),
				);
				passed = true;
			} catch (error) {
				// A pass that lost the lease stopped so as not to write beside
				// the one that took it; the figures stand as that one leaves
				// them, which the report says. Any other failure is the run's.
				if (!(error instanceof Error && error.message === PASS_STOPPED)) {
					throw error;
				}
			} finally {
				await store.close();
			}
		} finally {
			release();
		}
	}
	const indexed = passed ? undefined : unindexedSaid(readStamp(ledgerDir));
	const behind =
		opts.nodes === undefined
			? undefined
			: (await behindGreen({ now: opts.now, ask: opts.nodes })).replace(
					/^#/gm,
					"##",
				);
	const reader = await openLedgerReader(ledger);
	let audit: string;
	let oneCall: string;
	let declared: string;
	let theVoid: string;
	let missions: string;
	let start: number;
	let from: string;
	let to: string;
	try {
		const query = async (sql: string) => (await reader.query(sql)).rows;
		const input = await gatherAudit(query, {
			now: opts.now,
			span: opts.span,
			sessionsDir: sessionsDir(),
		});
		audit = formatAudit(input, opts.top ?? 12);
		oneCall = formatOneCall(await oneCallTurns(query, opts.now));
		declared = formatDeclaredCalled(await declaredCalled(query, opts.now));
		theVoid = formatVoidCost(await voidCost(voidDay, query, opts.now));
		missions = await missionsSection(query, opts.now, opts.top ?? 12);
		start = Date.parse(input.period.from);
		from = input.period.from.slice(0, 10);
		to = input.period.to.slice(0, 10);
	} finally {
		await reader.close();
	}
	// The asks that reached the person, a row a day, so a change to how a
	// session asks shows the day after it lands on the machine.
	const asks = senseAsks(opts.now, SENSED_DAYS).days;
	const asked = renderAsks(asks).replace(/^#/gm, "##");
	// A week senses the audit's seven days to the minute; a day senses
	// the seven days before it, day by day.
	const sensedFrom =
		opts.span === "week" ? start : opts.now - SENSED_DAYS * DAY_MS;
	const { groups, active } = sense(sensedFrom, opts.span);
	const sensed = renderReport(groups, active, {
		since: new Date(sensedFrom).toISOString().slice(0, 10),
		top: opts.top ?? 20,
	}).replace(/^#/gm, "##");
	const idle = await idleSection(
		new Date(opts.now - DAY_MS).toISOString().slice(0, 10),
		opts.now,
	);
	const waits = waitsOfSpan(opts.now, SENSED_DAYS, lastWholeDay(opts.now));
	const title =
		opts.span === "week"
			? `# Weekly Measure, ${from} to ${to}`
			: `# Daily Measure, ${to}`;
	const report = [
		title,
		"",
		"## Audit",
		"",
		...(indexed === undefined ? [] : [indexed, ""]),
		audit.trimEnd(),
		"",
		await purposeSection(opts.now),
		"",
		oneCall.trimEnd(),
		"",
		...(behind === undefined ? [] : [behind.trimEnd(), ""]),
		declared.trimEnd(),
		"",
		asked.trimEnd(),
		"",
		(await painsSection(opts.now, SENSED_DAYS)).trimEnd(),
		"",
		theVoid.trimEnd(),
		"",
		missions.trimEnd(),
		"",
		...(opts.span === "day" ? [receptorsSection(opts.now).trimEnd(), ""] : []),
		...(opts.span === "day"
			? [contextSection(lastWholeDay(opts.now)).trimEnd(), ""]
			: []),
		idle.trimEnd(),
		"",
		waits.section.trimEnd(),
		"",
		sensed.trimEnd(),
		"",
		...(opts.span === "day"
			? await daysEnd(
					opts.now,
					[waits.counted, asksOffered(asks, lastWholeDay(opts.now))],
					opts.realm,
				)
			: []),
	].join("\n");
	const name = opts.span === "week" ? `${to}-week.md` : `${to}.md`;
	const out = opts.out ?? join(stateDir("measure"), name);
	mkdirSync(dirname(out), { recursive: true });
	writeFileSync(out, report);
	return out;
}

/**
 * What a day's measure ends on: each cell's load, what the busiest
 * cells were sent, the hyphae that stand with no end, the lines that
 * asked a cell where it stands, the runs across machines, what each node's judge let leave the machine, the cells
 * started, the overlaps between cells, the recalls that named a record another machine keeps,
 * what sessions were told of their own record, the strains sensed here,
 * and the counts written where a run from another machine may read
 * them, each section offered there by the count it is of: `above`
 * are the waits on one named cell or machine and the asks that
 * reached the person, counted further up. Where `realm` is given it
 * ends on the realm's day, read after this machine's own counts are
 * written, so its own day is among them.
 */
async function daysEnd(
	now: number,
	above: readonly (Counted | LeftOut)[],
	realm?: (day: string) => Promise<string>,
): Promise<string[]> {
	const day = lastWholeDay(now);
	const runs = runsOfDay(now);
	const left = leftOfDay(day);
	const talk = talkOfDay(day);
	const told = toldOfDay(day);
	const standing = await standingOfDay(day, { now });
	const asked = askedOfDay(day);
	const strains = strainsOfDay(day);
	return [
		(await loadSection(now)).trimEnd(),
		"",
		talk.section.trimEnd(),
		"",
		standing.section.trimEnd(),
		"",
		asked.section.trimEnd(),
		"",
		runs.section.trimEnd(),
		"",
		left.section.trimEnd(),
		"",
		splitsSection(day).trimEnd(),
		"",
		overlapsSection(day).trimEnd(),
		"",
		recallsSection(day).trimEnd(),
		"",
		told.section.trimEnd(),
		"",
		strains.section.trimEnd(),
		"",
		shareCounts(
			day,
			[
				runs.counted,
				left.counted,
				talk.counted,
				standing.counted,
				asked.counted,
				told.counted,
				strains.counted,
				...above,
			],
			runs.machines,
		).trimEnd(),
		"",
		...(realm === undefined ? [] : [(await realm(day)).trimEnd(), ""]),
	];
}

/** The keepers' lease, once it frees within `waitMs`, or undefined. */
/**
 * The idle cells' section for `day`. A count that throws says so in
 * the section's place: the audit above it is already gathered, and a
 * day's report is worth more than one section of it.
 */
export async function idleSection(
	day: string,
	now: number,
	count: typeof countHere = countHere,
): Promise<string> {
	try {
		return formatIdleCells(await count(day, now));
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `## Idle Cells\n\nNot counted for ${day}: ${why}\n`;
	}
}

async function leaseWithin(
	dir: string,
	waitMs: number,
	lookMs: number,
	lost: () => void,
): Promise<(() => void) | undefined> {
	const until = Date.now() + waitMs;
	for (;;) {
		const release = claimLease(
			dir,
			Date.now(),
			undefined,
			undefined,
			undefined,
			lost,
		);
		if (release !== undefined || Date.now() >= until) return release;
		await new Promise((looked) =>
			setTimeout(looked, Math.min(lookMs, until - Date.now())),
		);
	}
}

/**
 * The section on what cells are for, of the day before `until` in a
 * week's report as in a day's; or a sentence where it could not be
 * counted, since it is read after every other section is made and a
 * count that throws must not lose them.
 */
async function purposeSection(until: number): Promise<string> {
	try {
		return formatPurposeCount(await purposeCountHere(until)).trimEnd();
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `## What Cells Are For\n\nThe cells could not be counted: ${why}`;
	}
}

/**
 * What a measure that couldn't index says of the figures it read: a
 * pass in a session held the ledger, so they stand as the last pass
 * left them.
 */
export function unindexedSaid(stamp: ReturnType<typeof readStamp>): string {
	const last =
		stamp === undefined
			? "no pass has stamped the ledger yet"
			: `the last pass ended at ${stamp.at}${stamp.ok ? "" : `, failed: ${JSON.stringify(stamp.error ?? "no reason given")}`}`;
	return `A pass in a session held the ledger, so this measure didn't index the logs; its figures stand as that pass leaves them (${last}).`;
}

/** The void's day file for `date`, kept in the user's state folder, if it wrote one. */
function voidDay(date: string): string | undefined {
	const state =
		process.env.XDG_STATE_HOME || join(homedir(), ".local", "state");
	const path = join(state, "void", `${date}.md`);
	return existsSync(path) ? readFileSync(path, "utf8") : undefined;
}

/** How many times a measure meeting a locked ledger is run in all. */
export const BUSY_TRIES = 5;

/** How long the first wait after a locked ledger is; each next is longer. */
const BUSY_WAIT_MS = 30_000;

/** Whether an error is SQLite saying another connection holds the lock. */
function isBusy(error: unknown): boolean {
	return (
		typeof error === "object" &&
		error !== null &&
		"code" in error &&
		(error.code === "SQLITE_BUSY" || error.code === "SQLITE_LOCKED")
	);
}

/**
 * Run `attempt`, and again after a wait when the ledger was locked, up
 * to {@link BUSY_TRIES} runs. A session indexing its log can hold the
 * ledger's write lock past the busy timeout, which killed the daily
 * measure on 8 November 2026 with no report for the day. Running again
 * is safe: indexing skips what the ledger holds and resumes from its
 * watermarks. Any other error, or a lock that outlasts every wait, is
 * thrown.
 */
export async function whileBusy<T>(
	attempt: () => Promise<T>,
	wait: (ms: number) => Promise<void> = (ms) =>
		new Promise((done) => setTimeout(done, ms)),
): Promise<T> {
	for (let run = 1; ; run++) {
		try {
			return await attempt();
		} catch (error) {
			if (!isBusy(error) || run >= BUSY_TRIES) throw error;
			const ms = BUSY_WAIT_MS * run;
			console.error(
				`The ledger was locked (run ${run} of ${BUSY_TRIES}); trying again in ${ms / 1000} s.`,
			);
			await wait(ms);
		}
	}
}

const USAGE =
	"Usage: node scripts/measure.ts [--week] [--out <file>] [--top N]";

/**
 * What in `args` is not an option the script takes, or the value one
 * needs, so a mistyped run is refused rather than run as a full
 * measure.
 */
export function strayArguments(args: readonly string[]): string[] {
	const stray: string[] = [];
	for (let i = 0; i < args.length; i++) {
		const arg = args[i] ?? "";
		const value = args[i + 1];
		if (arg === "--week") continue;
		if (
			(arg === "--out" || arg === "--top") &&
			value &&
			!value.startsWith("--")
		) {
			i++;
		} else stray.push(arg);
	}
	return stray;
}

/**
 * The realm's `day`, each count read from every machine: the waits
 * on one named cell or machine, the asks that reached the person,
 * his lines that asked a cell where it stands, then the strains each
 * machine's sessions sensed.
 */
async function realmOfDay(day: string): Promise<string> {
	const waits = await realmSection(day);
	const asks = await asksRealmSection(day);
	const asked = await askedRealmSection(day);
	return `${waits.trimEnd()}\n\n${asks.trimEnd()}\n\n${asked.trimEnd()}\n\n${await strainsRealmSection(day)}`;
}

async function main(): Promise<void> {
	const args = process.argv.slice(2);
	const stray = strayArguments(args);
	if (stray.length > 0) {
		console.error(`Not an option this takes: ${stray.join(" ")}\n${USAGE}`);
		process.exit(2);
	}
	const option = (name: string) => {
		const index = args.indexOf(name);
		return index >= 0 ? args[index + 1] : undefined;
	};
	const span: Span = args.includes("--week") ? "week" : "day";
	const top = option("--top");
	const out = await whileBusy(() =>
		measure({
			now: Date.now(),
			span,
			nodes: ask,
			realm: realmOfDay,
			...(option("--out") ? { out: option("--out") } : {}),
			...(top ? { top: Number(top) } : {}),
		}),
	);
	console.log(
		`Wrote the ${span === "week" ? "weekly" : "daily"} measure to ${out}.`,
	);
}

if (import.meta.main) {
	await main();
}
