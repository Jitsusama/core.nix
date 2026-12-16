/**
 * Whether what a hypha merged has reached the person's machines, for
 * the turn that concludes a hypha no session is left on once it has
 * (extensions/mesh-workflow/peer/delivery-closes.ts).
 *
 * Joel, 16 December: «a merge is never a delivery», and «we can't
 * have things waiting on me that i can't interact with». A session
 * lands its change on trunk hours before an update carries it to a
 * machine of theirs. A conclude then is held, since the merge is
 * open until it is delivered (undelivered.ts), and nothing told the
 * session when it was: it sat idle on a machine lent for the work to
 * conclude by hand, or ended and left its hypha open for good.
 *
 * So a hypha is held against what the person's machines are built
 * from by the machine that keeps its record, in the turn its
 * sessions already take at the hyphae nobody is on (left-quests.ts),
 * and the session may end once it has said its landing. It is read
 * by the functions the seal reads with, so the two can't disagree:
 * a landing is on a machine where {@link undeliveredOf} says so.
 *
 * What is never read as delivered: a landing a later commit on its
 * trunk says it reverts, asked of the host as one search for the
 * commit it merged as; a landing with no such commit kept; one in a
 * repository no machine's build holds; and anything where the node
 * or the host gave no answer, which is asked again at the next turn
 * and closes nothing meanwhile.
 *
 * A hypha is held once against each set of builds: what it found is
 * kept beside its record with the builds it was held against, so a
 * turn that finds the same builds reads one file of it and asks
 * nobody. Only an ask that got no answer is not kept, and a hypha
 * concluded by delivery is left for good.
 *
 * What it can't tell: a revert that names no commit, as one made by
 * hand, and a revert of a revert, which still reads as undone.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../../internal/record.ts";
import { writeWhole } from "../../internal/write-whole.ts";
import type { BuiltFrom } from "../built-from.ts";
import { ownerFolder } from "./own-changes.ts";
import {
	landingsOf,
	type OnTrunk,
	type OwnChange,
	repositoryOf,
} from "./own-landed.ts";
import type { RunGh } from "./trunk-held.ts";
import { machinesHeld, type ReachAsks, undeliveredOf } from "./undelivered.ts";
import { refOf } from "./untold.ts";

/**
 * The file, in a hypha's record, that says a conclude of it was held
 * with nothing open but what it merged that was not delivered.
 */
const AWAITS = ".conclude-awaits-delivery";

/** The file, in a hypha's record, of what it was last held against. */
const HELD = ".delivery-held";

/** What a hypha's record keeps once it is left for good: nothing holds it again. */
const LEFT = "left";

/** A commit as its host names one, whole. */
const COMMIT = /^[0-9a-f]{40,64}$/;

/** A repository on GitHub, as a change's URL names it (own-landed.ts). */
const ON_GITHUB = /^github\.com\/([\w.-]+)\/([\w.-]+)$/;

/** The most commits one search for a revert reads. */
const MOST_COMMITS_READ = 100;

/** Names said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/**
 * Keep that a conclude of `quest` was held at `now` with nothing open
 * but what it merged that was not delivered: its session asked for
 * the conclude, so delivery may give it.
 */
export function keepConcludeAwaits(
	dir: string,
	quest: string,
	now: number,
): void {
	writeWhole(join(ownerFolder(dir, quest), AWAITS), `${now}\n`);
}

/** Whether a conclude of `quest` was so held ({@link keepConcludeAwaits}). */
export function concludeAwaits(dir: string, quest: string): boolean {
	return existsSync(join(ownerFolder(dir, quest), AWAITS));
}

/**
 * The builds `built` names as one line, the same for the same builds
 * in any order: what a hypha is kept as held against.
 */
export function buildsSaid(built: readonly BuiltFrom[]): string {
	return built
		.map(({ machine, commit }) => `${machine}=${commit}`)
		.sort()
		.join(" ");
}

/**
 * Whether `quest` needs no holding against `builds`: it was held
 * against the same already, or is left for good ({@link leaveForGood}).
 */
export function heldAgainst(
	dir: string,
	quest: string,
	builds: string,
): boolean {
	try {
		const kept = readFileSync(join(ownerFolder(dir, quest), HELD), "utf8");
		return kept.trim() === builds || kept.trim() === LEFT;
	} catch {
		// Never held, or its mark being replaced: held now.
		return false;
	}
}

/** Keep that `quest` was held against `builds`, so it is not again until they differ. */
export function keepHeldAgainst(
	dir: string,
	quest: string,
	builds: string,
): void {
	writeWhole(join(ownerFolder(dir, quest), HELD), `${builds}\n`);
}

/**
 * Leave `quest` for good, as one concluded by delivery is: no later
 * build has it held again, so one opened again stays open until a
 * session concludes it.
 */
export function leaveForGood(dir: string, quest: string): void {
	keepHeldAgainst(dir, quest, LEFT);
}

/**
 * What `gh` is run with to find the commits on a repository's trunk
 * that name `commit`, or nothing where the repository is not on
 * GitHub or the commit is not shaped as one. A commit's host searches
 * its default branch alone, which is where a revert lands.
 */
export function undoneAskOf(
	repository: string,
	commit: string,
): string[] | undefined {
	const found = ON_GITHUB.exec(repository);
	if (!found?.[1] || !found[2] || !COMMIT.test(commit)) return undefined;
	return [
		"api",
		// The repository is one of github.com's, whatever host gh would
		// otherwise ask.
		"--hostname",
		"github.com",
		"--method",
		"GET",
		"search/commits",
		"-f",
		`q=repo:${found[1]}/${found[2]} ${commit}`,
		"-f",
		`per_page=${MOST_COMMITS_READ}`,
		"--jq",
		"{count: .total_count, said: [.items[].commit.message]}",
	];
}

/**
 * Whether the host's answer holds a commit that says it reverts
 * `commit`, as git writes of a revert; or nothing where the answer is
 * not one this reader knows, as one refused or cut short.
 */
export function undoneFrom(
	answer: string,
	commit: string,
): boolean | undefined {
	let said: unknown;
	try {
		said = JSON.parse(answer.trim().split("\n")[0] ?? "");
	} catch {
		// No answer this reader knows.
		return undefined;
	}
	if (!isRecord(said) || typeof said.count !== "number") return undefined;
	if (!Array.isArray(said.said)) return undefined;
	const reverts = `This reverts commit ${commit}`;
	return said.said.some(
		(message: unknown) =>
			typeof message === "string" && message.includes(reverts),
	);
}

/**
 * The changes among `landings` that a later commit on their trunk
 * says it reverts, asking their host through `run`; or nothing where
 * one could not be asked or gave no answer, since a landing not known
 * to stand is not known to be delivered.
 */
export async function undoneOnTrunk(
	landings: readonly OnTrunk[],
	run: RunGh,
): Promise<string[] | undefined> {
	const undone: string[] = [];
	for (const { change } of landings) {
		const commit = change.stands?.commit ?? "";
		const args = undoneAskOf(repositoryOf(change.url), commit);
		if (args === undefined) return undefined;
		const answer = await run(args).catch(() => undefined);
		const found = answer === undefined ? undefined : undoneFrom(answer, commit);
		if (found === undefined) return undefined;
		if (found) undone.push(change.url);
	}
	return undone;
}

/** A machine whose build holds what a hypha merged. */
export interface DeliveredTo {
	readonly machine: string;
	/** The commit its system is built from, whole. */
	readonly commit: string;
}

/** What holding a hypha's landings against the person's machines found. */
export type Delivery =
	/** Every landing is on every machine whose build holds its repository. */
	| {
			readonly found: "delivered";
			readonly to: readonly DeliveredTo[];
			readonly changes: readonly string[];
	  }
	/** Not on a machine yet, or nothing a build can be held against. */
	| { readonly found: "waits" }
	/** A landing was undone on its trunk, so it never delivers. */
	| { readonly found: "undone"; readonly changes: readonly string[] }
	/** The node or a host gave no answer: asked again, and not kept. */
	| { readonly found: "unanswered" };

/**
 * Hold the landings among `changes` against what the person's
 * machines are built from, asking the node and the changes' host as
 * `asks` say. A hypha with no landing waits, as does one with a
 * landing in a repository no machine's build holds.
 */
export async function deliveryOf(
	changes: readonly OwnChange[],
	asks: ReachAsks,
): Promise<Delivery> {
	const landings = landingsOf(changes);
	if (landings.length === 0) return { found: "waits" };
	const built = await asks.built().catch(() => undefined);
	const machines = await machinesHeld(changes, {
		...asks,
		built: async () => built,
	});
	if (built === undefined || machines === undefined) {
		return { found: "unanswered" };
	}
	const repositories = new Set(
		landings.map(({ change }) => repositoryOf(change.url)),
	);
	const silent = machines.some(({ unanswered }) =>
		unanswered.some((repository) => repositories.has(repository)),
	);
	if (silent) return { found: "unanswered" };
	const { notOn, unread } = undeliveredOf(changes, machines);
	if (unread > 0 || notOn.length > 0) return { found: "waits" };
	const undone = await undoneOnTrunk(landings, asks.gh);
	if (undone === undefined) return { found: "unanswered" };
	if (undone.length > 0) return { found: "undone", changes: undone };
	const holds = new Set(
		machines
			.filter(({ held }) =>
				held.some(({ repository }) => repositories.has(repository)),
			)
			.map(({ machine }) => machine),
	);
	return {
		found: "delivered",
		to: built
			.filter(({ machine }) => holds.has(machine))
			.map(({ machine, commit }) => ({ machine, commit })),
		changes: landings.map(({ change }) => change.url),
	};
}

/** How many letters of a build's commit a line says. */
const COMMIT_SAID = 12;

/** Changes named short and in order, as one phrase. */
function changesSaid(changes: readonly string[]): string {
	return SAID_TOGETHER.format(
		[...changes]
			.sort((a, b) => a.localeCompare(b, "en", { numeric: true }))
			.map((url) => refOf({ url }, undefined)),
	);
}

/** The machines and their builds, as one phrase. */
function buildsNamed(to: readonly DeliveredTo[]): string {
	return SAID_TOGETHER.format(
		to.map(
			({ machine, commit }) =>
				`${machine}, built from ${commit.slice(0, COMMIT_SAID)}`,
		),
	);
}

/**
 * The Journey line of a hypha concluded because what it merged was
 * delivered: which build delivered which change, and that no session
 * gave the word.
 */
export function deliveredLine(
	delivery: Extract<Delivery, { found: "delivered" }>,
): string {
	return `Concluded by delivery, on no session's word: ${changesSaid(delivery.changes)} ${delivery.changes.length === 1 ? "is" : "are"} on ${buildsNamed(delivery.to)}. No session was on this hypha and nothing else of it was open; \`reopen\` opens it again.`;
}

/**
 * What the cell that asked for a hypha is told, once, where what it
 * merged is delivered and it stays open with `open` things beside:
 * nobody is on it, so nothing else would say so.
 */
export function leftOpenLine(
	named: string,
	delivery: Extract<Delivery, { found: "delivered" }>,
	open: string,
): string {
	return `The hypha ${named}, which you asked for, has no session on it, and what it merged is delivered: ${changesSaid(delivery.changes)} ${delivery.changes.length === 1 ? "is" : "are"} on ${buildsNamed(delivery.to)}. It stays open, since it has ${open}, and nothing concludes it by itself. This is said once.`;
}

/**
 * What the cell that asked for a hypha is told, once, where a change
 * it merged was undone on its trunk: it is never read as delivered.
 */
export function undoneLine(named: string, changes: readonly string[]): string {
	return `The hypha ${named}, which you asked for, has no session on it, and ${changesSaid(changes)} ${changes.length === 1 ? "was" : "were"} merged and then undone on trunk. What is undone is never read as delivered, so the hypha stays open and nothing concludes it by itself. This is said once.`;
}
