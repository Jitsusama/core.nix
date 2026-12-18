/**
 * What keeps a session from an ordered carry, read as the carry looks
 * (ordered-carry.ts): every hold named at once, so one ask of the
 * session can clear them all.
 */

import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import type { CarryHold } from "../../../lib/internal/carry/under-way.ts";
import { allOf } from "../../../lib/internal/session/free.ts";
import {
	type KeptWant,
	standingWants,
} from "../../../lib/internal/session/kept-wants.ts";
import { onlyShows } from "../../../lib/internal/session/wants.ts";
import type { Board } from "../../../lib/mesh/lease.ts";
import type { Stays } from "../../../lib/mesh/presence-stays.ts";
import { nodeMachine, type OrderedCarry } from "../../../lib/mesh/steer-who.ts";
import type { Want, WantKind } from "../../../lib/mesh/want.ts";
import { leasesHolding, treesHolding } from "../leases/holding.ts";
import { holdsOf } from "../moving.ts";
import { hostViews } from "../screen.ts";

/** Where what holds a session is read from. */
export interface HoldsAt {
	readonly ctx: ExtensionContext | undefined;
	readonly events: EventBus | undefined;
	/** Prompts open for the person. */
	readonly prompts: number;
	readonly board: Board;
	readonly session: string;
	/** The asking carry's own hold, which holds nothing against it. */
	readonly ownCarry?: CarryHold;
	/**
	 * The carry asking: the machine it would go to, whose taking of its
	 * trees is asked, that machine's own word on it where the order held
	 * one, and who the steer claims carries it.
	 */
	readonly going?: Pick<OrderedCarry, "to" | "takes"> &
		Partial<Pick<OrderedCarry, "by" | "itself">>;
	/**
	 * Whether a window views the session's conversation now, where its
	 * host can say; the host's own word by default.
	 */
	readonly viewed?: (session: string) => boolean | undefined;
	/**
	 * What the session waits on its person for, a kind each, as its
	 * presence says it now; none where left out.
	 */
	readonly wants?: Iterable<Want>;
	/**
	 * The question and the `Blocked:` the session's carry would name
	 * for the machine it lands on to say again, nothing where that
	 * can't be read; what its kept file holds by default.
	 */
	readonly kept?: (session: string) => readonly KeptWant[] | undefined;
	/**
	 * Why the session stays on this machine, as its presence says its
	 * start gave it (lib/mesh/presence-stays.ts); nothing where it
	 * says none.
	 */
	readonly stays?: Stays;
}

/**
 * What a window open on the conversation holds a carry by.
 *
 * Its value: a carry a machine's node chose, to ease that machine, takes
 * no conversation from under a window the person has open on it as the
 * carry looks. Who chose it is the steer's own word, which whatever
 * writes the session's inbox can write, so this binds an honest node and
 * is no guard against one that names another. A window joined after the
 * last look is carried from under.
 * The node can't tell by itself, since a hosted conversation's windows
 * join through its host, and what a presence says of its screen can be
 * a minute old. It holds only a carry a node chose: one the session
 * asked of itself is its own asking and goes as it did. Where the host can't say, nothing is held.
 */
const VIEWED =
	"a window is open on it, and a carry its node chose leaves a conversation the person has open where it is";

/** The hold a window open on `at`'s conversation puts on the carry asking. */
function windowHolding(at: HoldsAt): string | undefined {
	const by = at.going?.by;
	if (by === undefined || at.going?.itself) return undefined;
	if (nodeMachine(by) === undefined) return undefined;
	try {
		return (at.viewed ?? hostViews)(at.session) === true ? VIEWED : undefined;
	} catch {
		// A word on windows that can't be asked holds nothing.
		return undefined;
	}
}

/**
 * The hold a start's word that the session stays puts on the carry
 * asking.
 *
 * Whatever sends a machine's idle sessions away reads that word and
 * asks no carry of such a session, but an order comes from more than
 * one asker, and each would have to learn the word apart. So the
 * session holds it itself: a carry a node or any other cell ordered
 * is refused, with who gave the word and why, in the refusal its node
 * reads. One the session asked of itself goes, since the work that
 * kept it here is its own to call done, and the person's own Carry is
 * no order and never comes here. A why no cell is named for may be a
 * line the person typed, so the refusal says its length alone.
 *
 * It binds a node that asks before it carries, as every hold here
 * does, and is no guard: whatever moves a session's log without
 * asking the session is stopped by nothing in this file.
 */
function staysHolding(at: HoldsAt): string | undefined {
	if (at.stays === undefined || at.going?.itself) return undefined;
	const { why, by } = at.stays;
	const said =
		by === undefined
			? `no cell is named as its giver, so its ${why.length} letters of why are not said`
			: `${by} gave the word, and why: ${why}`;
	return `its start said it stays on this machine, and ${said}; it goes only by a carry it asks of itself or the person's own`;
}

/** What each kind of want is called where a hold names it. */
const ASKS: Readonly<Record<WantKind, string>> = {
	question: "a question",
	approval: "an approval",
	blocked: "a Blocked",
	"secret-ask": "a secret ask",
};

/**
 * Whether the machine a carry lands on says `want` again. A carry's
 * done file names the question and the `Blocked:` the session's kept
 * file holds and its looks (lib/internal/carry/waiting-along.ts), and
 * calls held for an absence ride its log; nothing else of what a
 * session asks crosses. A question that offers choices, or says its
 * panel, is one a panel raised over whatever the file names.
 */
function saidAgain(want: Want, at: HoldsAt): boolean {
	if (want.kind === "secret-ask") return false;
	if (want.kind === "approval") {
		return want.held === true || want.ask?.look !== undefined;
	}
	const offers = (want.ask?.choices.length ?? 0) > 0;
	if (offers || want.panel !== undefined) return false;
	const kept = (at.kept ?? standingWants)(at.session);
	return kept?.some((one) => one.kind === want.kind) === true;
}

/**
 * The hold an ask of the person's puts on a carry to a machine that
 * would not say it again.
 *
 * Its value: a carry takes no session from under an ask that is lost
 * where it lands. The row a guard lays for an act it holds for the
 * person's word is kept in a file of the machine left
 * (lib/guardian/kept-rows.ts), a question said with its panel and the
 * mark of a panel nobody answered live with their process, and a
 * secret ask's answer comes back to the machine that sent it. Carried
 * from under one, the session says it no more: it leaves the person's
 * list with no key of theirs, their answer finds no ask, and the act
 * tried again where it landed asks, and rings, anew.
 * It holds whoever chose the carry, the session itself included, where
 * a window holds a node's choice alone: the ask is the person's and is
 * lost the same whoever asked. A want that only shows the person
 * something asks no answer, and holds nothing.
 *
 * Known wrongs: a want says the topmost raising of its kind, which is
 * all that is read, so a guard's row beneath a look that asks is not
 * seen; a look its arrival leaves behind, as one written over two
 * lines (lib/internal/carry/looks-along.ts), reads as said again; and
 * an answer given as the carry is taken up starts a run the carry
 * then ends at its turn's end, as it ends any.
 */
function asksHolding(at: HoldsAt): string | undefined {
	const lost = [...(at.wants ?? [])].filter(
		(want) => !(onlyShows(want.kind, want.ask) || saidAgain(want, at)),
	);
	if (lost.length === 0) return undefined;
	const to = at.going?.to ?? "the machine it lands on";
	const kinds = lost.map((want) => ASKS[want.kind]).join(", ");
	return `${to} would not ask again what this session waits on the person for (${kinds}), so the carry goes once the person has answered`;
}

/**
 * What keeps a session from an ordered carry besides a run under way:
 * what would keep it from moving (moving.ts's holdsOf, its run aside),
 * a window open on it where a node chose the carry, a word its start
 * gave that it stays where the session didn't ask the carry, an ask of the
 * person's the machine it would go to wouldn't say again, the leases it
 * holds, a rebase halted in a tree it holds, a tree the
 * room it would go to doesn't take or doesn't say it makes. A harness
 * its install left long ago isn't read here: the carry reads that
 * itself, once, at its first look, with whether anything follows the
 * install to reload the session first.
 */
export async function orderedHolds(
	at: HoldsAt,
	runEnded: boolean,
): Promise<string | undefined> {
	// Every hold at once, so one ask of the session can clear them all.
	return allOf([
		holdsOf(at.ctx, at.events, at.prompts, {
			runAside: true,
			ownCarry: at.ownCarry,
			// An ordered carry leaves the machine, so work any machine
			// takes up holds nothing of it.
			leaving: true,
		}),
		windowHolding(at),
		staysHolding(at),
		asksHolding(at),
		leasesHolding(at.board, at.session, runEnded),
		...(await treesHolding(at.session, at.going)),
	]);
}
