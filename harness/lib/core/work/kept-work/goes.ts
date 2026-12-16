/**
 * When work the harness kept for a session that ended may go, and
 * the taking of it.
 *
 * A sweep takes an ended tree only once its work has a place of its
 * own: a commit under `refs/pi-aside/` (`../sweep-put-aside.ts`), or,
 * for a tree git won't read, a folder beside the trees set aside
 * holding every file its checkout didn't write (`../set-aside/`).
 * Until 16 December nothing took either back, so each machine kept
 * every one for good, and nobody was told how long it had. By the
 * ruling of that day each is kept {@link SWEEP_NUMBERS.keptWorkDays}
 * days from its making and then goes, whoever it was kept for having
 * been told so at the keeping.
 *
 * What is taken here can't be put back, so everything fails toward
 * keeping:
 *
 * - a thing whose making can't be dated, or is dated ahead of now,
 *   stays;
 * - a thing that names whose it was stays while one of those hyphae
 *   has a living session on this machine, and stays where that
 *   reading isn't whole, since what went unread may be the session
 *   that lives;
 * - a thing that names nobody is judged by its days alone, as the
 *   ruling says: no record says whose it was, so no reading could
 *   keep it;
 * - a thing whose record says it was claimed and lists no hypha, or
 *   fewer than claimed it, stays until a hand takes it;
 * - a thing its lister says something works in stays this run, asked
 *   before the run's pause and again after it, so last before it goes.
 *
 * A run told it only lists takes nothing: it names each thing that
 * would go, so a machine's first run of the rule says what it is
 * about to lose a run before any of it goes. Each taking is told to
 * `taking` before it is made, so a run that dies in one leaves a
 * word of it.
 *
 * One run takes {@link SWEEP_NUMBERS.keptWorkTakes} at most, the
 * oldest first, and says each by name, with its size and commit where
 * it has them: the journal's line is the only word left of it. Which
 * hyphae live is read once a run, and only where something is past
 * its days.
 */

import { basename } from "node:path";
import { oneLine } from "../stranded.ts";
import { KEPT_WORK_HOLDS_MS, SWEEP_NUMBERS } from "../sweep-numbers.ts";

/** A day, in milliseconds: what a thing's age is said in. */
const DAY = KEPT_WORK_HOLDS_MS / SWEEP_NUMBERS.keptWorkDays;

/** One piece of work kept for a session that ended. */
export interface KeptWork {
	/** What it is, as a line says it: `ref` or `folder`. */
	readonly kind: string;
	/** Its name, whole: the ref with its repository, or the folder's path. */
	readonly name: string;
	/** When it was made, in milliseconds since the epoch; no number where nothing says. */
	readonly madeAt: number;
	/** The hyphae its record says it was kept for; none where it names none. */
	readonly hyphae?: readonly string[];
	/** Set where its record names more hyphae than it lists, so it stays. */
	readonly hyphaeMore?: true;
	/**
	 * Set where no run has named it yet, as a ref in a repository first
	 * read this run: past its days it is listed, and not taken.
	 */
	readonly listsFirst?: true;
	/** The name of the tree it came from, which a hypha may still list a tree by. */
	readonly tree?: string;
	/**
	 * Whether `path`, a tree a living hypha lists, is the place this
	 * was kept from, where its lister can say that closer than a name.
	 */
	keptFrom?(path: string): boolean;
	/** The commit it names, whole. */
	readonly commit?: string;
	readonly files?: number;
	readonly bytes?: number;
	/** Why it stays this run whatever its days, asked last before it goes. */
	staysFor?(): Promise<string | undefined> | string | undefined;
	/** Remove it. Throws where it won't go. */
	take(): Promise<void> | void;
}

/** A hypha with a living session on this machine, and the trees it lists. */
export interface LivingHypha {
	readonly id: string;
	readonly trees: readonly string[];
}

/** Which hyphae live, or why that couldn't be read whole. */
export type LivingRead =
	| { readonly living: readonly LivingHypha[] }
	| { readonly unread: string };

/** What a run is given to judge and take kept work. */
export interface KeptWorkAsk {
	readonly things: readonly KeptWork[];
	/** Reads which hyphae live; asked once, and only where something is due. */
	living(): Promise<LivingRead> | LivingRead;
	/** Now, in milliseconds since the epoch. */
	readonly now?: number;
	/** The days a thing is kept; the table's where none is given. */
	readonly days?: number;
	/** The most one run takes; the table's where none is given. */
	readonly takes?: number;
	/** Set to have the run name what would go and take none of it. */
	readonly lists?: boolean;
	/** Why the run takes nothing more, asked before each take. */
	standsDownFor?(): string | undefined;
	/** The pause a paced run makes before each take. */
	between?(): Promise<void>;
	/** Told of each thing as its taking begins, before anything of it goes. */
	taking?(thing: TookKept): void;
}

/** One thing a run took, as its line says it. */
export interface TookKept {
	readonly kind: string;
	readonly name: string;
	/** The whole days it had stood. */
	readonly days: number;
	readonly commit?: string;
	readonly files?: number;
	readonly bytes?: number;
}

/** What a run says of the kept work it found. */
export interface KeptWorkSaid {
	/** How many things stand, as the run found them. */
	stands: number;
	/** The days one is kept. */
	days: number;
	/** How many are past their days. */
	due: number;
	took: TookKept[];
	/** On a run that only lists: those that would go, the oldest first. */
	listed?: TookKept[];
	/** How many more would go than `listed` names. */
	listedMore?: number;
	/** Those past their days that stay all the same, and why: the first of them. */
	kept: { name: string; why: string }[];
	/** How many more stay than `kept` names. */
	keptMore?: number;
	/** How many past their days this run left for a later one, having taken its share. */
	left?: number;
	/** Why the reading of living hyphae wasn't whole. */
	unread?: string;
	/** Why the run stopped taking, where it was told to. */
	stoodDownFor?: string;
}

/** The most things a line names as staying. */
const KEPT_SAID = 5;

/** The most things a run that only lists names. */
const LISTED_SAID = 200;

/**
 * Why the thing stays for a hypha that lives, by what `read` says, or
 * nothing where no living hypha is its own. One that names nobody, by
 * hypha or by tree, is never kept here; one claimed by more than it
 * lists always is, asked first, since it may list none at all.
 */
function livesFor(thing: KeptWork, read: LivingRead): string | undefined {
	if (thing.hyphaeMore) {
		return "its record names more hyphae than it lists, so none can be read as ended";
	}
	const named = thing.hyphae !== undefined && thing.hyphae.length > 0;
	if (!named && thing.tree === undefined && thing.keptFrom === undefined) {
		return undefined;
	}
	if ("unread" in read) {
		return `which hyphae have a living session couldn't be read whole (${read.unread})`;
	}
	for (const hypha of read.living) {
		if (thing.hyphae?.includes(hypha.id)) {
			return `${hypha.id}, which it was kept for, has a living session`;
		}
		if (
			thing.tree !== undefined &&
			hypha.trees.some((tree) => basename(tree) === thing.tree)
		) {
			return `${hypha.id}, which has a living session, lists a tree of its name`;
		}
		if (hypha.trees.some((tree) => thing.keptFrom?.(tree) === true)) {
			return `${hypha.id}, which has a living session, lists the tree at its place`;
		}
	}
	return undefined;
}

/**
 * Take those of `ask.things` past their days that nothing keeps, the
 * oldest first, as far as the run's share goes, and say what stands,
 * what went and what stays. Never throws for a thing: one that can't
 * be judged or won't go stays and is said.
 */
export async function keptWorkGoes(ask: KeptWorkAsk): Promise<KeptWorkSaid> {
	const now = ask.now ?? Date.now();
	const days = ask.days ?? SWEEP_NUMBERS.keptWorkDays;
	const most = ask.takes ?? SWEEP_NUMBERS.keptWorkTakes;
	const age = (thing: KeptWork) => now - thing.madeAt;
	// A date that is no number compares as false, and one ahead of now
	// gives no days: both stay.
	const due = ask.things
		.filter((thing) => age(thing) >= days * DAY)
		.sort((a, b) => a.madeAt - b.madeAt);
	const said: KeptWorkSaid = {
		stands: ask.things.length,
		days,
		due: due.length,
		took: [],
		kept: [],
	};
	if (due.length === 0) return said;
	let read: LivingRead;
	try {
		read = await ask.living();
	} catch (error) {
		read = { unread: error instanceof Error ? error.message : String(error) };
	}
	if ("unread" in read) said.unread = oneLine(read.unread);
	let stays = 0;
	let left = 0;
	let wouldGo = 0;
	const sayOf = (thing: KeptWork): TookKept => ({
		kind: thing.kind,
		name: oneLine(thing.name),
		days: Math.floor(age(thing) / DAY),
		...(thing.commit === undefined ? {} : { commit: thing.commit }),
		...(thing.files === undefined ? {} : { files: thing.files }),
		...(thing.bytes === undefined ? {} : { bytes: thing.bytes }),
	});
	if (ask.lists) said.listed = [];
	const keep = (thing: KeptWork, why: string) => {
		stays += 1;
		if (said.kept.length < KEPT_SAID) {
			said.kept.push({ name: oneLine(thing.name), why: oneLine(why) });
		}
	};
	for (const thing of due) {
		const lives = livesFor(thing, read);
		if (lives !== undefined) {
			keep(thing, lives);
			continue;
		}
		if (ask.lists || thing.listsFirst) {
			said.listed ??= [];
			wouldGo += 1;
			if (said.listed.length < LISTED_SAID) said.listed.push(sayOf(thing));
			continue;
		}
		if (said.stoodDownFor !== undefined || said.took.length === most) {
			left += 1;
			continue;
		}
		const armed = ask.standsDownFor?.();
		if (armed !== undefined) {
			said.stoodDownFor = oneLine(armed);
			left += 1;
			continue;
		}
		let begun = false;
		try {
			// Asked before the pause, so a thing that stays costs the run
			// none, and again after it, so what the thing says of itself
			// is said the moment before it goes and not half a minute sooner.
			let busy = await thing.staysFor?.();
			if (busy === undefined && ask.between !== undefined) {
				await ask.between();
				busy = await thing.staysFor?.();
			}
			if (busy !== undefined) {
				keep(thing, busy);
				continue;
			}
			ask.taking?.(sayOf(thing));
			begun = true;
			await thing.take();
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			// A ref goes whole or not at all; a folder's removal that
			// failed may have taken part of it first.
			keep(
				thing,
				begun && thing.kind !== "ref"
					? `it wouldn't go whole, and part of it may be gone (${why})`
					: `it wouldn't go (${why})`,
			);
			continue;
		}
		said.took.push(sayOf(thing));
	}
	if (said.listed !== undefined && wouldGo > said.listed.length) {
		said.listedMore = wouldGo - said.listed.length;
	}
	if (stays > said.kept.length) said.keptMore = stays - said.kept.length;
	if (left > 0) said.left = left;
	return said;
}
