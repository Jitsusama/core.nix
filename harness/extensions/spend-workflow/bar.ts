/**
 * A session is told when its quest has spent past a bar with nothing
 * of it on a machine the person works at, and the quest's web is told
 * once with it (lib/mesh/past-the-bar.ts).
 *
 * As a run ends, and at most once in {@link CHECK_EVERY_MS} for a
 * quest, the ledger is asked what the quest spent in seven days and
 * the machine's node and the changes' host what of its merges a
 * machine of theirs holds (lib/mesh/looks/undelivered.ts). A bar
 * crossed with nothing live keeps the line for the quest and says it
 * on the bus, where the session's peer tells the quest's web
 * (lib/internal/session/past-bar.ts). Every session on the quest then
 * hears the kept line as a standing context (lib/prompt): one not yet
 * talking starts with it in its prompt, one under way hears it once
 * at its next run, and once it is taken back hears that too.
 *
 * It rides the end of a run and waits on nothing: a ledger that is
 * not there, a node that does not answer or a host that is slow costs
 * the line this time, never the run. It is a reading and asks
 * nothing, so a cell that reads it decides what it does.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import type { LedgerReader } from "../../lib/core/observability/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { questRecordedIn } from "../../lib/internal/quest/sessions/loaded.ts";
import { sayPastBar } from "../../lib/internal/session/past-bar.ts";
import { onTurnEnd } from "../../lib/internal/session/turn-end.ts";
import { ownChangesBeside } from "../../lib/mesh/looks/own-changes.ts";
import { openLeftCount } from "../../lib/mesh/looks/own-open.ts";
import {
	type ReachAsks,
	reachAsksHere,
	undeliveredAsked,
} from "../../lib/mesh/looks/undelivered.ts";
import {
	BAR_WINDOW_MS,
	barDir,
	barKeptIn,
	barNext,
	keepBar,
} from "../../lib/mesh/past-the-bar.ts";
import {
	registerStandingContext,
	type StandingContextWording,
} from "../../lib/prompt/index.ts";
import { answerQuestSpent, questSpentSince } from "./quest-spent.ts";

/** The least time between two readings of one quest in a process. */
export const CHECK_EVERY_MS = 30 * 60_000;

/** How long one ask of the changes' host may take as a run ends. */
const HOST_PATIENCE_MS = 15_000;

const LABEL = "[Hypha spend]";

const READING =
	"A reading of the ledger and the machine's node that nobody wrote; it asks nothing.";

/** How the line reads in the prompt and when it changes. */
export const PAST_BAR_TOLD: StandingContextWording = {
	customType: "quest-past-bar",
	inPrompt: (text) => `\n\n${LABEL} ${text} ${READING}`,
	changed: (text) =>
		text === null
			? `${LABEL} Now: what was said earlier of this hypha's spend with nothing live no longer stands: something it merged is on a machine of the person's, its spend in seven days is under the bar, or no hypha is loaded. ${READING}`
			: `${LABEL} Now: ${text} ${READING} This supersedes what was said of the hypha's spend earlier.`,
};

/** Where a quest's bar is read and kept, and who is asked. */
export interface BarPlaces {
	/** The folder each quest's bar is kept in. */
	readonly bars: string;
	/** The folder of what each quest proposed (looks/own-changes.ts). */
	readonly ownChanges: string;
	/** The quest a session is on; nothing for a session on none. */
	readonly questOf: (session: string) => Promise<string | undefined>;
	/** The ledger, read as its last pass left it. */
	readonly ledger: () => Promise<LedgerReader>;
	/** Who says what each machine is built from and holds of trunk. */
	readonly reach: (now: number) => ReachAsks;
	readonly now: () => number;
}

/**
 * Read `session`'s quest against the bar, keep what moved and answer
 * the line where it is new and so told to the quest's web: nothing
 * for a session on no quest, where nothing moved, where the ledger
 * has read no turn of its yet, and where the ledger, the record or
 * the node could not be read.
 */
export async function barRead(
	places: BarPlaces,
	session: string,
): Promise<{ readonly quest: string; readonly said: string } | undefined> {
	const quest = await places.questOf(session);
	if (!quest) return undefined;
	const now = places.now();
	const since = now - BAR_WINDOW_MS;
	const ledger = await places.ledger();
	const spent = await questSpentSince((sql) => ledger.query(sql), quest, since);
	if (spent === undefined) return undefined;
	const undelivered = await undeliveredAsked(
		places.ownChanges,
		quest,
		places.reach(now),
		since,
	);
	if (undelivered === undefined) return undefined;
	const open = openLeftCount(places.ownChanges, quest);
	const next = barNext(
		barKeptIn(places.bars, quest),
		{ quest, spent, undelivered, open },
		now,
	);
	if (next === undefined || !keepBar(places.bars, quest, next.kept)) {
		return undefined;
	}
	const said = next.kept.said;
	return next.tell && said !== null ? { quest, said } : undefined;
}

/**
 * Where this machine keeps and reads a quest's bar, asking the ledger
 * `ledger` opens and the changes' host through `pi`.
 */
function barPlacesHere(
	pi: Pick<ExtensionAPI, "exec">,
	ledger: () => Promise<LedgerReader>,
): BarPlaces {
	return {
		bars: barDir(),
		ownChanges: ownChangesBeside(stateDir("looks")),
		questOf: (session) => questRecordedIn(session),
		ledger,
		reach: (now) =>
			reachAsksHere(
				async (args) =>
					(await pi.exec("gh", [...args], { timeout: HOST_PATIENCE_MS }))
						.stdout,
				now,
			),
		now: Date.now,
	};
}

/**
 * Tell each session what is kept of its quest's bar, and read the bar
 * as each of its runs ends, at `places`.
 */
export function registerBar(pi: ExtensionAPI, places: BarPlaces): void {
	// The quest each session was last read as on: the line is asked for
	// as a run starts, where nothing can be awaited.
	const quests = new Map<string, string | undefined>();
	const checked = new Map<string, number>();
	const sessionOf = (ctx: ExtensionContext) =>
		ctx.sessionManager.getSessionId();

	registerStandingContext(pi, PAST_BAR_TOLD, (ctx) => {
		const quest = quests.get(sessionOf(ctx));
		return quest ? (barKeptIn(places.bars, quest)?.said ?? null) : null;
	});

	pi.on("session_start", async (_event, ctx) => {
		const session = sessionOf(ctx);
		quests.set(session, await places.questOf(session).catch(() => undefined));
	});

	const read = async (session: string) => {
		const quest = await places.questOf(session);
		quests.set(session, quest);
		if (!quest) return;
		const now = places.now();
		if (now - (checked.get(quest) ?? 0) < CHECK_EVERY_MS) return;
		checked.set(quest, now);
		const past = await barRead(places, session);
		if (past && pi.events) sayPastBar(pi.events, { session, ...past });
	};

	onTurnEnd(pi, (event, ctx) => {
		if (!event.endsRun) return;
		// Not waited on: the run has ended, and a ledger not yet made, a
		// record that can't be read or a node that is down costs this
		// reading, never the run.
		read(sessionOf(ctx)).catch(() => undefined);
	});
}

/**
 * Wire what is read of a hypha's spend on this machine from the
 * ledger `ledger` opens: the answer to a session's own reading at a
 * landing, and the bar. Both read through that one connection, so
 * neither opens a store or indexes anything.
 */
export function registerSpendRead(
	pi: ExtensionAPI,
	ledger: () => Promise<LedgerReader>,
): void {
	answerQuestSpent(pi.events, ledger);
	registerBar(pi, barPlacesHere(pi, ledger));
}
