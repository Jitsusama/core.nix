/**
 * Asking their hosts how the changes a quest's sessions proposed stand,
 * so the count on the quest's strip moves with no session's turn
 * (lib/mesh/looks/own-landed.ts keeps what is read and says why).
 *
 * The looks clock asks each minute, and one session a quest asks at
 * most every few minutes: GitHub in one query, every other host through
 * the review provider that claims the change's URL. A landing a session
 * of the quest says is asked of at once, whoever's turn it is, so the
 * count moves as the change merges; a quest is asked about by one ask
 * at a time here, and a landing heard meanwhile has it asked about
 * once more as that one ends. A host that can't be asked now leaves
 * how its changes stood, and keeps beside each why it gave no answer,
 * so the count says how many went unanswered and the record says why.
 *
 * The same read is where a merge made by any road is heard, so a
 * change found on trunk that nobody said landed is said here, once
 * (lib/mesh/looks/untold.ts says how each is judged). Only a change
 * this machine's own tools proposed is so said: one another machine's
 * sessions proposed is that machine's to say.
 *
 * And as an ask ends, the quest's changes are shared with its other
 * machines (lib/mesh/looks/changes-shared.ts): this machine's written
 * beside the quest's record, theirs read from it, every few minutes a
 * quest and at once when a landing was heard or a change proposed. The
 * changes they said are then asked of with this machine's own.
 */

import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { resolveReference } from "../../../lib/core/review/index.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { sayLanded } from "../../../lib/internal/session/landings.ts";
import {
	dropNote,
	noteOf,
} from "../../../lib/internal/session/queued-notes.ts";
import { loadedQuest } from "../../../lib/mesh/address.ts";
import { landingKept } from "../../../lib/mesh/landing-history.ts";
import { cameBy } from "../../../lib/mesh/looks/carried.ts";
import {
	shareEveryQuests,
	shareQuestChanges,
} from "../../../lib/mesh/looks/changes-shared.ts";
import { takeTurnToAsk } from "../../../lib/mesh/looks/github.ts";
import {
	ownChangesBeside,
	ownerFolder,
	proposingQuest,
} from "../../../lib/mesh/looks/own-changes.ts";
import {
	changesKeptHere,
	type Due,
	dueToAsk,
	keepStands,
	keepUnanswered,
	NO_ANSWER,
	ownChanges,
	ownQueryFor,
	type Stands,
	saidStands,
	standsFrom,
	standsOf,
} from "../../../lib/mesh/looks/own-landed.ts";
import {
	judge,
	keepByFault,
	keepJudged,
	type Landed,
	refOf,
	toJudge,
	untoldTelling,
	wentByFault,
} from "../../../lib/mesh/looks/untold.ts";
import { hostedChangeOf } from "./looks.ts";
import type { MeshState } from "./mesh.ts";

/** How long one ask of GitHub about a quest's changes may take. */
const OWN_ASK_TIMEOUT_MS = 30_000;

/** What a host other than GitHub said of a change, or none where nothing claims it. */
export type HostedOf = (url: string) => Promise<
	| {
			readonly state: Stands["state"];
			readonly base?: string;
			readonly head?: string;
			readonly title?: string;
			readonly mergeCommit?: string;
	  }
	| undefined
>;

/** One ask about a quest's own changes. */
export interface OwnAsk {
	readonly pi: Pick<ExtensionAPI, "exec">;
	/** Where the records of what each quest proposed are kept. */
	readonly dir: string;
	readonly quest: string;
	/** The session asking. */
	readonly session: string;
	readonly now?: number;
	/** Ask whoever's turn it is, as when a change of the quest's just landed. */
	readonly whoeversTurn?: boolean;
	/** How another host is read; the review providers, unless a test says. */
	readonly hosted?: HostedOf;
}

/**
 * Ask the hosts of `quest`'s changes that are due how each stands,
 * when it's this session's turn, and keep what they say. With nothing
 * due, nobody is asked and no turn is taken.
 */
export async function askAboutOwnChanges(ask: OwnAsk): Promise<void> {
	try {
		const now = ask.now ?? Date.now();
		const due = dueToAsk(ownChanges(ask.dir, ask.quest), now);
		if (due.pulls.length === 0 && due.elsewhere.length === 0) return;
		const folder = ownerFolder(ask.dir, ask.quest);
		if (!takeTurnToAsk(folder, ask.session, now) && !ask.whoeversTurn) return;
		await Promise.all([
			askGitHub(ask.pi, due.pulls, now),
			askElsewhere(ask.hosted ?? hostedChangeOf, due.elsewhere, now),
		]);
	} catch {
		// The record unreadable or unwritable now: asked again next turn.
	}
}

/** Why an ask failed, in a line. */
function whyFailed(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** Keep that none of `changes` was answered for at the ask begun `now`. */
function noneAnswered(
	changes: readonly { readonly file: string }[],
	now: number,
	why: string,
): void {
	for (const change of changes) {
		try {
			keepUnanswered(change, now, why);
		} catch {
			// Unwritable now: asked again next turn.
		}
	}
}

/** Ask GitHub, in one query, how the quest's pull requests stand. */
async function askGitHub(
	pi: Pick<ExtensionAPI, "exec">,
	pulls: Due["pulls"],
	now: number,
): Promise<void> {
	if (pulls.length === 0) return;
	let said: unknown;
	try {
		const ran = await pi.exec(
			"gh",
			[
				"api",
				"graphql",
				// The query names pull requests of github.com alone, whatever
				// host gh would otherwise ask.
				"--hostname",
				"github.com",
				"-f",
				`query=${ownQueryFor(pulls.map((one) => one.pull))}`,
			],
			{ timeout: OWN_ASK_TIMEOUT_MS },
		);
		// Not on its exit: one pull request GitHub can't find makes gh
		// exit 1 with the others' answers still in its data.
		if (ran.stdout.trim() === "") {
			noneAnswered(pulls, now, ran.stderr.trim() || NO_ANSWER);
			return;
		}
		said = JSON.parse(ran.stdout);
	} catch (error) {
		// GitHub unreachable or its answer unreadable: asked again later.
		noneAnswered(pulls, now, whyFailed(error));
		return;
	}
	const read = standsFrom(pulls.length, said, now);
	pulls.forEach((change, at) => {
		const answered = read[at];
		if (answered === undefined) return;
		try {
			if (saidStands(answered)) keepStands(change, answered);
			else keepUnanswered(change, now, answered.why);
		} catch {
			// Unwritable now: asked again next turn.
		}
	});
}

/** Ask each other host, a change at a time, how the quest's changes stand. */
async function askElsewhere(
	hosted: HostedOf,
	changes: Due["elsewhere"],
	now: number,
): Promise<void> {
	const answers = await Promise.allSettled(
		changes.map((change) => hosted(change.url)),
	);
	changes.forEach((change, at) => {
		const answer = answers[at];
		try {
			if (answer?.status === "fulfilled" && answer.value !== undefined) {
				keepStands(change, standsOf(answer.value, now));
			} else {
				keepUnanswered(
					change,
					now,
					answer?.status === "rejected" ? whyFailed(answer.reason) : NO_ANSWER,
				);
			}
		} catch {
			// Unwritable now: asked again next turn.
		}
	});
}

/** How long a quest's changes go between two passes that share them. */
export const SHARE_EVERY_MS = 5 * 60_000;

/** When this process last shared each quest's changes, by its folder. */
const SHARED_AT = new Map<string, number>();

/**
 * Share `quest`'s changes with its other machines, where this machine
 * keeps what its quests proposed: its own written beside the quest's
 * record and theirs taken in, once in {@link SHARE_EVERY_MS} a quest
 * unless `atOnce`. The first pass on the clock of a UTC day on the
 * machine is made over every quest it keeps changes for, so what a
 * quest with no session left here proposed goes too; a pass made at
 * once, as a proposal ends, never waits on that.
 */
export function shareThisQuests(
	m: Pick<MeshState, "paths">,
	quest: string,
	atOnce = false,
	now: number = Date.now(),
	machine: string = thisMachine(),
): void {
	if (!m.paths.looks || !m.paths.quests) return;
	const { quests } = m.paths;
	const questDir = join(quests, quest);
	const last = SHARED_AT.get(questDir);
	if (!atOnce && last !== undefined && now - last < SHARE_EVERY_MS) return;
	SHARED_AT.set(questDir, now);
	const ownChanges = ownChangesBeside(m.paths.looks);
	try {
		if (!atOnce) shareEveryQuests({ ownChanges, quests, machine, now });
		shareQuestChanges({
			ownChanges,
			questDir,
			quest,
			machine,
			now,
			ran: true,
		});
	} catch {
		// A record unreadable now: shared at a later pass.
	}
}

/**
 * Ask about the changes of the quest this session is on, where it is on
 * one and this machine keeps what its quests proposed. One ask a quest
 * runs at a time: a landing heard while one runs is asked about once
 * more as it ends, however many were heard, and a clock's tick then is
 * left to the next.
 */
export function askAboutThisQuests(
	m: Pick<MeshState, "pi" | "paths" | "ownAsks">,
	session: string,
	whoeversTurn = false,
	asking: (ask: OwnAsk) => Promise<void> = askAboutOwnChanges,
): void {
	if (!m.paths.looks) return;
	const quest = loadedQuest(session, m.paths.sessions);
	if (!quest) return;
	m.ownAsks ??= new Map();
	const asks = m.ownAsks;
	const under = asks.get(quest);
	if (under) {
		under.again ||= whoeversTurn;
		return;
	}
	const mine = { again: false };
	asks.set(quest, mine);
	const dir = ownChangesBeside(m.paths.looks);
	void asking({ pi: m.pi, dir, quest, session, whoeversTurn })
		.catch(() => {
			// An ask keeps its own failures; one thrown past it is the next's.
		})
		.then(() => {
			asks.delete(quest);
			shareThisQuests(m, quest, whoeversTurn);
			if (mine.again) askAboutThisQuests(m, session, true, asking);
		});
}

/** What the agent reads when a change of its quest landed with no word of it. */
const UNTOLD_LANDING = "mesh-untold-landing";

/** One pass of the net over a quest's changes. */
export interface UntoldPass {
	readonly pi: Pick<ExtensionAPI, "events" | "sendMessage">;
	/** Where the records of what each quest proposed are kept. */
	readonly dir: string;
	/** Where the machine's landings are kept. */
	readonly history: string;
	readonly quest: string;
	/** The sessions that still run, by id. */
	readonly live: () => Promise<ReadonlySet<string>>;
	readonly now?: number;
	/** What a change's host calls it; the review providers, unless a test says. */
	readonly labelOf?: (url: string) => string | undefined;
}

/** What the review provider that claims `url` calls the change there, or none. */
export function hostedLabelOf(url: string): string | undefined {
	const found = resolveReference(url);
	return found.resolved ? found.change.label : undefined;
}

/**
 * How long a change left to a running session's note is passed over
 * before it is judged again. That session settles its note every
 * five minutes, and each judging reads the machine's landings and
 * every session's notes, so a change so left isn't read each tick.
 */
export const LEFT_FOR_MS = 5 * 60_000;

/** When each change so left is next judged, by the file that keeps it. */
const LEFT_UNTIL = new Map<string, number>();

/**
 * Judge one change found on trunk, and say its landing where nobody
 * did: with the line a session that ended kept of it, whose note then
 * goes, or as untold, of which this session is told with its next
 * turn so its closing reply can say what the merger didn't.
 */
async function judgeLanded(
	pass: UntoldPass,
	change: Landed,
	live: ReadonlySet<string>,
	now: number,
): Promise<void> {
	const label = (pass.labelOf ?? hostedLabelOf)(change.url);
	const note = label === undefined ? undefined : noteOf(label, live);
	const verdict = judge(
		change,
		{
			said: await landingKept(pass.history, change.url, refOf(change, label)),
			byFault: wentByFault(change.file),
			...cameBy(change.file),
			...(label === undefined ? {} : { label }),
			...(note === undefined ? {} : { note }),
		},
		now,
	);
	if ("leave" in verdict) {
		LEFT_UNTIL.set(change.file, now + LEFT_FOR_MS);
		return;
	}
	LEFT_UNTIL.delete(change.file);
	// Kept before anything is said, and by one session alone, so a
	// landing is never said twice; one lost between the two is not said.
	if (!keepJudged(change.file, verdict.judged, now)) return;
	if (verdict.landing === undefined) return;
	if (verdict.judged === "kept" && note !== undefined) {
		dropNote(note.file, note.note.change.label);
	}
	// It landed when it merged, not when it was found.
	sayLanded(pass.pi.events, verdict.landing, change.stands.mergedAt ?? now);
	if (verdict.judged !== "untold") return;
	pass.pi.sendMessage(
		{
			customType: UNTOLD_LANDING,
			content: untoldTelling(verdict.landing),
			display: true,
		},
		{ triggerTurn: false },
	);
}

/**
 * Say the landing of each of `quest`'s changes found on trunk that
 * nobody said landed. With none waiting to be judged, nothing is read.
 */
export async function sayUntold(pass: UntoldPass): Promise<void> {
	const now = pass.now ?? Date.now();
	try {
		const waiting = toJudge(changesKeptHere(pass.dir, pass.quest), now).filter(
			(change) => (LEFT_UNTIL.get(change.file) ?? 0) <= now,
		);
		if (waiting.length === 0) return;
		const live = await pass.live();
		for (const change of waiting) await judgeLanded(pass, change, live, now);
	} catch {
		// The record or the history unreadable now: judged on a later pass.
	}
}

/**
 * Mark the change a merge in the shell was let through for and ended
 * clean, after the tool's merge of it failed, so the net says it untold by fault:
 * beside the record of the one quest that proposed it, where one did.
 */
export function keepFaultRoad(
	m: Pick<MeshState, "paths">,
	pull: {
		readonly owner: string;
		readonly repo: string;
		readonly number: number;
	},
	now: number = Date.now(),
): void {
	if (!m.paths.looks) return;
	const dir = ownChangesBeside(m.paths.looks);
	const url = `https://github.com/${pull.owner}/${pull.repo}/pull/${pull.number}`;
	try {
		const quest = proposingQuest(dir, url);
		if (quest) keepByFault(changesKeptHere(dir, quest), url, now);
	} catch {
		// The record unreadable now: said untold all the same.
	}
}

/** The quests a pass of the net runs over now, so a slow pass is never joined by another. */
const PASSING = new Set<string>();

/**
 * Run the net over the changes of the quest this session is on, where
 * it is on one and this machine keeps what its quests proposed. A pass
 * still running when the next is due is left to finish.
 */
export function sayUntoldOfThisQuests(
	m: Pick<MeshState, "pi" | "paths" | "presences">,
	session: string,
	saying: (pass: UntoldPass) => Promise<void> = sayUntold,
): void {
	if (!m.paths.looks) return;
	const quest = loadedQuest(session, m.paths.sessions);
	if (!quest) return;
	const key = `${session} ${quest}`;
	if (PASSING.has(key)) return;
	PASSING.add(key);
	const live = async () => {
		const all = await m.presences.listed();
		return new Set(
			all.filter((one) => one.ended === undefined).map((one) => one.session),
		);
	};
	void saying({
		pi: m.pi,
		dir: ownChangesBeside(m.paths.looks),
		history: m.paths.mesh,
		quest,
		live,
	})
		.catch(() => {
			// A pass keeps its own failures; one thrown past it is the next's.
		})
		.then(() => {
			PASSING.delete(key);
		});
}
