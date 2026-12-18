/**
 * mesh_sprout's title: a piece of the session's own hypha started as a
 * ramus under it, in the one call.
 *
 * From a cloud machine `hypha inoculate` starts nothing, so a piece of
 * a hypha's work was sprouted naming no hypha and its session made a
 * hypha of its own at the top of the tree, dozens in a night. The
 * person's word is that a piece with a purpose of its own gets a ramus
 * under the one it serves, on every machine. So a call that gives the
 * piece's title has the hypha workflow germinate the ramus first,
 * over the bus, and names it to the sprout, whose node gives it to the
 * machine the lane lands on before anything starts there
 * (lib/mesh/sprout-ramus.ts).
 *
 * No road fails for it. Where no ramus is made, or the node begins
 * nothing for one, the piece starts as it did before a title was
 * taken, a cell that makes a hypha of its own, the ramus germinated
 * for it is taken back, and the answer says so and why. Where nothing
 * says whether a lane began, the ramus stands and the answer says how
 * to put it down.
 */

import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	askRamus,
	askRamusBack,
	type Ramus,
	type TakenBack,
} from "../../../lib/internal/quest/sessions/ramus-ask.ts";
import { questAddress } from "../../../lib/mesh/address.ts";

/** How a seat has a ramus made under its session's hypha, and taken back. */
export interface RamusRoad {
	readonly wanted: (title: string, note: string) => Promise<Ramus>;
	readonly back: (ramus: string, why: string) => Promise<TakenBack>;
}

/** The road a `session` asks for a ramus by, over `bus`; none with no bus. */
export function ramusOver(
	bus: EventBus | undefined,
	session: ExtensionContext,
): RamusRoad | undefined {
	if (!bus) return undefined;
	return {
		wanted: (title, note) => askRamus(bus, { title, note, session }),
		back: (ramus, why) => askRamusBack(bus, { ramus, why }),
	};
}

/** A ramus a piece's lane is to extend, and the hypha it is under. */
export interface PieceRamus {
	readonly ramus: string;
	readonly under: string;
	/** This call germinated it; one that stood already is false. */
	readonly made: boolean;
}

/** What a call's title comes to before any node is asked. */
export type Piece =
	/** No title: the start goes as it did before one was taken. */
	| { readonly kind: "untitled" }
	/** Nothing is asked, and why, ending on the call that works. */
	| { readonly kind: "refused"; readonly why: string }
	/** No ramus stands for it, so it starts as a cell of its own; why is said after. */
	| { readonly kind: "own"; readonly why: string }
	| ({ readonly kind: "ramus" } & PieceRamus);

/** What is said after a start whose title named no ramus, opening with why. */
const ownFor = (why: string): string =>
	`${why}, so the title named no ramus and the piece was asked as a cell of its own, which makes a hypha of its own.`;

/**
 * Why a title starts nothing from a session that asks its node's own
 * socket: that node gives no hypha on a sprout, and a lane it places
 * on a cloud machine would stand where the ramus isn't.
 */
const NOT_AT_THE_NODE =
	"this session asks its machine's own node, which gives no hypha to the machine a sprout lands on, so a title starts no ramus from here and nothing was asked. Germinate the ramus with hypha germinate (kind ramus, leading this hypha, this title, a note saying what done is) and start its session with hypha inoculate, which shares the ramus with the machine it names; or call mesh_sprout again with title left out, for a cell that makes a hypha of its own.";

/**
 * What the `title` of a call that hands over `words` comes to, from a
 * seat that reaches its node through the worker socket or not and has
 * the `road` it asks for a ramus by: the ramus its lane extends, or
 * why the piece starts as a cell of its own, or why nothing is asked.
 * `gives` says whether this machine's mycelium takes the word that
 * asks a hypha be given, and is asked before any ramus is, so a
 * machine from before it germinates none only to regress it.
 */
export async function pieceOf(
	title: string | undefined,
	words: string,
	seat: { readonly worker: boolean; readonly ramus?: RamusRoad },
	gives: () => Promise<boolean>,
): Promise<Piece> {
	const named = title?.trim();
	if (!named) return { kind: "untitled" };
	if (!seat.worker) return { kind: "refused", why: NOT_AT_THE_NODE };
	if (!seat.ramus) {
		return {
			kind: "own",
			why: ownFor("This session has no road to the hypha workflow"),
		};
	}
	if (!(await gives())) {
		return {
			kind: "own",
			why: ownFor(
				"This machine's mycelium is from before a sprout could ask that a hypha be given to the machine its session lands on",
			),
		};
	}
	const came = await seat.ramus.wanted(named, words.trim());
	if ("unanswered" in came) {
		return {
			kind: "own",
			why: ownFor("Nothing answered this session's ask for a ramus in time"),
		};
	}
	if ("none" in came) {
		return { kind: "own", why: ownFor("This session extends no hypha") };
	}
	if ("refused" in came) {
		return {
			kind: "own",
			why: ownFor(`No ramus was germinated (${came.refused})`),
		};
	}
	return { kind: "ramus", ...came };
}

/** A ramus as an answer names it: its tag, then its long id. */
const inFull = ({ ramus }: PieceRamus): string =>
	`${questAddress(ramus)} (${ramus})`;

/** What a start that began says of the ramus its lane extends. */
export function ramusSaid(piece: PieceRamus): string {
	const under = questAddress(piece.under);
	return piece.made
		? `Its session extends ramus ${inFull(piece)}, germinated under ${under} for this piece with the words as its note, and makes no hypha; this session stays on ${under}.`
		: `Its session extends ramus ${inFull(piece)}, which stood under ${under} with this title already, so none was germinated, and makes no hypha; this session stays on ${under}.`;
}

/**
 * What such a start says of the address its session's cell will stand
 * as: the ramus's tag, once the session extends it, which its first
 * words tell it to do.
 */
export function ramusAddressSaid(piece: PieceRamus): string {
	const tag = questAddress(piece.ramus);
	return `Its address will be ${tag} once its session extends the ramus, as its first words tell it to; where that is refused it says so to this session and does nothing more. Where the node sends it, a finding still comes to this session once the new session stands, opening with the address it stands as. Where the person asked for this start, tell them in this reply that it will stand as ${tag}; where the finding names another address, say that one to them in the reply that reads it.`;
}

/**
 * What an ask that named a ramus says where nothing tells whether a
 * lane began: the ramus stands, and how it is put down.
 */
export function ramusStands(piece: PieceRamus): string {
	const tag = questAddress(piece.ramus);
	const was = piece.made ? "germinated for this piece" : "named for this piece";
	return `Ramus ${inFull(piece)}, ${was}, stands under ${questAddress(piece.under)}: nothing says whether a lane began for it, so it was not taken back and the piece was asked no other way. If you ask again, give this title too, so this ramus is named and none is germinated beside it. Where no session comes to extend it, regress it with hypha regress, id ${tag} and a reason.`;
}

/**
 * What an ask that named a ramus says where its node answered that
 * the session at `address` extends it: the piece is in work, so it is
 * started no other way.
 */
export function ramusExtended(piece: PieceRamus, address: string): string {
	return `Ramus ${inFull(piece)} of this title stands under ${questAddress(piece.under)} and ${address} extends it, so the piece is in work already and was started no other way. Send ${address} what is new with mesh_send, or give another title for another piece.`;
}

/**
 * The names pieces were asked under as cells of their own, by this
 * process. An answer that may have started tells its session to ask
 * again under its name, and a title on that ask would name a ramus
 * to a start the node joins as the cell it is.
 */
const OWN_CELLS = new Set<string>();

/** Keep `name` as one a piece was asked under as a cell of its own. */
export function keptAsOwnCell(name: string): void {
	OWN_CELLS.add(name);
}

/** Whether a piece was asked under `name` as a cell of its own. */
export function wentAsOwnCell(name: string | undefined): boolean {
	return name !== undefined && OWN_CELLS.has(name);
}

/** What a titled ask under such a name says after its answer. */
export const UNDER_OWN_NAME =
	"The title was left out of this ask: under this name the piece was asked before as a cell of its own, and an ask again under it joins that start.";

/** Why a ramus no lane began for is regressed, as its record keeps it. */
export const NO_LANE_BEGAN =
	"mesh_sprout germinated it for a piece no lane began for, which started as a cell of its own";

/**
 * What a piece asked again as a cell of its own says after that
 * answer: what the piece `became`, a cell of its own or nothing, what
 * became of the ramus, taken `back` or not, and what the ask naming
 * it was answered (`reason`). The answer's words come last and in
 * marks, since they may be another machine's.
 */
export function ownCellSaid(
	piece: PieceRamus,
	reason: string,
	back: TakenBack | undefined,
	became: boolean,
): string {
	const tag = questAddress(piece.ramus);
	const first = `The piece was asked first as a lane extending ramus ${inFull(piece)}, and nothing began of it.`;
	const then = became
		? "So it was asked again naming no hypha and became a cell of its own, which makes a hypha of its own and extends no ramus."
		: "So it was asked again naming no hypha, as a cell of its own, which this answer opens with; an ask again under the name it gives is asked so too, whatever title it brings.";
	const regress = `regress it with hypha regress, id ${tag} and a reason`;
	const ramus = ((): string => {
		if (back === undefined) {
			return `Ramus ${tag} stood before this call and stands still: where no session comes to extend it, ${regress}.`;
		}
		return "back" in back
			? `Ramus ${tag}, germinated for it, was taken back.`
			: `Ramus ${tag}, germinated for it, could not be taken back (${back.stands}): ${regress}.`;
	})();
	return `${first} ${then} ${ramus} The first ask was answered: "${reason.replaceAll('"', "'")}"`;
}
