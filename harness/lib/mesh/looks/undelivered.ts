/**
 * Which of a quest's changes on trunk are not on a machine the person
 * works at, named with the machine, for the seal that holds a quest
 * open while something of it is undelivered
 * (extensions/quest-workflow/verbs/seal-asked.ts).
 *
 * Joel, 14 December: «i don't have to state my approval of conclusion
 * when it is literally delivered, i just don't like undelivered things
 * being closed without me having a say». A quest whose plan was checked and
 * whose changes were merged concluded on no word of theirs, with
 * nothing of it on a machine of theirs. XL4N3E, who holds the seal,
 * ruled on 16 December what counts: a change that is merged and not
 * on a machine of theirs is open. One whose reach is not known is
 * open too, but only where a machine says what it is built from and
 * that build holds the change's repository, since there a later look
 * can tell. Where no machine of theirs says its build, or none is
 * built from the change's repository, nothing here can ever tell, so
 * the change is not counted and is said as one that could not be
 * read: a quest whose changes are in another repository would
 * otherwise never close.
 *
 * Each machine is held on its own, so the line can name the machine a
 * change is not on; reach.ts counts by the machine furthest behind,
 * which is the same answer without the name.
 *
 * A machine whose host gave no answer of a repository (trunk-held.ts)
 * is not known to hold a change there, and a later look can tell. So
 * where another machine's build holds the repository, the change is
 * named with the unanswered machine too: one machine's answer never
 * stands for the one that gave none.
 *
 * A machine whose build is kept as not holding a change's repository
 * is left out of the deciding, and so a quest can read as delivered
 * on the one machine that was read. What was read on and what was
 * not is kept beside the changes (reach-read.ts), so the seal says it
 * in the words a session's own reading does.
 *
 * A change is held against a ground by what it moved (grounds.ts):
 * the machine's system, the harness code its living sessions run, or
 * both. On each a machine holds it, is behind, gave no answer or has
 * no point at all, as above; a change is not on a machine that is
 * behind on any ground it is held against, and one a ground of whose
 * no machine holds a point of is not known, and could not be read.
 *
 * One want of a point ends by itself: a machine on which no living
 * session says the code it runs, as with their laptop shut or every
 * session there parked. MJ1XJC found on 17 December that a conclude
 * then went on, and dropped a row of theirs, over a change nobody
 * could say was live, and XL4N3E ruled that day that the seal holds
 * there as it holds on a merge not delivered. So a change not known
 * only for want of that code is named with those machines, marked
 * `unsaid`, and never counted as one that could not be read.
 */

import { count } from "../../ui/count.ts";
import type { BuiltFrom } from "../built-from.ts";
import { machinesRunAt } from "../code-run.ts";
import { groundsOf, isCodeGround } from "./grounds.ts";
import { machineAsked } from "./machine-held.ts";
import {
	landingsOf,
	type OwnChange,
	ownChanges,
	repositoryOf,
} from "./own-landed.ts";
import {
	type MachineHeld,
	machinesReadOn,
	type ReachRead,
} from "./reach-read.ts";
import { type RunGh, type Trunk, trunkHeldDir } from "./trunk-held.ts";
import { refOf } from "./untold.ts";

/** The most changes named in the one phrase; the rest are counted. */
export const MOST_UNDELIVERED_NAMED = 8;

/** A change on trunk and the machines it is not known to be on. */
export interface NotOn {
	readonly url: string;
	readonly machines: readonly string[];
	/** That it is on none of the machines whose build holds its repository. */
	readonly nowhere: boolean;
	/**
	 * That it is not known on them only because no living session there
	 * says the code it runs: not behind, and told once one does.
	 */
	readonly unsaid?: true;
}

/** What of a quest's landings is undelivered, and what could not be read. */
export interface Undelivered {
	/** Changes on trunk not known to be on a machine built from their repository. */
	readonly notOn: readonly NotOn[];
	/** Changes on trunk in a repository no machine says it is built from. */
	readonly unread: number;
	/** Every change on trunk that was looked at, those two among them. */
	readonly landed: number;
	/**
	 * The machines those changes were held against and those they could
	 * not be: nothing where no change was looked at or no machine says
	 * its build.
	 */
	readonly machines?: ReachRead;
}

/** What is asked, and of whom, to learn what each machine holds. */
export interface ReachAsks {
	/** The folder of what each commit holds of each trunk (trunk-held.ts). */
	readonly trunkHeld: string;
	/**
	 * The machines that say what they are built from, each with the
	 * code its living sessions run; nothing where no node answers.
	 */
	readonly built: () => Promise<readonly BuiltFrom[] | undefined>;
	/** Runs `gh`; one that answers nothing asks no host. */
	readonly gh: RunGh;
	readonly now: number;
}

/**
 * What is asked on this machine: its own node and the presences it
 * keeps, the folder it keeps what each commit holds in, and the host
 * through `gh`.
 */
export function reachAsksHere(gh: RunGh, now: number): ReachAsks {
	return { trunkHeld: trunkHeldDir(), built: () => machinesRunAt(), gh, now };
}

/** The trunks the landings among `changes` are on, each repository once. */
export function trunksOf(changes: readonly OwnChange[]): Trunk[] {
	const trunks = new Map<string, Trunk>();
	for (const { change } of landingsOf(changes)) {
		const stands = change.stands;
		if (stands?.onTrunk !== true || stands.base === undefined) continue;
		const repository = repositoryOf(change.url);
		if (!trunks.has(repository)) {
			trunks.set(repository, { repository, trunk: stands.base });
		}
	}
	return [...trunks.values()];
}

/**
 * What each machine that says its build holds of the trunks the
 * landings among `changes` are on; nothing where no node answers. No
 * landing asks nobody.
 */
export async function machinesHeld(
	changes: readonly OwnChange[],
	asks: ReachAsks,
): Promise<MachineHeld[] | undefined> {
	const trunks = trunksOf(changes);
	if (trunks.length === 0) return [];
	const built = await asks.built().catch(() => undefined);
	if (built === undefined) return undefined;
	return Promise.all(
		built.map((one) =>
			machineAsked(asks.trunkHeld, one, trunks, asks.gh, asks.now),
		),
	);
}

/** The machines that hold a point on `ground`, each with the oldest it holds. */
function holdersOf(
	machines: readonly MachineHeld[],
	ground: string,
): { machine: string; made: number }[] {
	return machines.flatMap(({ machine, held }) => {
		const made = held
			.filter((one) => one.repository === ground)
			.map((one) => one.made)
			.filter(Number.isFinite);
		return made.length === 0 ? [] : [{ machine, made: Math.min(...made) }];
	});
}

/**
 * Which landings among `changes` are not on a machine among
 * `machines` whose build holds their repository, and how many are in
 * a repository none of them holds. A landing is on a machine when it
 * reached trunk no later than the point of trunk the machine's build
 * holds; one whose time is only when it was read as merged, after
 * that point, is not known to be, and is named with the rest. So is
 * it with each machine that gave no answer of its repository, where
 * another machine's build holds it. Only those that reached trunk at
 * or after `since` are looked at, where one is given.
 */
export function undeliveredOf(
	changes: readonly OwnChange[],
	machines: readonly MachineHeld[] | undefined,
	since = Number.NEGATIVE_INFINITY,
): Undelivered {
	const notOn: NotOn[] = [];
	let unread = 0;
	const landings = landingsOf(changes).filter(({ at }) => at >= since);
	const all = machines ?? [];
	const silent = all
		.filter((one) => one.noCodeSaid === true)
		.map((one) => one.machine);
	const grounds = (landing: (typeof landings)[number]) =>
		groundsOf(repositoryOf(landing.change.url), landing.change.stands?.moves);
	for (const landing of landings) {
		const on = grounds(landing).map((ground) => {
			const holders = holdersOf(all, ground);
			return {
				ground,
				holders: holders.map(({ machine }) => machine),
				behind: holders
					.filter(({ made }) => landing.at > made)
					.map(({ machine }) => machine),
				waiting: all
					.filter(({ unanswered }) => unanswered.includes(ground))
					.map(({ machine }) => machine),
			};
		});
		const behind = new Set(on.flatMap((one) => one.behind));
		const lacking = on.filter((one) => one.holders.length === 0);
		if (behind.size === 0 && lacking.length > 0) {
			// Only the code is not known, and a machine waits on a session
			// to say it: a later look can tell, so it holds as one behind.
			if (
				silent.length > 0 &&
				lacking.every((one) => isCodeGround(one.ground))
			) {
				notOn.push({
					url: landing.change.url,
					machines: silent,
					nowhere: true,
					unsaid: true,
				});
			} else {
				unread += 1;
			}
			continue;
		}
		const without = [
			...new Set([...behind, ...on.flatMap((one) => one.waiting)]),
		];
		if (without.length > 0) {
			const holders = new Set(on.flatMap((one) => one.holders));
			notOn.push({
				url: landing.change.url,
				machines: without,
				nowhere: behind.size === holders.size,
			});
		}
	}
	const machinesRead = machinesReadOn(all, new Set(landings.flatMap(grounds)));
	return {
		notOn,
		unread,
		landed: landings.length,
		...(machinesRead ? { machines: machinesRead } : {}),
	};
}

/**
 * What of the changes kept as proposed under `quest` in `dir` is
 * undelivered, asking the node and the changes' host as `asks` say.
 * Nothing where their record is there and can't be read, which the
 * count of open changes already says (own-open.ts). Only what
 * reached trunk at or after `since` is looked at, where one is given.
 */
export async function undeliveredAsked(
	dir: string,
	quest: string,
	asks: ReachAsks,
	since?: number,
): Promise<Undelivered | undefined> {
	let changes: OwnChange[];
	try {
		changes = ownChanges(dir, quest);
	} catch {
		return undefined;
	}
	return undeliveredOf(changes, await machinesHeld(changes, asks), since);
}

/** Names said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/** Addresses in the order a reader finds them, numbers by their size. */
function inOrder(urls: readonly string[]): string[] {
	return [...urls].sort((a, b) => a.localeCompare(b, "en", { numeric: true }));
}

/**
 * A phrase for each set of machines the changes in `notOn` are not
 * on, naming the machines and the changes as their landings are
 * named (untold.ts), `most` of them at the most: none where every
 * landing is on every machine. A change is named short, and no more
 * than {@link MOST_UNDELIVERED_NAMED} unless the caller says, since
 * the phrase is read on a row, which is cut; a session told what
 * holds its hypha open is told every one. Those not known there only
 * for want of a living session's code are said apart, as not known
 * yet, after the rest.
 */
export function notOnSaid(
	notOn: readonly Pick<NotOn, "url" | "machines" | "unsaid">[],
	most = MOST_UNDELIVERED_NAMED,
): string[] {
	const phrases = (unsaid: boolean) => {
		const byMachines = new Map<string, string[]>();
		for (const one of notOn) {
			if ((one.unsaid === true) !== unsaid) continue;
			const named = SAID_TOGETHER.format(inOrder(one.machines));
			byMachines.set(named, [...(byMachines.get(named) ?? []), one.url]);
		}
		return [...byMachines].map(([machines, urls]) => {
			const shown = inOrder(urls)
				.slice(0, most)
				.map((url) => refOf({ url }, undefined));
			const more = urls.length - shown.length;
			const list = `${shown.join(", ")}${more > 0 ? ` and ${more} more` : ""}`;
			return `${count(urls.length, "change")} merged and not ${unsaid ? "known yet" : "yet"} on ${machines} (${list})`;
		});
	};
	return [...phrases(false), ...phrases(true)];
}

/**
 * The one line for the changes among `notOn` that are not known only
 * because no living session on their machines says the code it runs:
 * the machines first, then the cause, then the way on. Nothing where
 * there are none.
 */
export function unsaidSaid(
	notOn: readonly Pick<NotOn, "machines" | "unsaid">[],
): string | undefined {
	const unsaid = notOn.filter((one) => one.unsaid === true);
	if (unsaid.length === 0) return undefined;
	const machines = SAID_TOGETHER.format(
		inOrder([...new Set(unsaid.flatMap((one) => one.machines))]),
	);
	return `On ${machines} no living session says the code it runs, so whether ${count(unsaid.length, "change")} to the harness ${unsaid.length === 1 ? "is" : "are"} live there is not known yet: ask again once a session runs there.`;
}

/**
 * The one line for `unread` changes on trunk that no machine could be
 * held against, by its build or by the code its living sessions run:
 * nothing where there are none.
 */
export function unreadSaid(unread: number): string | undefined {
	if (!(unread > 0)) return undefined;
	return `Whether ${count(unread, "change")} it merged ${unread === 1 ? "is" : "are"} on a machine of the person's could not be read here: no machine of theirs says a build, and no living session there says code, that holds ${unread === 1 ? "its" : "their"} repository, so a merge is all that is known of ${unread === 1 ? "it" : "them"}.`;
}
