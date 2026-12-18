/**
 * mesh_send's `need`: the word in `to` that asks for whichever live cell
 * works on what a message is about, found by the node's hubs and ties
 * (lib/mesh/need-route.ts), in place of asking an orchestrator to know.
 *
 * Only the cell found is written to, and as asked: a question to it is a
 * question to that one peer, and an fyi stays an fyi, so a need gives no
 * cell on its way a turn. A need nothing within reach works on is not
 * sent at all, and passed to nobody in its place: it is kept as lost, so
 * the measure counts it.
 *
 * A question or a finding so lost, said with what it is about, of
 * which no cell the node lists works on any word starts a cell of its
 * own, with nobody's word (need-start.ts), where this peer's node
 * knows which cell asks: the answer says where it began and what holds
 * it, and sends its asker to nobody else. A need some listed cell
 * works on a word of starts none, whether that cell is beyond the ties
 * walked, stopped this peer or has ended: a cell with no presence here
 * may be live on another machine, or back in a moment, and a second
 * cell beside it would split the needs about its work. Nor does an fyi.
 *
 * A cell a presence lists takes no need where it is parked and sent
 * nothing in the last day, or its presence says its hypha is sealed
 * (lib/mesh/need-passes-by.ts): it is passed by as an ended cell is,
 * said to its asker as at rest, never as ended, and not woken. A need
 * only such cells work on starts a cell as one no cell works on does.
 *
 * Nor does a need take a cell by one word alone where many cells work
 * on that word (lib/mesh/need-one-word.ts): the cell is passed by,
 * said to its asker with the word and how many work on it, and the
 * need goes on to a cell that works on more of it or starts one.
 *
 * A need sent says what it is on its message (lib/mesh/need-onward.ts),
 * so the cell found for it by shared words can say it is no work of its
 * own, and its asker's harness sends it on (need-sent-on.ts): routed
 * again past every cell that said so. Once no other cell works on a
 * word of it, or as many said so as a need is sent on past, it starts
 * a cell as one no cell works on does: three live cells' word that it
 * is nobody's is the network's.
 *
 * A need walks at most one cell by one word alone, on a short list of
 * cells as on a long one (lib/mesh/need-one-word.ts): once the cell it
 * reached so has turned it away, it is sent on only to a cell that
 * works on two words of it or more. Where none does it starts a cell
 * as one no cell works on does, and its asker is told which cell
 * turned it away, by which word, and that no other shares two.
 *
 * Otherwise the sender is told to name the peers it is
 * for or, not knowing who, to find the owner in mesh_groups, which
 * names what each peer works on, and ask it by address. Until 16
 * December the refusal named a cell above the asker to ask instead,
 * wherever one was: `orchestrator` under a mark, the head of its quest,
 * or a hub from use. That sent every need nobody held to the same few
 * cells, and the person found the hub and its spokes still standing.
 * So it names none, wherever the asker sits, and looks for none: the
 * find for a hub asked the node for a second listing on every lost
 * need. A need said with an about that is lost is answered from the
 * quests' records too (tools/recall.ts): where one holds it, the
 * refusal names the record, the cells on its quest now and what its
 * ended cells left, so who held it is heard with the refusal.
 *
 * A need finds who works on something and grants nothing, since a cell
 * is found by what it says it works on, its title, repository and
 * declared subjects: a yes, a ruling or a grant still comes only from
 * the person or from the work's owner, the peer whose own quest holds
 * it, which mesh_groups names apart from groups it joined, and each
 * answer says so.
 */

import { Type } from "@sinclair/typebox";
import { needNamed } from "../../../lib/mesh/group.ts";
import type { OneWordPassed } from "../../../lib/mesh/need-one-word.ts";
import {
	MOST_NOT_MINE,
	type NeedPut,
	type ReachedAlone,
} from "../../../lib/mesh/need-onward.ts";
import { atRest, restedCells } from "../../../lib/mesh/need-passes-by.ts";
import {
	LONGEST_WORD,
	MOST_WORDS,
	type NeedRecord,
	needId,
	partOfNumbered,
	saidAs,
	saysWord,
	wordsOf,
} from "../../../lib/mesh/need-route.ts";
import type { RestedCell } from "../../../lib/mesh/need-start.ts";
import { stoppedBy } from "../../../lib/mesh/stop.ts";
import { type Answer, answer, type Local, peers } from "./local.ts";
import { type StartSaid, startSaid } from "./need-start.ts";
import { heldByKey, recallForNeed } from "./recall.ts";
import type { SendDetails, SendParams } from "./send.ts";

/**
 * What a sent need's answer says of a cell found by shared words that
 * turns out not to work on it, so its asker doesn't send it again.
 */
const SENT_ON_IF_NOT_ITS =
	"If that cell says it is no work of its own, the need is sent on by itself, to the cell it names, the next that works on it or a cell of its own.";

/** What mesh_send takes for a need: what it is about, and that it is not this peer's. */
export const NEED_TAKES = {
	about: Type.Optional(
		Type.String({
			description:
				"With need in to: what the need is about, in a few words of the work, such as 'mycelium carry'; matched against what each cell works on. Left out, the text's words are used",
		}),
	),
	notMine: Type.Optional(
		Type.String({
			description:
				"With re naming a need that reached you and is no work of yours: the address of the cell that holds it, or unknown. The need then goes on by itself, to that cell, the next that works on it or a cell of its own; leave to out",
		}),
	),
};

/** What every need's answer says, since a fit is no owner. */
export const NEED_GRANTS_NOTHING =
	"A need finds who works on something; a yes, ruling or grant still comes only from the person or from the work's owner: the peer whose own hypha holds it (mesh_groups names each peer's own hypha), named by address.";

/**
 * What a lost need's refusal says to do when the asker can't name who it
 * is for, which is why it asked a need: the census names what each peer
 * works on, so the owner is found there and asked itself. The same
 * wherever the asker sits, and never a cell above it.
 */
export const FIND_WHO_OWNS_IT =
	"Not knowing who, find the owner in mesh_groups, which names what each peer works on and its own hypha, and ask it by address.";

/**
 * What a refused need's answer says of it beside what a send's does:
 * `lost` where the need was put and no live cell took it, the network
 * having counted it as lost, its asker alone working on it or a cell
 * having been started to hold it, and unset for a need that could not
 * be asked at all.
 */
export type NeedDetails = SendDetails & { readonly lost?: boolean };

/**
 * The intents a need no live cell holds starts a cell for: one that
 * wants an answer, and one for whoever owns what it is about. An fyi
 * is context alone, and a hold or a pivot is no need.
 */
const STARTS_A_CELL: ReadonlySet<string> = new Set(["question", "finding"]);

/**
 * A pain's id as a machine's count says it in the need it has a session
 * put: the same on every machine for the same refusal, so the hypha a
 * first need of it started is found by it from any other.
 */
const PAIN_KEY = /\bpain-[0-9a-f]{10}\b/u;

/** What `to` says once a need in it is read, or why it may not be sent. */
export type NeedRead =
	| {
			readonly to: string;
			readonly note?: string;
			/** The need its message carries to the cell found for it. */
			readonly need?: NeedPut;
			/** The cells at rest it passed by on its way to that cell. */
			readonly atRest?: readonly RestedCell[];
	  }
	| { readonly refused: Answer };

/** A need on its way on from cells that said it is none of theirs. */
export interface NeedOnward {
	/** The need's id, kept from its first sending. */
	readonly need: string;
	/** The cells that said so, first to last. */
	readonly passed: readonly string[];
	/**
	 * The first of them it reached by one word alone, where one was:
	 * past it the need goes only to a cell working on two words of it.
	 */
	readonly alone?: ReachedAlone;
}

/**
 * `to` with the word `need` read as the address of the live cell that
 * works on what the message is about: its `about`, or else its text.
 * `to` as written when it names no need. Given `onward`, it is that
 * need sent on: under its first id, and to no cell that turned it away.
 */
export async function needRead(
	at: Local,
	params: SendParams,
	now: number = Date.now(),
	onward?: NeedOnward,
): Promise<NeedRead> {
	const named = needNamed(params.to ?? "");
	if (!named.asked) return { to: params.to ?? "" };
	// `lost` where the need was asked and found no other cell, which a
	// caller that owes a need before it goes tells from one never asked.
	const refused = (why: string, lost = false): NeedRead => ({
		refused: answer(`Not sent: ${why}`, {
			sent: false,
			...(lost ? { lost } : {}),
		} satisfies NeedDetails),
	});
	const fromText = params.about === undefined;
	const written = params.about ?? params.text;
	const words = wordsOf(written);
	if (words.length === 0) {
		return refused(
			"a need goes to whichever cell works on what it is about, and nothing in it says what that is. Say it in about, in a few words of the work.",
		);
	}
	const [asker, ...selves] = at.peer.addresses;
	if (asker === undefined || !at.need) {
		return refused(
			"this peer has no address to ask a need from yet. Name the peers it is for by address.",
		);
	}
	const standing = await peers(at);
	// A text's words may hold a token, and a recall keeps its words, so
	// only a need said with an about is looked for in the records. What
	// they hold is said last, after the refusal's own word of whom to
	// name or ask, which other cells' notes must never stand before.
	const recorded = () =>
		fromText
			? Promise.resolve("")
			: recallForNeed(at, words, standing.present, now);
	// A peer that stopped this one is not written to, so it can't take
	// a need from it either; it is there, so it is live and may be found
	// through, since the need goes to its fit alone, and it is never said
	// to have ended, only to have stopped this peer when the need is lost.
	const stopped = new Set(
		stoppedBy(at.peer, standing.present).flatMap(
			({ stopper }) => stopper.addresses,
		),
	);
	const live = new Set(standing.present.flatMap((one) => one.addresses));
	// A cell there may still take no need: one parked that sent nothing
	// in the last day, or on a sealed hypha, is passed by as an ended one.
	const rest = atRest(standing.present);
	const need = onward?.need ?? needId(asker, now);
	const turned = onward?.passed ?? [];
	const alone = onward?.alone;
	// A cell for it, where this peer may start one: asked only of a need
	// said with what it is about, since a text's words may be anything,
	// and only where no listed cell works on any word of it.
	const cellFor = async (
		said: string,
		past: readonly RestedCell[] = [],
	): Promise<StartSaid | undefined> => {
		if (at.startForNeed === undefined || fromText) return undefined;
		if (!STARTS_A_CELL.has(params.intent)) return undefined;
		const came = await at.startForNeed({
			need,
			asker,
			words,
			about: said,
			text: params.text,
			intent: params.intent,
			at: now,
			// The cells at rest it passed by, so the cell started reads their
			// record first: told by the node's list, never the asker's words.
			...(past.length > 0 ? { atRest: past } : {}),
		});
		return startSaid(came, asker, now);
	};
	// The hypha that holds the pain this need carries a key of, asked of
	// the records once however often the need is weighed here. An fyi
	// wants nothing, so none is asked for one.
	let asked: Promise<string | undefined> | undefined;
	const holderOfPain = (): Promise<string | undefined> => {
		if (asked !== undefined) return asked;
		const key = STARTS_A_CELL.has(params.intent)
			? PAIN_KEY.exec(`${written} ${params.text}`)?.[0]
			: undefined;
		asked =
			key === undefined
				? Promise.resolve(undefined)
				: heldByKey(at, key, standing.present, now);
		return asked;
	};
	// One pain was put from three machines in seven hours and started a
	// cell each time. So a need carrying a pain's key starts none where a
	// hypha holds that key already: its asker is told the hypha, and its
	// cell is sent nothing, since every machine that counts the pain
	// would otherwise wake it.
	const heldAlready = async (why: string): Promise<NeedRead | undefined> => {
		if (fromText || at.startForNeed === undefined) return undefined;
		const holder = await holderOfPain();
		if (holder === undefined) return undefined;
		return refused(`${why} No cell was started for it: ${holder}`, true);
	};
	// Another pain was put by six sessions in thirteen hours, and each
	// need went to the live cell on the hypha that holds its key, which
	// answered six times. So on its first way such a need goes to nobody
	// either, whatever cell works on its words.
	if (turned.length === 0) {
		const holder = await holderOfPain();
		if (holder !== undefined) return refused(holder);
	}
	// A cell begun for a need takes time to stand and answer, and the
	// records may hold the answer now, so they are said here too. A need
	// a started cell holds was put, as one counted lost was.
	const held = async (why: string, cell: StartSaid): Promise<NeedRead> => ({
		refused: answer(
			`Not sent to a live cell: ${why}${cell.said}${await recorded()}`,
			{ sent: false, lost: true } satisfies NeedDetails,
		),
	});
	const found = await at.need(
		{
			need,
			asker,
			words,
			at: now,
			fromText,
			selves,
			...(turned.length > 0 ? { passed: turned } : {}),
		},
		(address) => live.has(address),
		(address) => stopped.has(address),
		rest,
		alone,
	);
	if (found === undefined) {
		// On 16 December the one need of 242 lost so on a cloud machine met
		// a node two seconds slow under load, and was told to ask by name.
		return refused(
			`no node answered to say which cell works on it, and a need is passed to nobody in its place. Ask again in a moment; if none answers then, name the peers it is for by address. ${FIND_WHO_OWNS_IT}`,
		);
	}
	const { oneWord } = found;
	const about = saidAs(found.words, written).join(" ");
	// A cell named as ended that a presence lists was passed by at rest.
	const passed = (found.ended ?? []).filter((one) => live.has(one));
	const past = restedCells(passed, standing.present);
	// Turned away by every cell that works on it, or by as many as it is
	// sent on past: the network was asked and it is nobody's, so it
	// starts a cell where this peer may, and is sent to no cell more.
	const spent = turned.length >= MOST_NOT_MINE;
	// Past a cell one word alone found, a need left with only words its
	// asker works on is one no other cell shares two words of.
	const noneLeft =
		found.words.length === 0 || (alone !== undefined && found.fit === asker);
	if (spent || (turned.length > 0 && noneLeft)) {
		// An asker that passed itself over said no such thing of its need.
		const away = turned.filter((one) => one !== asker);
		const said =
			away.length === 0
				? `${asker} asks it past itself`
				: `${away.join(", ")} said it is no work of ${away.length === 1 ? "its own" : "theirs"}`;
		const noOther =
			oneWord === undefined
				? "and no other cell works on a word of it"
				: `and no other cell works on more of it than ${oneWord.word}, a word ${oneWord.held} cells work on`;
		const why =
			spent || alone === undefined
				? `${said}, ${spent ? "as many as a need is sent on past" : noOther}.`
				: `${turnedAloneClause(alone, away, said)}.`;
		const holder = await heldAlready(why);
		if (holder !== undefined) return holder;
		const cell = await cellFor(saidAs(words, written).join(" "), past);
		if (cell?.holds) return held(why, cell);
		return refused(
			`${why} It is counted as lost and passed to nobody in its place.${cell?.said ?? ""} Name the peers it is for by address. ${FIND_WHO_OWNS_IT}`,
		);
	}
	// A need past a cell one word found, left with only words its asker
	// works on, is one no other cell works on more of, not the asker's.
	const ownAlone = oneWord !== undefined && found.fit === asker;
	if (found.words.length === 0 || ownAlone) {
		// Cells work on a word of it where one was passed by for working
		// on that word alone, so it is never said that none does.
		const none =
			oneWord === undefined
				? `no word of its ${fromText ? "text" : "about"} is one any cell works on`
				: `${oneWordClause(oneWord)}, and no cell there to take it works on more of it`;
		if (fromText) {
			return refused(
				`${none}, so it is counted as lost and passed to nobody in its place. Say what it is about in about, or name the peers it is for by address. ${FIND_WHO_OWNS_IT}`,
				true,
			);
		}
		const holder = await heldAlready(`${none}.`);
		if (holder !== undefined) return holder;
		const cell = await cellFor(saidAs(words, written).join(" "));
		if (cell?.holds) return held(`${none}.`, cell);
		return refused(
			`${none}, so it is counted as lost and passed to nobody in its place.${cell?.said ?? ""} Say it in other words of the work, or name the peers it is for by address. ${FIND_WHO_OWNS_IT}${await recorded()}`,
			true,
		);
	}
	const rested = [
		...atRestClauses(passed, rest.sealed),
		...(oneWord === undefined ? [] : [oneWordClause(oneWord)]),
	];
	const gone = (found.ended ?? []).filter((one) => !live.has(one));
	const ended = `${rested.map((clause) => ` ${clause}.`).join("")}${endedText(gone)}`;
	// On 24 November a need about "dates delivery" went by delivery alone,
	// the dates cell having left the node, and its asker heard nothing of
	// dates. Only when MOST_WORDS were kept may a word some cell holds
	// have been dropped, so then nothing is said of the rest; nor of a
	// text's words, which may hold a token, nor of a word past
	// LONGEST_WORD, which is a token, not a word of work. A joined id,
	// mesh-workflow or pi-host, is held by none whose title says mesh
	// workflow or pi host, yet its parts
	// routed it, so it goes unsaid when the words kept say it as routing
	// reads them: every part long and rare enough to be a word, and a
	// numbered id, leg-27, only whole, and its parts not apart from it,
	// since a leg-26 cell's leg is no work on it. A word kept that only
	// ended cells work on, which routing says, is said whatever was dropped.
	// Nor is a word many cells work on, by which alone no cell was taken
	// (lib/mesh/need-one-word.ts): cells work on it, so it is not said
	// that none does.
	const kept = new Set(found.words);
	const saying = new Set(words);
	// Nor a word cells work on alone of it, by which it went to none once
	// a cell one word alone found had turned it away.
	const common = new Set([...(oneWord?.common ?? []), ...(found.lone ?? [])]);
	const unworked = words.filter(
		(word) =>
			word.length <= LONGEST_WORD &&
			!saysWord(word, kept) &&
			!partOfNumbered(word, saying) &&
			!common.has(word),
	);
	// Each list is said in the asker's words: roll back, not roll-back.
	const unasked = (went: Went) =>
		unaskedText(
			fromText || found.words.length >= MOST_WORDS
				? []
				: saidAs(unworked, written),
			saidAs(found.unheld ?? [], written),
			saidAs(found.by ?? [], written),
			went,
		);
	if (found.fit === null && found.fellShort !== undefined) {
		return refused(
			`${ownerText(found, found.fellShort, about)}${unasked("owned")} It is counted as lost and passed to nobody in its place. Name ${found.fellShort} or another peer it is for by address if it will do. ${FIND_WHO_OWNS_IT}${await recorded()}`,
			true,
		);
	}
	if (found.fit === null) {
		// Past a cell at rest a need goes by the list of cells, so one lost
		// with no holder gone or stopping this peer is one no cell there to
		// take it works on, a cell that turned it away being there no more,
		// and starts a cell as such a need does: its asker would else name
		// the cell at rest, and wake it for what it may not hold.
		let unstarted = "";
		const stopping = (found.stopped ?? []).length > 0;
		if (rested.length > 0 && gone.length === 0 && !stopping) {
			const why = `${rested.join("; ")}, and no cell there to take it works on ${about}.`;
			const holder = await heldAlready(why);
			if (holder !== undefined) return holder;
			const cell = await cellFor(saidAs(words, written).join(" "), past);
			if (cell?.holds) return held(why, cell);
			unstarted = cell?.said ?? "";
		}
		// A peer that stopped this one refuses a send, so it isn't offered.
		const instead =
			(found.stopped ?? []).length > 0
				? "Name another peer it is for by address."
				: "Name the peers it is for by address.";
		return refused(
			`no live cell within three ties that hears this peer works on ${about}.${unasked("lost")}${ended}${stoppedText(found)} It is counted as lost and passed to nobody in its place.${unstarted} ${instead} ${FIND_WHO_OWNS_IT}${await recorded()}`,
			true,
		);
	}
	if (found.fit === asker) {
		return refused(
			`this peer works on all of ${about} itself, so there is no other cell to ask. Name the peers it is for by address if it is for someone else.`,
			true,
		);
	}
	// One shared word is what sends a need to a cell that doesn't hold it
	// (116 of the 218 needs one machine found a cell for on 16 December
	// 2026 were found so), and a record holds a need only where one
	// passage says two of its things. So where one word alone found the
	// cell and other words of the need found nobody, the asker also
	// hears what the records hold, last, as a lost need's asker does.
	const byOneWord = (found.by ?? []).length === 1 && unworked.length > 0;
	const records = byOneWord ? await recorded() : "";
	const alsoRecorded =
		records === ""
			? ""
			: ` One word alone found that cell, so it may not hold this.${records}`;
	return {
		to: [found.fit, named.to].filter((one) => one !== "").join(", "),
		note: `The need, about ${about}, went to ${found.fit}, which works on it; it was found along ${found.path.join(", then ")}.${unasked("sent")}${ended} ${SENT_ON_IF_NOT_ITS} ${NEED_GRANTS_NOTHING}${alsoRecorded}`,
		// Said in the words routing reads, each one word, so the cell's
		// answer sends it on about the same; a text's are those kept.
		need: {
			id: need,
			about: (fromText ? found.words : words)
				.filter((word) => word.length <= LONGEST_WORD)
				.slice(0, MOST_WORDS),
			by: found.by ?? [],
			passed: turned,
			...(alone === undefined ? {} : { alone }),
		},
		...(past.length > 0 ? { atRest: past } : {}),
	};
}

/**
 * What became of a need, as its words' sentence tells it: sent to its
 * fit, refused for an owner that ended, or lost with nothing found.
 */
type Went = "sent" | "owned" | "lost";

/**
 * The words of an about no cell works on, and of those kept no live
 * cell does, as a sentence, or nothing. A need sent says the words it
 * was routed by and one refused for its owner those its fit was found
 * by, as routing says them in `by`: only words the live cell found
 * works on as the need reads them, never one the asker, a stopper or a
 * cell not reached alone holds. A lost one, having gone nowhere, says
 * neither, and carries no `noLive`: routing says words only ended
 * cells work on just once it found a live cell.
 */
function unaskedText(
	noCell: readonly string[],
	noLive: readonly string[],
	routed: readonly string[],
	went: Went,
): string {
	const count = noCell.length + noLive.length;
	if (count === 0 || (went !== "lost" && routed.length === 0)) return "";
	const cells = [
		...(noCell.length > 0 ? [`No cell works on ${noCell.join(", ")}`] : []),
		...(noLive.length > 0
			? [
					noCell.length > 0
						? `no live cell on ${noLive.join(", ")}`
						: `No live cell works on ${noLive.join(", ")}`,
				]
			: []),
	].join(", and ");
	if (went === "lost") return ` ${cells}.`;
	const one = count === 1;
	const by = routed.join(" ");
	const tail =
		went === "sent"
			? `it was routed by ${by} alone`
			: `the live cell was found by ${by} alone`;
	return ` ${cells}, so ${one ? "it" : "they"} found nobody and ${tail}.`;
}

/**
 * Why a need whose owner has ended is lost though a live cell was found:
 * routing would have sent it to the one cell named in `ended`, were it
 * alone there, and that cell worked on more of it than `fit`. Said as
 * not present, since the node lists it with no presence here: it
 * crashed, or its presence never reached this machine, as one whose
 * machine is only out of reach still counts as there. Once it is back
 * a resend reaches it, or a cell covering as much or more that it
 * leads to; unless it stopped this one, which is known only of a
 * present cell.
 */
function ownerText(found: NeedRecord, fit: string, about: string): string {
	const owner = (found.ended ?? []).join(", ");
	return `${owner} worked on more of ${about} than ${fit}, the live cell found, but isn't present now, so it was not sent to a cell sharing less of it. Sending it again once ${owner} is present reaches ${owner} or a cell covering as much of it or more, unless ${owner} has stopped this one.`;
}

/** Who works on a lost need but stopped this peer, as a sentence, or nothing. */
function stoppedText(found: NeedRecord): string {
	const stopped = found.stopped ?? [];
	if (stopped.length === 0) return "";
	const one = stopped.length === 1;
	return ` ${stopped.join(", ")} ${one ? "works" : "work"} on it but stopped this peer, so ${one ? "it doesn't" : "they don't"} hear it.`;
}

/**
 * Who was passed by at rest, each kind as a clause with no full stop:
 * the cells whose hypha is `sealed`, and the others, which are parked
 * and sent nothing in the last day (lib/mesh/need-passes-by.ts).
 */
function atRestClauses(
	rested: readonly string[],
	sealed: ReadonlySet<string>,
): string[] {
	const said = (cells: readonly string[], one: string, many: string) =>
		cells.length === 0
			? []
			: [
					`${cells.join(", ")} ${cells.length === 1 ? `works on it but ${one}` : `work on it but ${many}`}`,
				];
	return [
		...said(
			rested.filter((cell) => !sealed.has(cell)),
			"is parked and sent nothing in the last day, so it was passed by and not woken",
			"are parked and sent nothing in the last day, so they were passed by and not woken",
		),
		...said(
			rested.filter((cell) => sealed.has(cell)),
			"its hypha is sealed, so it was passed by",
			"their hyphae are sealed, so they were passed by",
		),
	];
}

/**
 * Which cell a need took by no one word that many cells work on, as a
 * clause with no full stop, in the words a cell at rest is said by
 * (lib/mesh/need-one-word.ts).
 */
function oneWordClause(passed: OneWordPassed): string {
	return `${passed.cell} works on ${passed.word} alone of it, a word ${passed.held} cells work on, so it was passed by and not woken`;
}

/**
 * Why a need goes to no cell more once `alone`, the cell it reached
 * by one word alone, has turned it away and no other cell works on
 * two words of it, with no full stop: `said` names every cell in
 * `away` that turned it away, where that cell is not the only one.
 */
function turnedAloneClause(
	alone: ReachedAlone,
	away: readonly string[],
	said: string,
): string {
	const [first, ...more] = away;
	return first === alone.cell && more.length === 0
		? `turned away by ${alone.cell}, which it reached by ${alone.word} alone; no other cell shares two words of it`
		: `${said}; it reached ${alone.cell} by ${alone.word} alone, and no other cell shares two words of it`;
}

/** Who was passed over for having ended, as a sentence, or nothing. */
function endedText(ended: readonly string[]): string {
	if (ended.length === 0) return "";
	return ` ${ended.join(", ")} ${ended.length === 1 ? "works" : "work"} on it but ${ended.length === 1 ? "has" : "have"} ended, so ${ended.length === 1 ? "it was" : "they were"} passed over.`;
}
