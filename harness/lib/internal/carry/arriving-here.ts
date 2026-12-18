/**
 * What the machine's pi-carry hands an arrival that only a room ever
 * exercises: the room's shared folders, whether a pi here runs the
 * arriving session by now, the telling of its trees as they come
 * ([`arrival-tells.ts`](arrival-tells.ts)), and the quest's record of
 * each for this machine ([`listed-here.ts`](listed-here.ts)).
 *
 * No test can stand a room up under the script, whose folders are the
 * machine's own, so each of the first three was a line there that could be
 * dropped or turned with every test green: the session's record
 * counted as no pi running where it couldn't be read, which moves a
 * tree from under one; a moved folder told of only as the arrival
 * ends, an hour on; no room at all, which puts nothing aside. Made
 * here from the folders it is given, a test holds each.
 *
 * What it doesn't do: say which folders are the machine's. The script
 * names them, and a script that named the wrong registry would still
 * pass every test here.
 */

import { treeTeller } from "./arrival-tells.ts";
import type { ArrivalLine, Arriving } from "./arrive.ts";
import { type Listings, listArrived, unlistedSaid } from "./listed-here.ts";
import { messageOf } from "./message.ts";
import type { ParentCame } from "./parent-laid.ts";
import { runsByRecord } from "./quest-here.ts";
import type { ScratchLaid } from "./scratch-laid.ts";
import { laidSaid } from "./scratch-laid-said.ts";
import type { PartsTaken } from "./scratch-parts-taken.ts";
import type { TakenSaid } from "./scratch-taken.ts";
import { scratchLacks, tellScratchLacks } from "./scratch-told.ts";
import { type TreesLeft, tellTreesLeft, treesLeftSaid } from "./trees-left.ts";

/** The machine's folders an arrival is made from, and how its lines are said. */
export interface ArrivingHere {
	readonly session: string;
	/** The folder of the quest arrived for, among this machine's quests. */
	readonly quest: string;
	/** The quest workflow's registry of session records. */
	readonly registry: string;
	/** Where sessions' steer inboxes lie. */
	readonly steers: string;
	/** The work broker's records. */
	readonly records: string;
	/** The room's shared folders; nothing on any other machine. */
	readonly room: Arriving["room"];
	/**
	 * What lays the arriving session's fence for its trees
	 * (arrival-fence.ts); left out, as a test does, none is laid.
	 */
	readonly fenceFor?: Arriving["fenceFor"];
	/** Says a line where the arrival's lines go. */
	readonly say: (line: ArrivalLine) => void;
	/**
	 * Hears of a telling that couldn't be written, and of what of the
	 * quest's scratch stayed.
	 */
	readonly warn: (line: string) => void;
}

/** What {@link arrivingHere} makes for an arrival. */
export interface ArrivesHere {
	/** What `arrive` is handed of this machine. */
	readonly arriving: Pick<
		Arriving,
		| "room"
		| "fenceFor"
		| "runsHere"
		| "moved"
		| "say"
		| "scratchLaid"
		| "archiveTaken"
		| "partsTaken"
		| "parentCame"
		| "treesLeft"
	>;
	/**
	 * What of the quest's scratch the arrival laid, the trees its
	 * carry left where they stood, and the trees it listed in its
	 * quest's record for this machine or couldn't, as its records say
	 * them; nothing of each where the arrival was told nothing of it.
	 * With it, what an earlier arrival's record says of its scratch's
	 * archive taken away since, carried on, and what became of the
	 * whole log its session's file was rolled from (parent-laid.ts).
	 */
	readonly laid: () => Partial<TakenSaid> &
		Partial<ParentCame> & {
			readonly scratch?: ScratchLaid;
			/** What an earlier arrival's record says of its parts taken, carried on. */
			readonly scratchPartsTaken?: PartsTaken;
			readonly treesLeft?: TreesLeft;
			readonly listed?: Listings["listed"];
			readonly unlisted?: Listings["unlisted"];
		};
	/** Every line the arrival said, in order. */
	readonly said: ArrivalLine[];
	/**
	 * Tells what is left to tell once the arrival has said its last
	 * line, the trees its carry left and the scratch it lacks among it
	 * where its log was placed here and `tell` says the session may be
	 * told; answers the steers' file names. `record` is where the
	 * arrival's record lies, where one was written.
	 */
	readonly ended: (tell: boolean, record?: string) => readonly string[];
}

/**
 * What an arrival of `here.session` on this machine is handed. A
 * session's record that can't be read, or that can't say whether its
 * pi runs, counts as a pi running it: the arrival would otherwise put
 * aside a tree that pi works in. A folder moved is told of as its
 * tree came, before the records are asked of it, which may wait on
 * their locks: an arrival killed after that would otherwise leave
 * what the session left here where nothing says. Each line is kept
 * as it is said, for what is left to tell as the arrival ends. The
 * trees its carry left, and what of its scratch it lacks
 * (scratch-told.ts), are told to the session only once its log is
 * placed here, by the last word the arrival said of it, and only
 * where whoever ends the arrival says to tell: a steer waits on a
 * session that starts, an arrival that didn't end whole starts none
 * and is tried again, which would tell once for each try, and a copy
 * of the session here that answers its address would take the word
 * of a carry it never made. The tellings of trees on this machine
 * beside it hold for whichever copy answers, and go either way. A
 * telling withheld, or one that can't be written, is said to `warn`,
 * and its record names the trees and the scratch either way. The
 * trees that came are listed in their quest's record for this
 * machine, where the quest lists them on another, as the arrival
 * first says which sessions stand here: once, after every tree, when
 * the quest's README is likeliest to have come, and before any pi
 * starts. A tree the work records weren't told the session holds is
 * left out, as one that stood here before or that another session's
 * done file named. An arrival stopped before that line lists none,
 * and the one made again does. What couldn't be written is said to
 * `warn`, and kept for the arrival's record, which a held arrival's
 * reader sees where its stderr is gone.
 */
export function arrivingHere(here: ArrivingHere): ArrivesHere {
	const said: ArrivalLine[] = [];
	const { steers, session, records, warn, quest } = here;
	let listings: Listings | undefined;
	const listsOnce = () => {
		if (listings !== undefined) return;
		const came = said.flatMap((line) =>
			line.kind === "tree" &&
			line.did !== "refused" &&
			line.unheld === undefined
				? [line]
				: [],
		);
		listings = listArrived(quest, came);
		if (listings.unlisted !== undefined) warn(unlistedSaid(listings.unlisted));
	};
	const trees = treeTeller(steers, session, records, warn);
	let scratch: ScratchLaid | undefined;
	let taken: TakenSaid | undefined;
	let partsTaken: PartsTaken | undefined;
	let parent: ParentCame | undefined;
	let lacks: { readonly laid: ScratchLaid; readonly from: string } | undefined;
	let left: { readonly trees: TreesLeft; readonly from: string } | undefined;
	const placed = () => {
		// A stop heard while placing says, after the line that named the
		// session, that none stands here: the last such line is the word.
		const last = said.filter((line) => line.kind === "sessions").at(-1);
		return (
			last?.kind === "sessions" &&
			last.sessions.some(({ id }) => id === session)
		);
	};
	/**
	 * Gives the steer `of` something the carry didn't bring, where the
	 * session's log is placed and it may be told; `kept` says where
	 * that is read by whoever reads the arrival in its place.
	 */
	const toldAtEnd = (
		tell: boolean,
		of: string,
		kept: string,
		give: () => string,
	): string[] => {
		if (!placed()) return [];
		if (!tell) {
			warn(
				`${session} isn't steered of ${of}, since its arrival didn't end whole or a copy of it here may answer its address: ${kept}`,
			);
			return [];
		}
		try {
			return [give()];
		} catch (error) {
			warn(`couldn't tell ${session} of ${of}: ${messageOf(error)}`);
			return [];
		}
	};
	const toldOfLeft = (tell: boolean, record?: string): string[] => {
		const named = left;
		if (named === undefined) return [];
		return toldAtEnd(
			tell,
			"the trees its carry left",
			"they are named above, and in its arrival's record where one was written.",
			() => tellTreesLeft(steers, session, named.trees, named.from, record),
		);
	};
	const toldOfScratch = (tell: boolean, record?: string): string[] => {
		const lacking = lacks;
		if (lacking === undefined) return [];
		return toldAtEnd(
			tell,
			"the scratch it lacks",
			record === undefined
				? "its arrival's record says what, where one was written."
				: `its arrival's record says what, at ${JSON.stringify(record)}.`,
			() =>
				tellScratchLacks(steers, session, lacking.laid, lacking.from, record),
		);
	};
	return {
		arriving: {
			room: here.room,
			fenceFor: here.fenceFor,
			runsHere: () => runsByRecord(here.registry, session, true),
			moved: (line) => {
				trees.said(line);
			},
			say: (line) => {
				said.push(line);
				here.say(line);
				if (line.kind === "sessions") listsOnce();
			},
			scratchLaid: (laid, from) => {
				scratch = laid;
				lacks = scratchLacks(laid) ? { laid, from } : undefined;
				const line = laidSaid(laid, from);
				if (line !== undefined) warn(line);
			},
			archiveTaken: (said) => {
				taken = said;
			},
			partsTaken: (said) => {
				partsTaken = said;
			},
			parentCame: (came) => {
				parent = came;
			},
			treesLeft: (named, from) => {
				left = { trees: named, from };
				warn(treesLeftSaid(named, from));
			},
		},
		said,
		laid: () => ({
			...(scratch === undefined ? {} : { scratch }),
			...taken,
			...(partsTaken === undefined ? {} : { scratchPartsTaken: partsTaken }),
			...parent,
			...(left === undefined ? {} : { treesLeft: left.trees }),
			...(listings === undefined || listings.listed.length === 0
				? {}
				: { listed: listings.listed }),
			...(listings?.unlisted === undefined
				? {}
				: { unlisted: listings.unlisted }),
		}),
		ended: (tell, record) => [
			...trees.ended(said),
			...toldOfLeft(tell, record),
			...toldOfScratch(tell, record),
		],
	};
}
