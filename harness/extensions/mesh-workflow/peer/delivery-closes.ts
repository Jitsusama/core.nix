/**
 * Concluding a hypha no session is left on once what it merged is on
 * the person's machines, in the machine's turn at such hyphae
 * (left-quests.ts) and so in code alone: no model's turn, no word in
 * the conversation of the session whose clock takes the turn, and no
 * row or bell for the person, ever (lib/mesh/looks/delivered.ts says
 * why and what is never read as delivered).
 *
 * A hypha is concluded only where all of this holds. No session is
 * heard on it on any machine, a parked one counting as on it, and no
 * session its own record names is heard at all, since one heard
 * from far off may say no hypha. This machine keeps a
 * record of what it proposed, with a landing and no change that may
 * still be open. A cell asked for it; or the person did and a
 * conclude of it was held with nothing open but the merge
 * (lib/mesh/looks/awaited.ts), so its session gave the word that
 * delivery completes. Nothing else is open on it, as the seal reads
 * it (lib/mesh/open-on-quest.ts), and its record is whole. And every
 * landing is on every machine whose build holds its repository, with
 * none undone on trunk. All but the last are read before the hosts
 * are asked and again, afresh, just before the conclude, since the
 * asks take a while.
 *
 * A hypha with something else open is left as it is, and the cell
 * that asked for it is told once, from the machine, when what it
 * merged is delivered; so is one whose landing was undone. The
 * person is told nothing.
 *
 * A hypha a cell asked for that the person wrote in is theirs to
 * close, and is left the same way. No session is on it whose own
 * log a seal would read, so the logs of the sessions its record
 * names are read here as a seal reads those of its other sessions
 * (lib/internal/quest/sessions/wrote-in-another.ts): a line of
 * theirs in one leaves it open, and so does one of them this
 * machine can't read, which may hold one.
 *
 * The conclude is a bulk conclude's, which `reopen` takes back:
 * status, priority and the documents' stage. It is journalled as no
 * session's, so the `undo` of the session whose clock took the turn
 * never takes it for its own newest change. No scratch folder is
 * removed and no tree pruned, since no session gave the word. A
 * hypha is left for good before it is concluded, so one opened again
 * is never concluded by delivery a second time, whatever cut the
 * turn short between the two.
 *
 * A session that held the conclude or the retire of such a hypha on
 * a row for the person's word has ended, so nothing lowers that row,
 * and its next start would raise one over a hypha that is closed:
 * the conclude takes both acts out of every session's kept rows
 * (lib/guardian/kept-rows.ts).
 *
 * A hypha whose held conclude the person answered "Keep It Open" is
 * passed over: their word holds it open, and only a word of theirs
 * is newer. It is read from the kept row of the session they
 * answered, and kept beside the hypha's record from then on and
 * from each conclude asked after their answer, so a conclude asked
 * anew and not answered, and a swept file, lift nothing. A hypha
 * for whose conclude a row was raised is concluded only while that
 * row stands unanswered: a row gone from every session's kept rows
 * was answered, by a pick or a line they typed, and is read as
 * left. A hypha sealed by another road has both forgotten.
 *
 * One hypha whose record can't be read or written holds up no
 * other: it is passed over, and held again at a later turn.
 */

import { existsSync, statSync } from "node:fs";
import { join } from "node:path";
import {
	auditQuestRecord,
	isRecordSound,
} from "../../../lib/core/internal/quest/record-audit.ts";
import { createQuestState } from "../../../lib/core/quest/state.ts";
import { bulkConcludeOrRetire } from "../../../lib/core/quest/verbs/structural.ts";
import { dropKeptRowsOf, keptRowOf } from "../../../lib/guardian/kept-rows.ts";
import type { QuestIndex } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { askerRead } from "../../../lib/internal/quest/fields/asker.ts";
import {
	journalSession,
	setJournalSession,
} from "../../../lib/internal/quest/fields/structural-journal.ts";
import { wroteInAnother } from "../../../lib/internal/quest/sessions/wrote-in-another.ts";
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { FROM_PERSON, isAddress } from "../../../lib/mesh/address.ts";
import type { BuiltFrom } from "../../../lib/mesh/built-from.ts";
import { sealActKey } from "../../../lib/mesh/looks/awaited.ts";
import {
	askedOfThem,
	buildsSaid,
	concludeAwaits,
	type Delivery,
	deliveredLine,
	deliveryOf,
	forgetLeftOpen,
	heldAgainst,
	keepHeldAgainst,
	keepLeftOpen,
	keepOnce,
	keepTried,
	leaveForGood,
	leftOpen,
	leftOpenLine,
	triedAgainst,
	undoneLine,
} from "../../../lib/mesh/looks/delivered.ts";
import { LEFT_ASKED_FOR_MS } from "../../../lib/mesh/looks/left-quests.ts";
import {
	ownerFolder,
	questsKept,
} from "../../../lib/mesh/looks/own-changes.ts";
import {
	landingsOf,
	type OwnChange,
	ownChanges,
} from "../../../lib/mesh/looks/own-landed.ts";
import type { RunGh } from "../../../lib/mesh/looks/trunk-held.ts";
import {
	openCount,
	openOnQuest,
	questsListed,
} from "../../../lib/mesh/open-on-quest.ts";
import { count } from "../../../lib/ui/count.ts";

/** The most hyphae one turn holds against the builds, reading each and asking its host. */
export const MOST_HELD_A_TURN = 5;

/** The file, in a hypha's record, that says its asker was told of it. */
const SAID = ".delivery-said";

/** What a turn's delivery pass reads from and asks. */
export interface DeliveryPass {
	/** The folder of every hypha the machine holds. */
	readonly questsRoot: string;
	/** The folder of what each hypha has waiting on the person. */
	readonly waiting: string;
	/** The folder of what each commit holds of each trunk. */
	readonly trunkHeld: string;
	/** The machines that say what they are built from; nothing where no node answers. */
	readonly built: () => Promise<readonly BuiltFrom[] | undefined>;
	/** Runs `gh`; one that answers nothing asks no host. */
	readonly gh: RunGh;
	/** Tells the cell at an address a line, from the machine. */
	readonly tell: (to: string, text: string) => void;
}

/** Who is heard, on this machine and the others, a parked session among them. */
export interface HeardOn {
	/** The hyphae a session is on. */
	readonly hyphae: ReadonlySet<string>;
	/** Every session heard, whatever it says it is on. */
	readonly sessions: ReadonlySet<string>;
}

/** How many hyphae above one are counted, against a loop. */
const MOST_ABOVE = 16;

/** A hypha nobody is on that delivery may conclude. */
interface Awaiting {
	readonly quest: string;
	readonly dir: string;
	readonly title: string | undefined;
	/** The cell that asked for it, or nothing where the person did. */
	readonly asker: string | undefined;
	readonly changes: readonly OwnChange[];
}

/**
 * Whether a change is closed or merged where its host placed it, onto
 * trunk or beneath another, so its host has no more to say. One
 * merged beneath another reaches trunk with the one it merged into,
 * which is settled or not by itself.
 */
function settled(change: OwnChange): boolean {
	const { stands } = change;
	return (
		stands?.state === "closed" ||
		(stands?.state === "merged" && stands.onTrunk !== undefined)
	);
}

/** Whether two readings of a hypha's changes are of the same, standing the same. */
function sameChanges(
	one: readonly OwnChange[],
	other: readonly OwnChange[],
): boolean {
	const said = (changes: readonly OwnChange[]) =>
		changes
			.map(({ url, stands }) => `${url} ${stands?.state} ${stands?.commit}`)
			.sort()
			.join("\n");
	return said(one) === said(other);
}

/** When a folder was last written, or never where it can't be read. */
function writtenAt(path: string): number {
	try {
		return statSync(path).mtimeMs;
	} catch {
		// Gone meanwhile: nothing to hold.
		return 0;
	}
}

/**
 * Whether somebody is on `quest` as `heard` tells it: a session that
 * says so, or one the hypha's own record names that is heard at all.
 */
function someoneOn(heard: HeardOn, index: QuestIndex, quest: string): boolean {
	if (heard.hyphae.has(quest)) return true;
	const named = index.quests.get(quest)?.doc.frontMatter.sessions ?? [];
	return named.some(({ id }) => heard.sessions.has(id));
}

/** How many hyphae stand above `quest` in `index`. */
function depthOf(index: QuestIndex, quest: string): number {
	let depth = 0;
	let at = index.quests.get(quest)?.doc.frontMatter.parent ?? null;
	while (at !== null && depth < MOST_ABOVE) {
		depth += 1;
		at = index.quests.get(at)?.doc.frontMatter.parent ?? null;
	}
	return depth;
}

/**
 * Whether the person left the conclude of `quest` undone, as its
 * record in `dir` or the sessions' kept rows say: a row of it says
 * they left it, or one was raised for it and none stands. Kept
 * beside the record once read, so it holds past the file that said
 * it. A row that stands unanswered, and a hypha no row was raised
 * for, are not left.
 */
function leftOpenByThem(dir: string, quest: string): boolean {
	if (leftOpen(dir, quest)) return true;
	const row = keptRowOf(sealActKey("conclude", quest));
	if (row === "stands") return false;
	if (row === undefined && !askedOfThem(dir, quest)) return false;
	keepLeftOpen(dir, quest);
	return true;
}

/**
 * `quest` as a hypha delivery may conclude, or nothing where it may
 * not: it keeps a record in `dir` written within thirty days, is in
 * `index` and not sealed, has nobody on it as `heard` tells, has a
 * landing and no change still to settle, was asked for by a cell or
 * had its conclude held for delivery with the changes it has now,
 * and the person did not leave its conclude undone. One whose record
 * can't be read now is passed over.
 */
function awaitingOne(
	dir: string,
	index: QuestIndex,
	heard: HeardOn,
	quest: string,
	now: number,
): Awaiting | undefined {
	const entry = index.quests.get(quest);
	if (entry === undefined || someoneOn(heard, index, quest)) return undefined;
	if (isSealedStatus(entry.doc.frontMatter.status)) {
		// Sealed by another road: a word from before it holds nothing after.
		if (leftOpen(dir, quest) || askedOfThem(dir, quest)) {
			forgetLeftOpen(dir, quest);
		}
		return undefined;
	}
	if (now - writtenAt(ownerFolder(dir, quest)) > LEFT_ASKED_FOR_MS) {
		return undefined;
	}
	// A record known by its split alone says nothing of who asked the
	// start, and only a seal asks its node: here it is theirs.
	const read = askerRead(index, quest);
	const said = read?.split === true ? undefined : read?.asker;
	const cell = said !== undefined && said !== FROM_PERSON;
	try {
		const changes = ownChanges(dir, quest);
		if (!changes.every(settled) || landingsOf(changes).length === 0) {
			return undefined;
		}
		const urls = changes.map(({ url }) => url);
		if (!cell && !concludeAwaits(dir, quest, urls)) return undefined;
		if (leftOpenByThem(dir, quest)) return undefined;
		return {
			quest,
			dir: entry.dir,
			title: entry.doc.title,
			asker: cell ? said : undefined,
			changes,
		};
	} catch {
		// Its record unreadable now: read again next turn.
		return undefined;
	}
}

/**
 * The hyphae delivery may conclude ({@link awaitingOne}), the deepest
 * first, so one under another is concluded before the one above it
 * is read.
 */
function awaiting(
	dir: string,
	index: QuestIndex,
	heard: HeardOn,
	now: number,
): Awaiting[] {
	const found = questsKept(dir).flatMap((quest) => {
		const one = awaitingOne(dir, index, heard, quest, now);
		return one === undefined ? [] : [one];
	});
	const depth = new Map(
		found.map(({ quest }) => [quest, depthOf(index, quest)]),
	);
	return found.sort(
		(a, b) =>
			(depth.get(b.quest) ?? 0) - (depth.get(a.quest) ?? 0) ||
			a.quest.localeCompare(b.quest),
	);
}

/** Whether the asker of `quest` was told of it already. */
function wasSaid(dir: string, quest: string): boolean {
	return existsSync(join(ownerFolder(dir, quest), SAID));
}

/**
 * Tell the cell that asked for `one` a line, once: never the person,
 * and nobody where its asker's name is no address. That it was said
 * is kept first and by one caller alone, so two turns taken at once
 * say it once, and a line that can't be kept as said is not said.
 */
function tellOnce(
	pass: DeliveryPass,
	dir: string,
	one: Awaiting,
	text: string,
	now: number,
): void {
	if (!keepOnce(dir, one.quest, SAID, now)) return;
	if (one.asker !== undefined && isAddress(one.asker)) {
		pass.tell(one.asker, text);
	}
}

/** A hypha as a line names it: its id and what it is called. */
function named(one: Awaiting): string {
	const { quest: id, title } = one;
	return title ? `${id} (${title})` : id;
}

/**
 * How many things stand open on `one` beside what it merged, as the
 * seal counts them among the hyphae of `index`, a record that is not
 * whole counting as one.
 */
function openBeside(
	pass: DeliveryPass,
	dir: string,
	index: QuestIndex,
	one: Awaiting,
): number {
	const open = openOnQuest(
		{
			questDir: one.dir,
			index,
			ownChanges: dir,
			waiting: pass.waiting,
		},
		one.quest,
	);
	const whole = isRecordSound(auditQuestRecord(one.dir));
	return openCount(open) + (whole ? 0 : 1);
}

/** What a cell's hypha has that makes it the person's to close, as its asker is told. */
const THEIRS_BY = {
	wrote: "a line of the person's in one of its sessions",
	unread:
		"a session this machine can't read, which the person may have written in",
} as const;

/**
 * What `one` has that makes it the person's to close, as
 * {@link THEIRS_BY} says it, or nothing: a cell asked for it and a
 * session its record names among the hyphae of `index` holds a line
 * of theirs, or can't be read on this machine. One the person asked
 * for had its conclude held on their session's word already.
 */
function theirsBy(index: QuestIndex, one: Awaiting): string | undefined {
	if (one.asker === undefined) return undefined;
	const named = index.quests.get(one.quest)?.doc.frontMatter.sessions ?? [];
	const by = wroteInAnother(one.dir, named, undefined);
	if (by === undefined) return undefined;
	// Words after a session asked them are a line of theirs here too.
	return THEIRS_BY[typeof by === "string" ? by : "wrote"];
}

/** Whether `quest` reads as sealed now among the hyphae under `root`. */
function sealedNow(root: string, quest: string): boolean {
	const status = questsListed(root)?.quests.get(quest)?.doc.frontMatter.status;
	return status !== undefined && isSealedStatus(status);
}

/**
 * Run `act` with what it journals being no session's, and not the
 * newest change of the session whose clock took this turn, whose
 * `undo` would else take back what it never did.
 */
function asNobody<T>(act: () => T): T {
	const author = journalSession();
	setJournalSession(undefined);
	try {
		return act();
	} finally {
		setJournalSession(author);
	}
}

/**
 * Conclude `quest` as a bulk conclude does, journalled as no
 * session's: whether this call sealed it. One sealed already is not
 * this call's, and one whose conclude threw is, where it reads as
 * sealed after.
 */
function sealed(root: string, quest: string): boolean {
	try {
		const result = asNobody(() =>
			bulkConcludeOrRetire(createQuestState({ questsRoot: root }), "conclude", {
				action: "conclude",
				id: quest,
			}),
		);
		const changes = result.ok ? result.details?.changes : undefined;
		return Array.isArray(changes) && changes.length > 0;
	} catch {
		// Cut short: what the README says now is what happened.
		return sealedNow(root, quest);
	}
}

/**
 * Conclude `one` as delivered and then say in its Journey by which
 * build: whether this call concluded it. It is left for good first,
 * so nothing that cuts the turn short leaves it to be concluded by
 * delivery twice; one that could not be concluded and stands open is
 * held against `builds` as any other, to be held again at the next.
 */
function conclude(
	pass: DeliveryPass,
	dir: string,
	one: Awaiting,
	delivery: Extract<Delivery, { found: "delivered" }>,
	builds: string,
): boolean {
	leaveForGood(dir, one.quest);
	if (!sealed(pass.questsRoot, one.quest)) {
		if (!sealedNow(pass.questsRoot, one.quest)) {
			keepHeldAgainst(dir, one.quest, builds);
		}
		return false;
	}
	try {
		appendJourneyByPath(one.dir, deliveredLine(delivery));
	} catch {
		// Concluded with the bulk conclude's line alone.
	}
	// The acts the seal holds for the person's word: done or moot now.
	dropKeptRowsOf([
		sealActKey("conclude", one.quest),
		sealActKey("retire", one.quest),
	]);
	return true;
}

/** What one turn's pass holds its hyphae against. */
interface Held {
	readonly built: readonly BuiltFrom[];
	/** The builds as one line ({@link buildsSaid}). */
	readonly builds: string;
	readonly now: number;
}

/**
 * Whether `one` may still be concluded as it was read: read afresh,
 * it has nobody on it, the same changes standing the same, nothing
 * open beside them and nothing that makes it the person's to close.
 */
async function standsYet(
	pass: DeliveryPass,
	dir: string,
	on: () => Promise<HeardOn | undefined>,
	one: Awaiting,
	now: number,
): Promise<boolean> {
	const still = await on();
	const fresh = questsListed(pass.questsRoot);
	if (still === undefined || fresh === undefined) return false;
	const again = awaitingOne(dir, fresh, still, one.quest, now);
	if (again === undefined || !sameChanges(again.changes, one.changes)) {
		return false;
	}
	return (
		openBeside(pass, dir, fresh, again) === 0 &&
		theirsBy(fresh, again) === undefined
	);
}

/**
 * Hold `one` against the builds of `held`, asking its changes' host,
 * and conclude it where it is delivered with nothing else open and
 * is not the person's to close ({@link theirsBy}): whether it was
 * concluded. What was found is kept against those
 * builds, but for no answer and for a hypha that changed while its
 * host was asked, which are tried again. The hyphae are listed
 * afresh for it, since one under it may have been concluded earlier
 * in the same turn.
 */
async function heldOne(
	pass: DeliveryPass,
	dir: string,
	on: () => Promise<HeardOn | undefined>,
	one: Awaiting,
	held: Held,
): Promise<boolean> {
	const index = questsListed(pass.questsRoot);
	if (index === undefined) return false;
	const open = openBeside(pass, dir, index, one);
	const theirs = theirsBy(index, one);
	if ((open > 0 || theirs !== undefined) && wasSaid(dir, one.quest)) {
		// Said already and still open: nothing to ask of anybody.
		keepHeldAgainst(dir, one.quest, held.builds);
		return false;
	}
	const delivery = await deliveryOf(one.changes, {
		trunkHeld: pass.trunkHeld,
		built: async () => held.built,
		gh: pass.gh,
		now: held.now,
	});
	if (delivery.found === "unanswered") return false;
	if (delivery.found === "waits") {
		keepHeldAgainst(dir, one.quest, held.builds);
		return false;
	}
	if (delivery.found === "undone") {
		keepHeldAgainst(dir, one.quest, held.builds);
		const line = undoneLine(named(one), delivery.changes);
		tellOnce(pass, dir, one, line, held.now);
		return false;
	}
	if (open > 0 || theirs !== undefined) {
		keepHeldAgainst(dir, one.quest, held.builds);
		const beside = `${count(open, "thing")} open beside what it merged`;
		const has = [open > 0 ? beside : undefined, theirs]
			.filter((held) => held !== undefined)
			.join(" and ");
		const line = leftOpenLine(named(one), delivery, has);
		tellOnce(pass, dir, one, line, held.now);
		return false;
	}
	if (!(await standsYet(pass, dir, on, one, held.now))) return false;
	return conclude(pass, dir, one, delivery, held.builds);
}

/**
 * Hold the hyphae nobody is on against what the person's machines are
 * built from, and conclude each that is delivered with nothing else
 * open: answers the ones it concluded. `on` reads who is heard, on
 * any machine, or nothing where that can't be said, which holds
 * nothing. A node that gives no answer, or names
 * no build, holds nothing either. At most {@link MOST_HELD_A_TURN}
 * are held a turn, none twice against the same builds once an answer
 * of it is kept, and none more often than a hypha is tried against
 * the same builds with no answer. That a hypha is tried is kept
 * before it is read, so one that can't be kept takes no place among
 * those held, and one that throws is passed over.
 */
export async function closeDelivered(
	pass: DeliveryPass,
	dir: string,
	on: () => Promise<HeardOn | undefined>,
	now: number,
): Promise<string[]> {
	const index = questsListed(pass.questsRoot);
	const there = await on();
	if (index === undefined || there === undefined) return [];
	const waiting = awaiting(dir, index, there, now);
	if (waiting.length === 0) return [];
	const built = await pass.built().catch(() => undefined);
	if (built === undefined || built.length === 0) return [];
	const builds = buildsSaid(built);
	const concluded: string[] = [];
	let held = 0;
	for (const one of waiting) {
		if (heldAgainst(dir, one.quest, builds)) continue;
		if (held === MOST_HELD_A_TURN) break;
		try {
			const tries = triedAgainst(dir, one.quest, builds) + 1;
			keepTried(dir, one.quest, builds, tries);
			held += 1;
			const at = { built, builds, now };
			if (await heldOne(pass, dir, on, one, at)) concluded.push(one.quest);
		} catch {
			// Its record or its README not to be read or written now: the
			// others are held all the same, and this one at a later turn.
		}
	}
	return concluded;
}
