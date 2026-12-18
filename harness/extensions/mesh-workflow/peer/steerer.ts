/**
 * The person's words and acts from outside the window, through the steer
 * inboxes: a talk, an answer, a pause, a move or a carry.
 */

import { basename } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { sessionKeyOf, withSession } from "../../../lib/core/session/index.ts";
import { PI_CARRY } from "../../../lib/internal/carry/ordered.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
} from "../../../lib/internal/priority/typed.ts";
import { startAgainOf } from "../../../lib/internal/reload/start-again.ts";
import {
	APPROVAL_GONE,
	APPROVAL_UNHEARD,
	APPROVAL_WANT,
	approvalNamed,
	approvalUntaken,
	askWithdrawn,
	WITHDRAW,
} from "../../../lib/internal/session/approvals.ts";
import { askingsOf } from "../../../lib/internal/session/askings.ts";
import { userTextOf } from "../../../lib/internal/session/driven.ts";
import { raiseHeldAsks } from "../../../lib/internal/session/held-asks.ts";
import { isMoveTarget } from "../../../lib/internal/session/move.ts";
import type { RestartAsk } from "../../../lib/internal/session/park.ts";
import { turnedAway } from "../../../lib/internal/session/turned-away.ts";
import {
	SEEN,
	sessionWants,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { answerSteerWaiting, saySteered } from "../../../lib/jobs/steer.ts";
import { loadedQuest } from "../../../lib/mesh/address.ts";
import { looksIn } from "../../../lib/mesh/looks/looks.ts";
import { raisedOn } from "../../../lib/mesh/looks/raised.ts";
import {
	offerRegrownWord,
	saySteersFirstRead,
} from "../../../lib/mesh/regrown-word.ts";
import {
	giveSteer,
	inboxOf,
	inWrittenOrder,
	isPersonsTalk,
	type Steer,
	steerWrittenAt,
	TO_DO_WANT,
	waitingSteers,
} from "../../../lib/mesh/steer.ts";
import {
	isFromPerson,
	orderedAsWritten,
	takenFrom,
} from "../../../lib/mesh/steer-who.ts";
import { laidTaken } from "../../../lib/mesh/waiting-laid.ts";
import { lowerLook } from "../look-want.ts";
import { sayEndedLooks, stands } from "../looks-clock.ts";
import { leavesPaused } from "../pausing.ts";
import {
	answerLookSteered,
	answerSteered,
	createSteering,
	EARLIER_ENTRY,
	LOOK_GONE,
	steerDelivery,
	steerText,
	takenAtNextLook,
	type WroteEarlier,
} from "../steer.ts";
import { ANSWER_CARRIED, markAnswer } from "../talks.ts";
import {
	answerToDo,
	sayToDos,
	TO_DO_ANSWER_LOST,
	TO_DO_UNWRITTEN,
	toDoGone,
} from "../wait.ts";
import { takeAgain } from "./again.ts";
import { fillPrompt } from "./fill-prompt.ts";
import { createFirstLook } from "./first-look.ts";
import type { MeshState } from "./mesh.ts";
import { createNoTurn } from "./no-turn.ts";
import { tookWake } from "./room-wake.ts";
import { counts, countUntaken } from "./steer-counts.ts";
import { type Brought, createHanded } from "./steer-handed.ts";
import { keptPickTold } from "./steer-kept-told.ts";
import { steerAsks, steerVouches } from "./steer-vouched.ts";
import { toldInWords } from "./to-do-cleared.ts";
import { noteToSession } from "./waits.ts";

/**
 * Another's words handed to a session its person holds: a message of
 * the harness's with no turn, read once the person resumes it.
 */
export const HELD_TALK = "mesh-held-talk";

/** What pi-carry's word of an arrival is handed over as, with no turn. */
const ARRIVAL_WORD = "mesh-arrival-word";

/**
 * How the id of an approval want opens. A look stands as one
 * (look-want.ts), and so do a gate's approval and an act held on a
 * row, so the opening alone names no look.
 */
const LOOK_WANT = wantId("approval", "");

/**
 * Whether `one` answers a look this session asks of its person now:
 * it names one of `looks` that still stands on their list, or the
 * want it names says a look as it comes. A want takes an answer only
 * for what it says then, so one taken was the look's. A look the
 * session took back is told to it when picked late, and answers
 * nothing it asks now. A gate's approval or a panel's question
 * stands as a want too, and an answer to those is taken inside a run
 * and tells the session nothing of its person; a to-do and an
 * approval taken back name no such want.
 */
function answersLook(
	one: Steer,
	ctx: ExtensionContext,
	looks: string | undefined,
): boolean {
	if (one.look !== undefined) {
		if (looks === undefined) return false;
		return looksIn(looks).some((held) => held.id === one.look && stands(held));
	}
	if (!one.want?.startsWith(LOOK_WANT)) return false;
	return withSession(sessionKeyOf(ctx), () => {
		const wants = sessionWants();
		// Wants kept by a copy of wants.ts from before `saidNow` are
		// taken as saying no look, where look-want.ts takes them as
		// saying one: there the word only tells the agent where its
		// look stands, and here a gate's answer read as a look's ends
		// a question nobody answered. So until the session starts
		// again a true pick goes unsaid, and a question asked beside
		// its look stands as unanswered while the turn the pick
		// started runs.
		return raisedOn(wants).some((look) => wants.saidNow?.(look.lower) ?? false);
	});
}

/**
 * Whether `one` is an answer the person wrote themselves: a pick or
 * their words. Word that they only saw a look answers nothing asked,
 * and what a peer or the machine wrote is no word of theirs.
 */
function isOwnAnswer(one: Steer): boolean {
	const { given } = one;
	if (given === undefined || !isFromPerson(one.from)) return false;
	return "other" in given || ("value" in given && given.value !== SEEN);
}

/** Steering for this peer, from the person's inboxes. */
export function createSteerer(m: MeshState) {
	/**
	 * The talk steered into the run under way that pi has yet to read,
	 * each from its steer until pi reads those very words as a user's
	 * message, or the run settles, as job-workflow holds a typed line. So a
	 * call that starts after it moves to the background too, and none once
	 * the last is read. pi reads one steer a turn, so another's message
	 * read first, a typed line or a peer's, leaves the talk waiting.
	 *
	 * The words are matched whole, as pi 1.6.1 matches its own queue: it
	 * keeps a steer as the one text part it was sent as. A message of
	 * several parts is read joined by spaces (userTextOf), so talk pi ever
	 * split would wait until the run settles rather than be let go early.
	 * pi settles a run only as it ends (agent_settled, after its own
	 * compactions), never between turns, so talk held past its read stays
	 * marked no longer than that run.
	 */
	const unread: string[] = [];
	/**
	 * Whether no run has settled since pi last said the session
	 * started, a reload's start among them.
	 */
	let starting = false;
	let answering: (() => void) | undefined;
	/** Words that ask no turn, handed over with none (no-turn.ts). */
	const noTurn = createNoTurn(m);
	const handed = createHanded(m);
	/** Stop answering, so a reload's next steerer answers alone. */
	const stopAnswering = () => {
		answering?.();
		answering = undefined;
		unread.length = 0;
	};
	/** pi read `text`, so it no longer waits, if it was talk that did. */
	const read = (text: string | undefined) => {
		const at = text === undefined ? -1 : unread.indexOf(text);
		if (at >= 0) unread.splice(at, 1);
	};
	m.pi.on("session_start", () => {
		stopAnswering();
		starting = true;
		answering = answerSteerWaiting(m.pi.events, () => unread.length > 0);
	});
	m.pi.on("session_shutdown", stopAnswering);
	// When each start first looks at its inboxes (first-look.ts).
	const firstLook = createFirstLook(m.pi);
	m.pi.on("message_start", (event) => {
		read(userTextOf({ type: "message", message: event.message }));
	});
	m.pi.on("agent_settled", () => {
		unread.length = 0;
		starting = false;
	});

	/**
	 * The person's words from outside the window, as their own message:
	 * a turn when idle, otherwise as steerDelivery says for a steer: into
	 * the run under way for the person's talk, else once that run ends
	 * (steer-handed.ts, which gives `brought` back where pi takes none). A
	 * look's answer comes with no steer, and waits for the run to end.
	 * Talk read into the run is said as a typed line is, and waits as one
	 * does until pi reads it or the run settles, so a call that can move
	 * to the background moves, running or started since (lib/jobs).
	 */
	const steered = (
		text: string,
		idle: boolean,
		steer?: Pick<Steer, "now" | "text" | "act" | "from">,
		brought?: Brought,
	) => {
		turned = true;
		const deliverAs = steer ? steerDelivery(steer, idle) : undefined;
		if (deliverAs !== "steer") {
			handed.hand(text, idle, brought);
			return;
		}
		// Marked before it is sent, so pi's reading it, however soon, clears
		// it, and let go at once if pi refuses it as it is sent. pi says a
		// refusal that comes later as an error of its own, not to the
		// sender, so that talk stays marked until the run settles.
		unread.push(text);
		try {
			m.pi.sendUserMessage(text, { deliverAs });
		} catch (error) {
			read(text);
			throw error;
		}
		saySteered(m.pi.events);
	};

	/**
	 * Whether the answer being given went on as the person's line: said
	 * as their talk then, and taken by no look, whatever its want says.
	 */
	let asLine = false;

	/**
	 * Hand the session the `words` its person answered an ask of no
	 * choices with, as their talk from the launcher is handed over: said
	 * on the bus as their talk, with when they answered, so what the
	 * session asked of them ends and the turn is one they wait on, and
	 * read under the frame their talk comes under, so whatever asks
	 * whose line it is knows it for theirs.
	 */
	const talkedInAnswer = (
		one: Steer,
		words: string,
		idle: boolean,
		to?: WroteEarlier["to"],
	) => {
		asLine = true;
		const talk = { text: words, from: one.from, now: one.now };
		const framed = { ...one, ...talk, act: undefined };
		// Counted: which asking it was, and for which want. Their words
		// are handed on whether or not the count can be written.
		const counted = () => {
			const { want, raised } = one;
			const asking = held?.handedOn() ?? to?.asking;
			if (to !== undefined)
				counts(m.pi, EARLIER_ENTRY, { ...to, asking, want, raised });
		};
		// Words to an asking that gave way to another, or to none, answer
		// nothing the session asks now: they lift no pause of the
		// person's, and the frame they come under says what they were
		// written to and what is asked now in its place.
		const answers = to === undefined || to.asking === "again";
		const gaveWay = to && !answers && "kind" in to;
		const stands = gaveWay ? m.wanting.get(to.kind) : undefined;
		const asks = stands?.ask === undefined ? undefined : stands.said;
		// What stands was said in the minute before words naming no ask.
		const fresh = to?.asking === "unshown" && asks !== undefined && one.want;
		const held = fresh
			? askingsOf(m).unread(fresh, steerWrittenAt(one), one.page)
			: undefined;
		const before = held?.before;
		const wrote = to === undefined ? undefined : { to, asks, before };
		// A session they hold paused stays paused: handed over with no
		// turn, to read once resumed, as another's words are, so no run
		// starts only to be ended by the pause.
		if (!answers && m.pausing.paused) {
			const content = steerText(framed, { busy: false }, wrote);
			m.pi.sendMessage(
				{ customType: HELD_TALK, content, display: true },
				{ triggerTurn: false },
			);
			counted();
			return;
		}
		if (answers) m.pausing.talked(one.at, one.from);
		const at = steerWrittenAt(one);
		m.pi.events?.emit(PERSON_TALKED, {
			intoRun: !idle,
			...(at === undefined ? {} : { at }),
			...(to === undefined ? {} : { earlier: to }),
		});
		const busy = steerDelivery(talk, idle) === "steer";
		steered(steerText(framed, { busy }, wrote), idle, talk);
		counted();
	};

	/**
	 * An answer the person gave from the launcher: an open ask takes it
	 * as typed, a look resolves and its answer goes to the agent, their
	 * own words to an ask of no choices reach the session as their line,
	 * or, when what it answers has moved on, the window says so.
	 */
	const answerFromAway = (one: Steer, inbox: string) => {
		// What his list says of an answer nothing took, where what it
		// answers gave words of its own.
		let why: string | undefined;
		asLine = false;
		// An act held on a row is an approval, and a session their pick
		// woke may read its inbox before whoever keeps its rows has
		// started: so what rests is raised now, and the answer finds it.
		if (m.ctx !== undefined && one.want?.startsWith(LOOK_WANT)) {
			raiseHeldAsks(m.pi.events, sessionKeyOf(m.ctx));
		}
		// Read before the answer is given, which lowers what it answers.
		const looked =
			m.ctx !== undefined && answersLook(one, m.ctx, m.paths.looks);
		const taken = answerTaken(one, (onHisList) => {
			why = onHisList;
		});
		// Counted where no ask took it for a why the log keeps a count of.
		countUntaken(m.pi, one, why);
		keptPickTold(m, one, taken && !asLine);
		// Under its talk, when the node gave it one, so the person's list
		// tells an answer taken from one lost (WCJQSG's b49dc87a).
		if (one.id) {
			markAnswer(inbox, one.id, m.peer?.session ?? "", taken, new Date(), why);
		}
		// An answer of their own to a look, once taken, is told to the
		// session as their word and answers what it asked of them, as a
		// line typed to it does: said on the bus with when it was given,
		// so nothing goes on saying the session needs them while the turn
		// their answer started runs. One that says no time answers
		// nothing, since nothing says what it came after.
		const at = steerWrittenAt(one);
		if (taken && looked && !asLine && isOwnAnswer(one) && at !== undefined) {
			const words = one.given !== undefined && "other" in one.given;
			m.pi.events?.emit(PERSON_ANSWERED, words ? { at, words } : { at });
		}
	};

	/**
	 * What this session says of itself where it takes nothing here, as
	 * one being carried does (carrying.ts): words handed to it as a
	 * user's message would come to nothing unsaid.
	 */
	const takesNothing = (): string | undefined => {
		const session = m.peer?.session;
		return session ? turnedAway(session) : undefined;
	};

	/** Give the answer to what it answers, saying whether it was taken. */
	const answerTaken = (one: Steer, lost: (why: string) => void): boolean => {
		const at = m.ctx;
		if (!at) return false;
		const tell = (text: string, onHisList?: string) => {
			if (at.hasUI) at.ui.notify(text, "info");
			if (onHisList !== undefined) lost(onHisList);
		};
		// Taken by nothing, so the person's list says the answer was lost
		// rather than taken, and why: what it answers still waits.
		const away = takesNothing();
		if (away !== undefined) {
			tell(away, ANSWER_CARRIED);
			return false;
		}
		if (one.want?.startsWith(TO_DO_WANT)) {
			const { waiting, peer } = m;
			let taken = false;
			let lost = TO_DO_ANSWER_LOST;
			try {
				taken = waiting !== undefined && answerToDo(waiting, one);
				// Their done on one nothing here holds is read by the session
				// that has its hypha loaded, in words, where it settles nothing;
				// so is their clear on a to-do, which settles none.
				const words = taken || !waiting ? undefined : toldInWords(waiting, one);
				if (words !== undefined) {
					noteToSession(m, words, at.isIdle?.() ?? false);
					taken = true;
				}
				// Said now and not at the clock's next tick, so no reader lists
				// on what he marked done; and where it wasn't taken, since an
				// answer to what no longer waits so shows a list that is behind.
				if (waiting && peer) sayToDos(waiting, peer);
			} catch {
				// A lock not had in time, or a disk that refused: said lost on
				// his list, where a throw would leave the answer unmarked.
				lost = TO_DO_UNWRITTEN;
			}
			if (!taken) tell(toDoGone(lost), lost);
			return taken;
		}
		if (one.want?.startsWith(APPROVAL_WANT)) {
			// Asked on pi's bus, since the review tools hold the change's
			// host: only for an approval this session's own log says it
			// posted and no earlier answer took back, whatever its
			// presence still lists.
			const { given } = one;
			const withdraws =
				given !== undefined && "value" in given && given.value === WITHDRAW;
			const said = withdraws
				? approvalNamed(at.sessionManager.getEntries(), one.want)
				: undefined;
			const untaken = (why: string) => {
				tell(approvalUntaken(why), why);
				return false;
			};
			if (said === undefined || !m.pi.events) return untaken(APPROVAL_GONE);
			// Taken only where the review tools heard it.
			return askWithdrawn(m.pi.events, said) || untaken(APPROVAL_UNHEARD);
		}
		if (one.look === undefined) {
			// Their own words to an ask that offers no answer are a line of
			// theirs to the session, which no open ask is there to take.
			return answerSteered(
				one,
				sessionKeyOf(at),
				tell,
				(words, to) => talkedInAnswer(one, words, at.isIdle?.() ?? true, to),
				askingsOf(m),
			);
		}
		if (!(m.paths.looks && m.peer)) {
			tell(LOOK_GONE);
			return false;
		}
		const quest = loadedQuest(m.peer.session, m.paths.sessions);
		const own = m.peer.session;
		const answering = { session: own, ...(quest ? { quest } : {}) };
		const named = looksIn(m.paths.looks).find((held) => held.id === one.look);
		const taken = answerLookSteered(
			one,
			m.paths.looks,
			answering,
			(text) => steered(text, at.isIdle?.() ?? true),
			tell,
		);
		// Where a look stood as a want too (look-want.ts), the want goes
		// with it, and the session's looks are said now and not at the
		// clock's next tick, so no reader lists an answered look on.
		// Whether the answer was taken or not: one that came for a look
		// already gone finds its want as stale as one just answered. The
		// look their own answer was taken for is lowered as answered, so
		// the question it asked ends with it; any other goes as left, as
		// does one a peer or the machine answered, or they only saw.
		sayEndedLooks(m.peer, m.paths.looks, answering, (kind, target, showing) => {
			const answered =
				taken &&
				isOwnAnswer(one) &&
				named?.kind === kind &&
				named.target === target;
			withSession(own, () =>
				lowerLook(kind, target, undefined, showing, answered),
			);
		});
		return taken;
	};

	// The start these are of, counted, and its read of the inboxes. A
	// start says for itself whether a pause waits, so what an earlier
	// one said never stands.
	let starts = 0;
	// Whether words or a resume taken since this start began a turn or
	// went into a run: that turn reads what was handed over.
	let turned = false;
	let left: Promise<void> = Promise.resolve();
	// Set as an order is put back in its inbox for the start that follows
	// (ordered-carry.ts), with the restart last heard asked by then,
	// unless that one says the seat restarts already. The seat's follower
	// says on the bus that it restarts, just after or before by its own
	// look, and while it does its inboxes are left as they lie, the order
	// in them: they are watched until the process has quit, and an order
	// taken in that time would be asked again, or end with it.
	// A follower that reloads the session says on no bus that it restarts:
	// it says for itself that the session leaves, until its reload has
	// landed or failed, and is believed for as long.
	let putBack: { readonly heard: RestartAsk | undefined } | undefined;
	const followerLeaves = (): boolean => {
		try {
			return startAgainOf(m.ctx)?.leaves?.() === true;
		} catch {
			// Its context throws once its runtime is given up for the next,
			// whose inboxes these are from then.
			return true;
		}
	};
	const leavesForStart = (): boolean => {
		if (putBack === undefined) return false;
		const asked = m.restartAsked;
		const quitting =
			(asked !== putBack.heard && asked?.restarting === true) ||
			followerLeaves();
		// A quit that didn't hold, or that was never asked, leaves the
		// order to this seat, which takes it again at its next look.
		if (!quitting) putBack = undefined;
		return quitting;
	};

	/**
	 * Reads what waits in this peer's inboxes as it starts, taking none
	 * of it, and counts the session paused from now where that leaves it
	 * paused. A Pause pressed on a parked row wakes nothing and is taken
	 * only at the first look; a message that woke the session meanwhile
	 * is caught up on at once, and without this the run it asks started
	 * on a session its person paused. Settles once that is known, and
	 * the first look is made only after: a look that began while this
	 * read went on let the start hand over what it caught up on before
	 * the Pause was either read here or taken there. An inbox that
	 * can't be listed, or a steer that can't be read, holds nothing
	 * (waitingSteers).
	 */
	const readLeft = (root: string, mine: number): Promise<void> => {
		const peer = m.peer;
		if (!peer) return Promise.resolve();
		const read = Promise.all(
			peer.addresses.map((address) => waitingSteers(inboxOf(root, address))),
		).then((waiting) => {
			// Started again or ended meanwhile: said by no one.
			if (mine !== starts || m.peer !== peer) return;
			if (leavesPaused(inWrittenOrder(waiting.flat()))) {
				m.pausing.ahead(true);
			}
		});
		const settled = () => undefined;
		return read.then(settled, settled);
	};

	/**
	 * Steering for this session's addresses, when the mesh has inboxes.
	 * `held` asks the turn a start held for a pause that waited in its
	 * inbox, once its first look has read every inbox and found none to
	 * hold it, and nothing it took there started a turn of its own.
	 *
	 * The first look is made as soon as a turn it asks can be asked,
	 * on no clock (first-look.ts): once every extension has started and
	 * the start has read whether a pause was left (readLeft), and beside
	 * no first prompt of pi's.
	 */
	const steer = (root: string | undefined, held: () => void = () => {}) => {
		// Says the first look at this start's inboxes is over, to whatever
		// holds a word back for it (lib/mesh/regrown-word.ts).
		const firstRead = (): void => {
			const session = m.peer?.session;
			if (session !== undefined && m.pi.events !== undefined) {
				saySteersFirstRead(m.pi.events, session);
			}
		};
		m.steering?.stop();
		m.steering = undefined;
		firstLook.drop();
		m.steerRoot = root;
		starts += 1;
		const mine = starts;
		turned = false;
		left = Promise.resolve();
		putBack = undefined;
		m.pausing.ahead(false);
		// What a process before this one ended holding, before any look.
		noTurn.handKept();
		if (root === undefined) {
			// No inbox holds a word for it, so whoever waits on its first
			// read waits on nothing.
			firstRead();
			return;
		}
		m.steering = createSteering({
			root,
			addresses: () => m.peer?.addresses ?? [],
			leaves: leavesForStart,
			vouches: steerVouches(m),
			asks: steerAsks(m),
			deliver: (one, inbox) => {
				// Never the person's carry: `by` names whom the steer claims
				// carries it, the session itself or this machine's node, not proof
				// of who wrote it (lib/mesh/steer.ts).
				// A carry is judged by what the last one latched, and one that
				// never left lets that go only as its mark is looked at: so it
				// is looked at here, before the carry its node tries again.
				if (one.ordered?.withdrawn) {
					// It takes back an order kept or in hand, and only one of the
					// same node's for the same machine: so one turned down as it
					// was taken is handed on too, since this machine's record
					// unread would else lose its own node's word, and another
					// machine's node names no order kept here.
					m.ordering.withdrawn(one.ordered);
					return;
				}
				if (one.ordered || one.act === "carry") takesNothing();
				if (one.ordered) {
					const { ordered } = one;
					// Put back as its node wrote it, by a seat that starts again
					// first: the start that follows takes it up from this inbox,
					// which this seat leaves as it lies from here.
					void m.ordering.order(takenFrom(ordered, inbox), (endedRun) => {
						const written = orderedAsWritten(ordered, endedRun);
						giveSteer(root, basename(inbox), written);
						const heard = m.restartAsked;
						// One quitting already keeps none to tell a later ask from.
						const quits = heard?.restarting === true;
						putBack = { heard: quits ? undefined : heard };
					});
					return;
				}
				if (one.act === "carry") {
					if (one.to !== undefined) void m.pausing.carry(one.to, one.from);
					return;
				}
				if (one.act === "fill") {
					fillPrompt(m.ctx, one.text);
					return;
				}
				if (one.act === "move") {
					if (isMoveTarget(one.to)) m.moving.move(one.to);
					return;
				}
				if (one.act === "answer") {
					answerFromAway(one, inbox);
					return;
				}
				if (laidTaken(m.waiting, one)) return;
				// An ask to begin again is its seat's follower's to weigh, and
				// says nothing of whether the person is at the desk.
				if (one.act === "again") {
					takeAgain(m, one);
					return;
				}
				// Words that ask no turn say nothing of the person, lift no
				// pause and start no run: they are read with the next call.
				if (one.noTurn) {
					noTurn.hand(one, inbox);
					return;
				}
				// A room's wake points at what the mesh keeps (room-wake.ts).
				if (tookWake(m, one, inbox, noTurn.hand)) return;
				// A resume, a talk or typing says the person is at the desk; a
				// cell's resume says only that a cell woke it.
				if ((one.act === "resume" && isFromPerson(one.from)) || !one.act) {
					m.moving.cancel();
				}
				// Resume with words is a talk; any other act is only the act.
				if (one.act && !(one.act === "resume" && one.text)) {
					const held = m.peer?.paused ?? false;
					// Its time, so a Stop written before the run it would end is dropped.
					m.pausing.act(one.act, one.from, one.at);
					// A resume that lifted a pause carried on with a turn.
					if (one.act === "resume" && held && !(m.peer?.paused ?? false)) {
						turned = true;
					}
					return;
				}
				// Its node's word that it regrew the session is said with the
				// session's own word of what was cut off, by whoever holds that
				// one: told «carry on, rerun» first, it acted before it read
				// that what ran in the old hold was gone. Held by nobody, it
				// is handed over as any machine's words are.
				const session = m.peer?.session;
				if (
					one.regrown &&
					session !== undefined &&
					m.pi.events !== undefined &&
					offerRegrownWord(m.pi.events, session, one.text)
				) {
					return;
				}
				// Its time, so a Pause written after it isn't taken as ended by it.
				m.pausing.talked(one.at, one.from);
				const idle = m.ctx?.isIdle?.() ?? true;
				// Words that wait for the run to end are read as it ends, idle.
				const said = steerText(one, {
					busy: steerDelivery(one, idle) === "steer",
				});
				m.talks.opened(one, inbox, said);
				// A session that takes nothing: its talk says why no reply is
				// coming rather than standing at delivered, and its words stay
				// out of a log the session is leaving.
				const away = takesNothing();
				if (away !== undefined) {
					m.talks.turned(one.id, away);
					return;
				}
				// Still paused after them: another's words, to a session its
				// person holds. Handed over with no turn, to read once resumed,
				// so the pause holds without a run started to be ended. In a run
				// still ending, pi appends them once the turn's tool results are
				// in, so they outlast the run's end. Its talk gets no reply.
				if (m.pausing.paused) {
					m.pi.sendMessage(
						{ customType: HELD_TALK, content: said, display: true },
						{ triggerTurn: false },
					);
					m.talks.held(one.id);
					return;
				}
				// pi-carry's word of this session's arrival, met in the run its
				// start began, which the node's first words opened to carry on:
				// handed over with no turn, so who carried it begins no second
				// run. pi appends it once the turn's tool results are in, and the
				// run's next round reads it; where the run ends first, the next
				// run does. Idle, or in a later run, it goes as any machine's.
				if (!idle && starting && one.by === PI_CARRY) {
					m.pi.sendMessage(
						{ customType: ARRIVAL_WORD, content: said, display: true },
						{ triggerTurn: false },
					);
					return;
				}
				// The turn it starts, or the run it goes into, is one the person
				// waits on, as on one typed; when they were written goes with
				// them, since a session can take them long after.
				if (isPersonsTalk(one)) {
					const at = steerWrittenAt(one);
					m.pi.events.emit(PERSON_TALKED, {
						intoRun: !idle,
						...(at === undefined ? {} : { at }),
					});
				}
				steered(said, idle, one, { steer: one, inbox });
			},
			setAside: (inbox, names) => {
				if (!m.ctx?.hasUI) return;
				m.ctx.ui.notify(
					`Talk: set aside ${names.join(", ")} in ${inbox}, which held no text to deliver.`,
					"warning",
				);
			},
			undelivered: (one, inbox) => {
				if (!m.ctx?.hasUI) return;
				m.ctx.ui.notify(
					`Talk: ${one.file} in ${inbox} was taken but could not be delivered, so it is gone: send it again.`,
					"warning",
				);
			},
		});
		left = readLeft(root, mine);
		// The first look: every inbox taken and handed over, then what
		// waited on that said.
		const look = (): void => {
			// Started again or ended meanwhile: the look is that start's.
			if (mine !== starts) return;
			let read = false;
			void Promise.resolve(m.steering?.look())
				.then((whole) => {
					read = whole === true;
				})
				.catch(takenAtNextLook)
				.finally(() => {
					if (mine !== starts) return;
					// Whatever lay there before the start has been handed over, or
					// couldn't be read: nothing waits on this look any longer.
					firstRead();
					// Taken or not, what waits now says for itself when it is.
					m.pausing.ahead(false);
					// Every inbox read and no pause landed: the turn held for
					// one is asked. An inbox that couldn't be read may hold
					// the Pause still, a session that ended has no steering
					// left to read one, and a turn started at this look reads
					// what was handed over itself.
					if (read && !turned) held();
				});
		};
		// Owed until every extension has started and what was left is
		// read, then made at once, or behind pi's first prompt where one
		// is on its way.
		firstLook.owe(left, look, m.peer?.session);
	};

	/**
	 * Settles once this start knows whether a pause was left for it, for
	 * the start to wait on before it hands anything over, and at once
	 * where it has no inboxes.
	 */
	const pauseLeft = (): Promise<void> => left;

	// Each turn's end, for the words it read that asked no turn.
	const wordsHeard = noTurn.hear;

	return { steered, answerFromAway, steer, pauseLeft, wordsHeard };
}

/** What createSteerer gives the modules after it. */
export type Steerer = ReturnType<typeof createSteerer>;
