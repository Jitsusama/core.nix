/**
 * The cell a quest made now split from, as the session's node says,
 * when its start was counted, and the telling it came after.
 *
 * A session a cell starts on a person's machine is handed a seed, and
 * the quest made from it records the cell the seed names
 * (sprout-start.ts). A lane a cell sprouts from a cloud
 * machine is handed no seed: it is told who asked in its first words
 * and makes its quest by calling create. Nothing wrote the split
 * there, so on 16 December none of the four quests one cell started
 * that morning named the cell they came from, and how many cells are
 * started by cells could be read from no quest.
 *
 * So the first quest such a session makes says it: the one made while
 * no quest is loaded, which is the start's own work. The cell is the
 * one its node's book counted the start toward, asked of the node
 * through the worker socket and not read from the words the session
 * was started with. A start a cell asked on another machine is counted
 * toward nobody where it lands, so there the cell is the one the
 * relayed ask names, read as the hypha's asker is
 * (./cell-asked-at-birth.ts), and the time the one that ask says. One
 * made later, with a quest loaded, is that
 * quest's work and splits from no cell by this.
 *
 * Only the first: the node says the same of a hold for as long as it
 * stands, so a quest made once the first was let go would count one
 * start again. That the split was said is kept in the session's log,
 * which a rollover carries, and a session whose log says so asks no
 * more.
 *
 * Joel, that day: «cells should be auto-splitting.» A session is told
 * when its work has outgrown one cell (lib/mesh/outgrown.ts), and the
 * count of cells started on that telling, with nobody's word, could be
 * read nowhere but the machine that told it. A hypha's folder is what
 * its machine's node already shares home and home keeps. So the hypha
 * says two things more, and home counts its own hyphae: `split-at`,
 * when the node counted the start, and `split-told`, when the cell it
 * split from was last told the signs, as that cell's presence says on
 * this machine. The second is written only where the node's answer
 * names nobody's word but the cell's, and the telling was no later
 * than the start and no more than a day before it, the day the signs
 * are counted over: an older telling is of a day that has passed.
 *
 * What each is worth. `split-from` and `split-at` are the node's
 * word, of its own book. `split-told` is the word of the harness of
 * the cell it split from, about itself, read from a presence any
 * process on that machine can write. So it grants nothing, as a
 * seed's does not: the map draws the split, a count reads the three,
 * and who asked for the quest is said apart (../verbs/seal-asked.ts).
 * It is the LAST telling that presence held as the quest was made, so
 * a cell told again between the start and the quest's making leaves
 * none, and so does one whose presence this machine doesn't hold.
 */

import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../../lib/core/session/host.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { SPLIT_FROM } from "../../../lib/internal/quest/fields/split-from.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";
import {
	type CellStarted,
	cellStartedOwn,
} from "../../../lib/mesh/started-own.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";

/** The front matter key a hypha says when its node counted its start under. */
const SPLIT_AT = "split-at";

/**
 * The front matter key a hypha says under when the cell it split from
 * was last told that its work had outgrown one cell.
 */
const SPLIT_TOLD = "split-told";

/**
 * How long before a start a telling may be and still be the one the
 * start came after: the day the signs are counted over.
 */
const TOLD_WITHIN_MS = 24 * 60 * 60_000;

/** Every presence this machine holds, read off the thread. */
function presencesHere(): Promise<Presence[]> {
	return createPresences(join(stateDir("mesh-workflow"), "presence")).listed();
}

/**
 * When `cell` was last told the signs before a start counted at `at`,
 * as the `presences` that sign with its address say: the newest
 * telling no later than the start and within {@link TOLD_WITHIN_MS}
 * of it, as its presence keeps the time. Nothing where none says one.
 */
export function toldBefore(
	presences: readonly Pick<Presence, "addresses" | "outgrown">[],
	cell: string,
	at: number,
): string | undefined {
	const tellings = presences
		.filter((one) => one.addresses.includes(cell))
		.flatMap((one) => (one.outgrown ? [one.outgrown.toldAt] : []))
		.map((toldAt) => ({ toldAt, told: Date.parse(toldAt) }))
		.filter(({ told }) => told <= at && at - told <= TOLD_WITHIN_MS)
		.sort((a, b) => b.told - a.told);
	return tellings[0]?.toldAt;
}

/**
 * What the start `started` says in a hypha's front matter, with the
 * `presences` its machine holds read only where a telling could be
 * written: a start the node gave no time, or beside which a person's
 * word stands, says no telling and reads none.
 */
async function splitSaid(
	started: CellStarted,
	presences: () => Promise<readonly Presence[]>,
): Promise<Readonly<Record<string, string>>> {
	const split = { [SPLIT_FROM]: started.cell };
	if (started.at === undefined) return split;
	const counted = { ...split, [SPLIT_AT]: new Date(started.at).toISOString() };
	if (!started.unasked) return counted;
	let told: string | undefined;
	try {
		told = toldBefore(await presences(), started.cell, started.at);
	} catch {
		// A presence folder that can't be read says no telling: the
		// hypha is made all the same, with what its node said.
	}
	return told === undefined ? counted : { ...counted, [SPLIT_TOLD]: told };
}

/** The custom entry a session's log keeps that its start's split was said. */
const SPLIT_SAID_ENTRY = "split-said";

/** Whether the session's log says its start's split was said already. */
function saidBefore(ctx: ExtensionContext): boolean {
	try {
		return ctx.sessionManager
			.getBranch()
			.some(
				(entry) =>
					entry.type === "custom" && entry.customType === SPLIT_SAID_ENTRY,
			);
	} catch {
		// A log that can't be read says nothing was said.
		return false;
	}
}

/**
 * What a quest made now, in a session whose loaded quest is `loaded`,
 * says of the cell it split from: the cell this pi's node counted its
 * start toward, where no quest is loaded and the session's log says
 * of no quest before it that it split, when the node counted it, and
 * the telling that start came after, where there was one. Nothing
 * where a quest is loaded, where the machine names no worker socket,
 * in a conversation a host runs, whose node speaks of the host's
 * start alone, and where the node names no cell or gives no answer:
 * the quest is made all the same, and a later one may still say it.
 * Once the quest is written, {@link splitWasSaid} keeps that it was
 * said.
 */
export async function splitAtBirth(
	loaded: string | null | undefined,
	ctx: ExtensionContext,
	env: NodeJS.ProcessEnv = process.env,
	presences: () => Promise<readonly Presence[]> = presencesHere,
): Promise<Readonly<Record<string, string>>> {
	if (loaded || hosted()) return {};
	const socket = workerSocket(env);
	if (socket === undefined || saidBefore(ctx)) return {};
	const started = await cellStartedOwn(socket);
	return started === undefined ? {} : splitSaid(started, presences);
}

/**
 * Keep in the session's log that the quest just written says `said`
 * of the start's split, where it says a cell: only once it is
 * written, since a create that was refused after the node answered
 * said nothing, and the next quest is then the first.
 */
export function splitWasSaid(
	pi: ExtensionAPI,
	said: Readonly<Record<string, string>>,
): void {
	const cell = said[SPLIT_FROM];
	if (cell === undefined) return;
	try {
		pi.appendEntry(SPLIT_SAID_ENTRY, { cell });
	} catch {
		// A log that can't be written keeps nothing: a later quest of
		// this session would say the split again, and a count reads
		// each pair of cell and time once.
	}
}
