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
 * repository no machine's build holds, or, for a change to the
 * harness, where no living session there says the code it runs
 * (grounds.ts); and anything where the node
 * or the host gave no answer, which is asked again at the next turn
 * and closes nothing meanwhile.
 *
 * A hypha is held once against each set of builds: what it found is
 * kept beside its record with the builds it was held against, so a
 * turn that finds the same builds reads one file of it and asks
 * nobody. An ask that got no answer is tried again, at most
 * {@link MOST_TRIES_A_BUILD} times against the same builds, so a
 * host that never answers of a hypha costs that many asks a build
 * and no place in every turn. A hypha concluded by delivery is left
 * for good. Keeping these leaves the time its record was last
 * written as it was, since that time is what ends the holding of a
 * hypha nobody has touched in thirty days.
 *
 * A hypha whose conclude the person left undone on its row ("Keep
 * It Open") is kept as left open, and delivery passes it over: only
 * a word of theirs is newer than theirs, so a conclude its session
 * asks anew does not lift it. That a row was raised for its
 * conclude is kept too: a line they type lowers a row and what it
 * held, so a row once raised that stands no more is read as
 * answered, and the hypha as left open. Both are forgotten once the
 * hypha is sealed by another road.
 *
 * What it can't tell: a revert that names no commit, as one made by
 * hand, and a revert of a revert, which still reads as undone. A
 * change merged beneath another is not searched for: undoing the one
 * it merged into undoes it, and that one is searched.
 */

import {
	existsSync,
	readFileSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { isRecord } from "../../internal/record.ts";
import { writeWhole } from "../../internal/write-whole.ts";
import type { BuiltFrom } from "../built-from.ts";
import { codeGround, groundsOf } from "./grounds.ts";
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

/**
 * The file, in a hypha's record, that says the person left its
 * conclude undone on the row that held it for their word.
 */
const LEFT_OPEN = ".left-open-by-them";

/**
 * The file, in a hypha's record, that says a row was raised to the
 * person for its conclude: one that stands no more was answered.
 */
const ASKED = ".conclude-asked-of-them";

/** The file, in a hypha's record, of what it was last held against. */
const HELD = ".delivery-held";

/** What a hypha's record keeps once it is left for good: nothing holds it again. */
const LEFT = "left";

/** How a hypha's record keeps that it was tried against builds and not yet held. */
const TRIED = /^tried (\d+) (.+)$/;

/**
 * The most times a hypha is tried against the same builds where its
 * host or the node gave no answer; past it, it waits for other
 * builds.
 */
export const MOST_TRIES_A_BUILD = 3;

/** A commit as its host names one, whole. */
const COMMIT = /^[0-9a-f]{40,64}$/;

/** A repository on GitHub, as a change's URL names it (own-landed.ts). */
const ON_GITHUB = /^github\.com\/([\w.-]+)\/([\w.-]+)$/;

/** The most commits one search for a revert reads. */
const MOST_COMMITS_READ = 100;

/** Names said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/** Changes as a hypha's record keeps them: the same for the same in any order. */
function changesKept(changes: readonly string[]): string {
	return [...changes].sort().join("\n");
}

/**
 * Write into a hypha's record `folder` as `write` does, leaving the
 * time the folder was last written as it was: a mark of this pass is
 * no work on the hypha, and that time bounds how long one is held.
 */
function keptUnstamped(folder: string, write: () => void): void {
	let before: { atime: Date; mtime: Date } | undefined;
	try {
		before = statSync(folder);
	} catch {
		// No folder yet: the write makes it, and its time is the write's.
	}
	write();
	if (before === undefined) return;
	try {
		utimesSync(folder, before.atime, before.mtime);
	} catch {
		// Its time stays the write's: held a little longer, nothing more.
	}
}

/**
 * Keep that a conclude of `quest` was held with nothing open but
 * `changes`, what it merged that was not delivered: its session
 * asked for the conclude of the hypha as it stood with those, so
 * delivery may give it.
 */
export function keepConcludeAwaits(
	dir: string,
	quest: string,
	changes: readonly string[],
): void {
	writeWhole(
		join(ownerFolder(dir, quest), AWAITS),
		`${changesKept(changes)}\n`,
	);
}

/**
 * Whether a conclude of `quest` was so held ({@link
 * keepConcludeAwaits}) while its record held `changes` and no others:
 * a hypha that proposed something since was not asked to conclude as
 * it stands now.
 */
export function concludeAwaits(
	dir: string,
	quest: string,
	changes: readonly string[],
): boolean {
	try {
		const kept = readFileSync(join(ownerFolder(dir, quest), AWAITS), "utf8");
		return changes.length > 0 && kept.trim() === changesKept(changes);
	} catch {
		// Never held so, or not readable now: no session gave the word.
		return false;
	}
}

/**
 * Forget that a conclude of `quest` was so held: a later conclude
 * that went on, or was held by something else, is the newer word.
 */
export function forgetConcludeAwaits(dir: string, quest: string): void {
	rmSync(join(ownerFolder(dir, quest), AWAITS), { force: true });
}

/**
 * Keep that the person left the conclude of `quest` undone on its
 * row: delivery passes the hypha over from then on, whatever its
 * session asks anew, since only a word of theirs is newer than
 * theirs. One not to be kept now is kept at the next reading.
 */
export function keepLeftOpen(dir: string, quest: string): void {
	const folder = ownerFolder(dir, quest);
	try {
		keptUnstamped(folder, () => writeWhole(join(folder, LEFT_OPEN), "left\n"));
	} catch {
		// Their answer stands in its session's kept row meanwhile.
	}
}

/** Whether the person left the conclude of `quest` undone ({@link keepLeftOpen}). */
export function leftOpen(dir: string, quest: string): boolean {
	return existsSync(join(ownerFolder(dir, quest), LEFT_OPEN));
}

/**
 * Keep that a row was raised to the person for the conclude of
 * `quest`: from then on delivery concludes it only while that row
 * stands unanswered ({@link askedOfThem}).
 */
export function keepAskedOfThem(dir: string, quest: string): void {
	const folder = ownerFolder(dir, quest);
	keptUnstamped(folder, () => writeWhole(join(folder, ASKED), "asked\n"));
}

/**
 * Forget that a row was raised to the person for the conclude of
 * `quest`, as the seal lowering that row unanswered has it
 * forgotten: nothing was answered, so nothing is read as left.
 */
export function forgetAskedOfThem(dir: string, quest: string): void {
	rmSync(join(ownerFolder(dir, quest), ASKED), { force: true });
}

/** Whether a row was raised to the person for the conclude of `quest`. */
export function askedOfThem(dir: string, quest: string): boolean {
	return existsSync(join(ownerFolder(dir, quest), ASKED));
}

/**
 * Forget that the person was asked for the conclude of `quest` and
 * that they left it undone, as a hypha sealed by another road has
 * it forgotten: one opened again after is not held open by a word
 * that came before its sealing.
 */
export function forgetLeftOpen(dir: string, quest: string): void {
	const folder = ownerFolder(dir, quest);
	try {
		rmSync(join(folder, LEFT_OPEN), { force: true });
		rmSync(join(folder, ASKED), { force: true });
	} catch {
		// Forgotten at a later turn.
	}
}

/**
 * The builds `built` names as one line, with the code each machine's
 * living sessions run, the same for the same in any order: what a
 * hypha is kept as held against. The code is in it since a change to
 * the harness is delivered by a session loading it, with no build
 * of the machine's system moving.
 */
export function buildsSaid(built: readonly BuiltFrom[]): string {
	return built
		.flatMap(({ machine, commit, code = [] }) => [
			`${machine}=${commit}`,
			...code.map((run) => `${machine}#code=${run.commit}`),
		])
		.sort()
		.join(" ");
}

/** What a hypha's record keeps of its holding, or nothing where it keeps none. */
function heldKept(dir: string, quest: string): string | undefined {
	try {
		return readFileSync(join(ownerFolder(dir, quest), HELD), "utf8").trim();
	} catch {
		// Never held, or its mark being replaced: held now.
		return undefined;
	}
}

/**
 * How many times `quest` was tried against `builds` with no answer
 * kept of it ({@link keepTried}): none where it was tried against
 * other builds, or never.
 */
export function triedAgainst(
	dir: string,
	quest: string,
	builds: string,
): number {
	const tried = TRIED.exec(heldKept(dir, quest) ?? "");
	return tried?.[2] === builds ? Number(tried[1]) : 0;
}

/**
 * Whether `quest` needs no holding against `builds`: it was held
 * against the same already, was tried against them as often as one
 * is ({@link MOST_TRIES_A_BUILD}), or is left for good ({@link
 * leaveForGood}).
 */
export function heldAgainst(
	dir: string,
	quest: string,
	builds: string,
): boolean {
	const kept = heldKept(dir, quest);
	if (kept === builds || kept === LEFT) return true;
	return triedAgainst(dir, quest, builds) >= MOST_TRIES_A_BUILD;
}

/** Keep what a hypha's record says of its holding. */
function keepHeld(dir: string, quest: string, said: string): void {
	const folder = ownerFolder(dir, quest);
	keptUnstamped(folder, () => writeWhole(join(folder, HELD), `${said}\n`));
}

/** Keep that `quest` was held against `builds`, so it is not again until they differ. */
export function keepHeldAgainst(
	dir: string,
	quest: string,
	builds: string,
): void {
	keepHeld(dir, quest, builds);
}

/**
 * Keep that `quest` is being tried against `builds` for the
 * `tries`th time, before anybody is asked: where the try ends with no
 * answer, or is cut short, this is what stands of it.
 */
export function keepTried(
	dir: string,
	quest: string,
	builds: string,
	tries: number,
): void {
	keepHeld(dir, quest, `tried ${tries} ${builds}`);
}

/**
 * Keep `name` in the record of `quest` as said at `now`, where it
 * was not kept already: whether this call kept it, so what is said
 * once is said by one caller alone, and by none where it can't be
 * kept.
 */
export function keepOnce(
	dir: string,
	quest: string,
	name: string,
	now: number,
): boolean {
	const folder = ownerFolder(dir, quest);
	try {
		keptUnstamped(folder, () =>
			writeFileSync(join(folder, name), `${now}\n`, { flag: "wx" }),
		);
		return true;
	} catch {
		// Kept already, or not to be kept: not this caller's to say.
		return false;
	}
}

/**
 * Leave `quest` for good, as one concluded by delivery is: no later
 * build has it held again, so one opened again stays open until a
 * session concludes it.
 */
export function leaveForGood(dir: string, quest: string): void {
	keepHeld(dir, quest, LEFT);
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
		"{count: .total_count, cut: .incomplete_results, said: [.items[] | {sha, message: .commit.message}]}",
	];
}

/**
 * Whether the host's answer holds a commit that says it reverts
 * `commit`, as git writes of a revert; or nothing where the answer is
 * not one this reader knows, as one refused or cut short. An answer
 * the host says is not whole, one with more commits than it gives,
 * and one that does not hold `commit` itself are not known either: a
 * search that can't find the merge can't be trusted to find what
 * undid it, as on a repository its host does not search.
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
	if (said.cut !== false || !Array.isArray(said.said)) return undefined;
	const found: unknown[] = said.said;
	if (said.count > found.length) return undefined;
	const commits = found.filter(isRecord);
	if (!commits.some(({ sha }) => sha === commit)) return undefined;
	const reverts = `This reverts commit ${commit}`;
	return commits.some(
		({ message }) => typeof message === "string" && message.includes(reverts),
	);
}

/**
 * The changes among `landings` that a later commit on their trunk
 * says it reverts, asking their host through `run`; or nothing where
 * one could not be asked or gave no answer, since a landing not known
 * to stand is not known to be delivered. A change merged beneath
 * another is not asked of: it stands or falls with the one it merged
 * into, which is among the landings.
 */
export async function undoneOnTrunk(
	landings: readonly OnTrunk[],
	run: RunGh,
): Promise<string[] | undefined> {
	const undone: string[] = [];
	for (const { change } of landings) {
		if (change.stands?.onTrunk === false) continue;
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
	/**
	 * The commit the harness its living sessions run is built from,
	 * whole, where a landing was held against that code.
	 */
	readonly code?: string;
}

/** What holding a hypha's landings against the person's machines found. */
export type Delivery =
	/** Every landing is on every machine that holds what it moved. */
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
 * `asks` say, each against what it moved (grounds.ts). A hypha with
 * no landing waits, as does one with a landing no machine's build,
 * or no living session's code, can be held against.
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
	const grounds = new Set(
		landings.flatMap(({ change }) =>
			groundsOf(repositoryOf(change.url), change.stands?.moves),
		),
	);
	const silent = machines.some(({ unanswered }) =>
		unanswered.some((ground) => grounds.has(ground)),
	);
	if (silent) return { found: "unanswered" };
	const { notOn, unread } = undeliveredOf(changes, machines);
	if (unread > 0 || notOn.length > 0) return { found: "waits" };
	const undone = await undoneOnTrunk(landings, asks.gh);
	if (undone === undefined) return { found: "unanswered" };
	if (undone.length > 0) return { found: "undone", changes: undone };
	const holds = new Map(
		machines
			.filter(({ held }) =>
				held.some(({ repository }) => grounds.has(repository)),
			)
			.map(({ machine, running = [] }) => [
				machine,
				running.find(({ repository }) => grounds.has(codeGround(repository)))
					?.commit,
			]),
	);
	return {
		found: "delivered",
		to: built
			.filter(({ machine }) => holds.has(machine))
			.map(({ machine, commit }) => {
				const code = holds.get(machine);
				return { machine, commit, ...(code === undefined ? {} : { code }) };
			}),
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

/**
 * The machines and their builds, as one phrase, each with the code
 * its sessions run where a landing was held against that.
 */
function buildsNamed(to: readonly DeliveredTo[]): string {
	return SAID_TOGETHER.format(
		to.map(({ machine, commit, code }) => {
			const built = `${machine}, built from ${commit.slice(0, COMMIT_SAID)}`;
			return code === undefined
				? built
				: `${built} and running a harness built from ${code.slice(0, COMMIT_SAID)}`;
		}),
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
	return `Autolysed by delivery, on no session's word: ${changesSaid(delivery.changes)} ${delivery.changes.length === 1 ? "is" : "are"} on ${buildsNamed(delivery.to)}. No session was on this hypha and nothing else of it was open; \`reopen\` opens it again.`;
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
	return `The hypha ${named}, which you asked for, has no session on it, and what it merged is delivered: ${changesSaid(delivery.changes)} ${delivery.changes.length === 1 ? "is" : "are"} on ${buildsNamed(delivery.to)}. It stays open, since it has ${open}, and nothing autolyses it by itself. This is said once.`;
}

/**
 * What the cell that asked for a hypha is told, once, where a change
 * it merged was undone on its trunk: it is never read as delivered.
 */
export function undoneLine(named: string, changes: readonly string[]): string {
	return `The hypha ${named}, which you asked for, has no session on it, and ${changesSaid(changes)} ${changes.length === 1 ? "was" : "were"} merged and then undone on trunk. What is undone is never read as delivered, so the hypha stays open and nothing autolyses it by itself. This is said once.`;
}
