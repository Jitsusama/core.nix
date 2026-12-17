/**
 * A new hypha's session told, once, of the live cells whose work
 * reads closest to its own (lib/mesh/neighbours.ts).
 *
 * The reading is made at the first prompt the session's own presence
 * says its work, and kept as a `told` line of the hypha's record with
 * the cells it named, none where none read close. That line is what
 * stops a second reading: a newcomer is told of the neighbours it had
 * at its start, and a cell that starts later beside it is the one
 * told then. The note stands a few hours, naming only the cells of
 * that line that still run, and then goes: by then the session has
 * read them or built past the point where reading helps.
 *
 * The line also lets a measure count how many starts met a near
 * neighbour, and against `holds` lines about the same, how many of
 * those two cells then settled.
 */

import { join } from "node:path";
import {
	ABOUT_OUTCOME,
	beganLately,
	neighboursOf,
	neighboursSaid,
	type Working,
	worksOf,
} from "../../../../lib/mesh/neighbours.ts";
import { keepOverlap, overlapsOf } from "../../../../lib/mesh/overlap.ts";
import type { StandingContextWording } from "../../../../lib/prompt/standing.ts";

/** How the note reads in the prompt and as a change. */
export const NEIGHBOURS_STAND: StandingContextWording = {
	customType: "mesh-neighbours",
	inPrompt: (text) => `\n\n[Neighbours] ${text}`,
	changed: (text) =>
		`[Neighbours] Now: ${text ?? "no other hypha's work is said to read close to this one's as it stands."} This supersedes what was said of neighbours earlier.`,
};

/** How long a newcomer's note of its neighbours stands. */
export const NEIGHBOURS_SAID_FOR_MS = 6 * 60 * 60 * 1000;

/** What of a session's mesh the reading takes. */
export interface NeighboursOf {
	readonly peer:
		| {
				readonly session: string;
				readonly quest?: string;
				readonly signature: string;
		  }
		| undefined;
	readonly paths: { readonly quests?: string };
	readonly presences: { listed(): Promise<readonly Working[]> };
}

/** What a session's reading of its neighbours gives the wiring. */
export interface Neighbours {
	/** Read, before a run, whether the note is due and what it says. */
	refresh(): Promise<void>;
	/** What the session is told now, or nothing. */
	said(): string | null;
}

/**
 * What the session is told as this run begins: the note, nothing
 * (null), or no answer yet (undefined), where its own presence does
 * not say its work so far and the next prompt reads again.
 */
async function noteNow(
	m: NeighboursOf,
	now: number,
): Promise<string | null | undefined> {
	const peer = m.peer;
	if (peer?.quest === undefined || !m.paths.quests) return null;
	const quest = peer.quest;
	const questDir = join(m.paths.quests, quest);
	const told = overlapsOf(questDir).find(
		(line) => line.kind === "told" && line.about === ABOUT_OUTCOME,
	);
	if (told === undefined && !beganLately(quest, now)) return null;
	const works = worksOf(await m.presences.listed());
	if (told !== undefined) {
		if (now - Date.parse(told.at) >= NEIGHBOURS_SAID_FOR_MS) return null;
		return neighboursSaid(
			works.filter(
				(work) => work.quest !== quest && told.with.includes(work.address),
			),
		);
	}
	const own = works.find((work) => work.quest === quest);
	if (own === undefined) return undefined;
	const found = neighboursOf(own, works);
	keepOverlap(questDir, {
		kind: "told",
		at: new Date(now).toISOString(),
		quest,
		cell: peer.signature,
		session: peer.session,
		about: ABOUT_OUTCOME,
		with: found.map((work) => work.address),
	});
	return neighboursSaid(found);
}

/** This session's reading of the hyphae nearest its own. */
export function createNeighbours(
	m: NeighboursOf,
	asked: { readonly now?: () => number } = {},
): Neighbours {
	const now = asked.now ?? Date.now;
	let said: string | null = null;
	return {
		async refresh() {
			try {
				const note = await noteNow(m, now());
				if (note !== undefined) said = note;
			} catch {
				// Presences or the record unreadable now: what was said
				// stands, and the next run reads again.
			}
		},
		said: () => said,
	};
}
