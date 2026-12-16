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
 * from far off may say no hypha: read before and again just before
 * the conclude. This machine keeps a
 * record of what it proposed, with a landing and no change that may
 * still be open. A cell asked for it; or the person did and a
 * conclude of it was held with nothing open but the merge
 * ({@link keepConcludeAwaits}), so its session gave the word that
 * delivery completes. Nothing else is open on it, as the seal reads
 * it (lib/mesh/open-on-quest.ts), and its record is whole. And every
 * landing is on every machine whose build holds its repository, with
 * none undone on trunk.
 *
 * A hypha with something else open is left as it is, and the cell
 * that asked for it is told once, from the machine, when what it
 * merged is delivered; so is one whose landing was undone. The
 * person is told nothing.
 *
 * The conclude is a bulk conclude's, which `undo` and `reopen` take
 * back: status, priority and the documents' stage. No scratch folder
 * is removed and no tree pruned, since no session gave the word. A
 * hypha so concluded is left for good: one opened again is never
 * concluded by delivery a second time.
 */

import { existsSync, statSync } from "node:fs";
import { join } from "node:path";
import {
	auditQuestRecord,
	isRecordSound,
} from "../../../lib/core/internal/quest/record-audit.ts";
import { createQuestState } from "../../../lib/core/quest/state.ts";
import { bulkConcludeOrRetire } from "../../../lib/core/quest/verbs/structural.ts";
import type { QuestIndex } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { askerSaid } from "../../../lib/internal/quest/fields/asker.ts";
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { writeWhole } from "../../../lib/internal/write-whole.ts";
import { FROM_PERSON, isAddress } from "../../../lib/mesh/address.ts";
import type { BuiltFrom } from "../../../lib/mesh/built-from.ts";
import {
	buildsSaid,
	concludeAwaits,
	type Delivery,
	deliveredLine,
	deliveryOf,
	heldAgainst,
	keepHeldAgainst,
	leaveForGood,
	leftOpenLine,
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

/** The most hyphae one turn holds against the builds, asking their host. */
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

/** Whether a change is merged onto trunk or closed, so its host has no more to say. */
function settled(change: OwnChange): boolean {
	const { stands } = change;
	return (
		stands?.state === "closed" ||
		(stands?.state === "merged" && stands.onTrunk === true)
	);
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
 * The hyphae delivery may conclude, the deepest first, so one under
 * another is concluded before the one above it is read: each keeps a
 * record in `dir` written within thirty days, is in `index` and not
 * sealed, has nobody on it as `heard` tells, was asked for by a cell
 * or had its conclude held for delivery, and has a landing and no
 * change still to settle. One whose record can't be read now is
 * passed over.
 */
function awaiting(
	dir: string,
	index: QuestIndex,
	heard: HeardOn,
	now: number,
): Awaiting[] {
	const found = questsKept(dir).flatMap((quest) => {
		const entry = index.quests.get(quest);
		if (entry === undefined || someoneOn(heard, index, quest)) return [];
		if (isSealedStatus(entry.doc.frontMatter.status)) return [];
		const said = askerSaid(index, quest);
		const cell = said !== undefined && said !== FROM_PERSON;
		if (!cell && !concludeAwaits(dir, quest)) return [];
		if (now - writtenAt(ownerFolder(dir, quest)) > LEFT_ASKED_FOR_MS) return [];
		try {
			const changes = ownChanges(dir, quest);
			if (!changes.every(settled) || landingsOf(changes).length === 0) {
				return [];
			}
			return [
				{
					quest,
					dir: entry.dir,
					title: entry.doc.title,
					asker: cell ? said : undefined,
					changes,
				},
			];
		} catch {
			// Its record unreadable now: read again next turn.
			return [];
		}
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
 * and nobody where its asker's name is no address.
 */
function tellOnce(
	pass: DeliveryPass,
	dir: string,
	one: Awaiting,
	text: string,
	now: number,
): void {
	if (wasSaid(dir, one.quest)) return;
	writeWhole(join(ownerFolder(dir, one.quest), SAID), `${now}\n`);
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
 * seal counts them, a record that is not whole counting as one.
 */
function openBeside(pass: DeliveryPass, dir: string, one: Awaiting): number {
	const open = openOnQuest(
		{
			questDir: one.dir,
			index: questsListed(pass.questsRoot),
			ownChanges: dir,
			waiting: pass.waiting,
		},
		one.quest,
	);
	const whole = isRecordSound(auditQuestRecord(one.dir));
	return openCount(open) + (whole ? 0 : 1);
}

/**
 * Conclude `one` as delivered, with the line that says by which
 * build; not one that was sealed while the hosts were asked.
 */
function conclude(
	pass: DeliveryPass,
	one: Awaiting,
	delivery: Extract<Delivery, { found: "delivered" }>,
): boolean {
	const now = questsListed(pass.questsRoot)?.quests.get(one.quest);
	if (now === undefined) return false;
	if (isSealedStatus(now.doc.frontMatter.status)) return false;
	if (!appendJourneyByPath(one.dir, deliveredLine(delivery))) return false;
	return bulkConcludeOrRetire(
		createQuestState({ questsRoot: pass.questsRoot }),
		"conclude",
		{ action: "conclude", id: one.quest },
	).ok;
}

/**
 * Hold the hyphae nobody is on against what the person's machines are
 * built from, and conclude each that is delivered with nothing else
 * open: answers the ones it concluded. `on` reads who is heard, on
 * any machine, or nothing where that can't be said, which holds
 * nothing. A node that gives no answer, or names
 * no build, holds nothing either. At most {@link MOST_HELD_A_TURN}
 * are held a turn, and none twice against the same builds.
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
		const open = openBeside(pass, dir, one);
		if (open > 0 && wasSaid(dir, one.quest)) {
			// Said already and still open: nothing to ask of anybody.
			keepHeldAgainst(dir, one.quest, builds);
			continue;
		}
		held += 1;
		const delivery = await deliveryOf(one.changes, {
			trunkHeld: pass.trunkHeld,
			built: async () => built,
			gh: pass.gh,
			now,
		});
		if (delivery.found === "unanswered") continue;
		if (delivery.found === "waits") {
			keepHeldAgainst(dir, one.quest, builds);
			continue;
		}
		if (delivery.found === "undone") {
			keepHeldAgainst(dir, one.quest, builds);
			tellOnce(pass, dir, one, undoneLine(named(one), delivery.changes), now);
			continue;
		}
		if (open > 0) {
			keepHeldAgainst(dir, one.quest, builds);
			const beside = `${count(open, "thing")} open beside what it merged`;
			tellOnce(pass, dir, one, leftOpenLine(named(one), delivery, beside), now);
			continue;
		}
		// Read again, since the asks took a while: a hypha a session came
		// to meanwhile is that session's to conclude.
		const still = await on();
		if (still === undefined || someoneOn(still, index, one.quest)) continue;
		if (!conclude(pass, one, delivery)) continue;
		leaveForGood(dir, one.quest);
		concluded.push(one.quest);
	}
	return concluded;
}
