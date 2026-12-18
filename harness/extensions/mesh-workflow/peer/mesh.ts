/**
 * What every part of a peer shares: the paths and settings it runs with,
 * the state its parts read and change, and the shapes they pass along.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	type FoundClassifier,
	PROSE_CLASSIFIER_ENV,
} from "../../../lib/classifier/jev.ts";
import type { SaidCode } from "../../../lib/internal/session/code.ts";
import type { SessionEvent } from "../../../lib/internal/session/events.ts";
import type { SaidFooter } from "../../../lib/internal/session/footer.ts";
import type { HeldAsk } from "../../../lib/internal/session/held-asks.ts";
import type { Landing } from "../../../lib/internal/session/landings.ts";
import type { NoModelEvent } from "../../../lib/internal/session/no-model.ts";
import type { RestartAsk } from "../../../lib/internal/session/park.ts";
import type { PersonWordSaid } from "../../../lib/internal/session/person-word.ts";
import type { StripSaid } from "../../../lib/internal/session/strip.ts";
import type { QuestRecords } from "../../../lib/mesh/address.ts";
import { FYI_MS, type Heed } from "../../../lib/mesh/attention.ts";
import type { Crossings } from "../../../lib/mesh/crossing.ts";
import type { createDamper } from "../../../lib/mesh/damping.ts";
import type { LaidWatcher } from "../../../lib/mesh/footer-laid.ts";
import type { ToneTrier } from "../../../lib/mesh/footer-tone.ts";
import type {
	createBoard,
	LeaseEvent,
	OwnLeases,
} from "../../../lib/mesh/lease.ts";
import {
	isAwaited,
	type LoadMark,
	type Starter,
	saidWith,
} from "../../../lib/mesh/load.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import type { Unread } from "../../../lib/mesh/message-file.ts";
import type { NodeWord } from "../../../lib/mesh/node-word.ts";
import type { createAwaiting, createOwing } from "../../../lib/mesh/owed.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { createPresences } from "../../../lib/mesh/presence.ts";
import type { QuietInboxes } from "../../../lib/mesh/quiet-inboxes.ts";
import type { createReadFront } from "../../../lib/mesh/reading.ts";
import type { sweeper } from "../../../lib/mesh/retention.ts";
import { isStopped } from "../../../lib/mesh/stop.ts";
import type { Transport } from "../../../lib/mesh/transport.ts";
import type { Want, WantKind } from "../../../lib/mesh/want.ts";
import type { WorkerLink } from "../../../lib/mesh/worker-link.ts";
import type { Acts, Settling } from "../acts.ts";
import type { Delivered } from "../delivery.ts";
import type { createGlances } from "../glances.ts";
import type { handOverOf } from "../in-place.ts";
import type { createLeasing, HoldEnd, TakenCall } from "../leases.ts";
import type { createMoving } from "../moving.ts";
import type { createPausing } from "../pausing.ts";
import type { ScreenSaying } from "../screen.ts";
import type { Steering } from "../steer.ts";
import type { createTalks } from "../talks.ts";
import type { Waiting, watchSettling } from "../wait.ts";
import type { OrderStanding } from "./order-stands.ts";
import type { createStuckSaying } from "./stuck.ts";

/**
 * The environment variable naming the classifier that judges messages
 * as `provider/model`, or `off` to note everything.
 */
export const MESH_CLASSIFIER_ENV = PROSE_CLASSIFIER_ENV;

/**
 * The environment variable that keeps a session off the mesh when
 * `off`: it joins no group, hears nothing and claims nothing, as a
 * session kept nowhere does. A session on a small personal plan uses
 * it, since every hold and question on the machine could otherwise
 * start a turn on that plan's allowance.
 */
export const MESH_ENV = "PI_MESH";

/**
 * How often a peer waiting on another's hold asks whether its holder is
 * still there, or the hold has run out. Only while it waits: a peer
 * waiting on nothing keeps no clock.
 */
export const WAIT_CHECK_MS = 60 * 1000;

/**
 * How often a peer looks in the folder for messages its watcher never
 * reported. The kernel drops events when its queue fills, and a watcher
 * can die with the folder under it; either leaves a peer deaf with
 * nothing to show it. Another agent platform's sessions keep a
 * fallback poll for the same reason. A look is one listing, so a
 * minute costs nothing.
 */
export const LOOK_AGAIN_MS = 60 * 1000;

/**
 * How long a question left to the peer answering it is watched for that
 * peer letting it go. A question unanswered past an hour is news nobody
 * is waiting on any more, as an fyi is (see attention.ts).
 */
export const LEFT_MS = FYI_MS;

/** Why a stopped peer's message is a glance, whatever it was. */
export const STOPPED = "from a peer this one stopped";

/**
 * Whether this peer has stopped whoever sent `message`, reading only
 * the presence a stop of its own names, and none where it set no stop.
 */
export function hasStopped(
	m: Pick<MeshState, "peer" | "presences">,
	message: Pick<Message, "from">,
): boolean {
	return isStopped(message, m.peer?.stops ?? [], (session) =>
		m.presences.of(session),
	);
}

/** Where the mesh and the quest records live; the defaults are the machine's. */
export interface MeshPaths extends QuestRecords {
	/** The mesh's own state: its messages and every peer's presence. */
	readonly mesh: string;
	/** The person's steer inboxes (lib/mesh/steer.ts); none, none watched. */
	readonly steer?: string;
	/**
	 * What each quest has waiting on the person, where the launcher reads
	 * it (lib/mesh/waiting.ts); none, and mesh_wait keeps nothing.
	 */
	readonly waiting?: string;
	/**
	 * What sessions point the person at to look at, where the launcher's
	 * look list reads it (lib/mesh/looks/looks.ts); none, and show_person keeps
	 * nothing.
	 */
	readonly looks?: string;
	/**
	 * The node's claims folder, where it keeps the sessions on linked
	 * machines that have gone (lib/mesh/gone-elsewhere.ts); none, and a
	 * reply to one is written as to any asker unseen.
	 */
	readonly claims?: string;
}

/**
 * Whether this pi keeps no session, as a load check or a `--no-session`
 * run does. It is gone when it exits and nobody can reach it again, so
 * on the mesh it would only be a peer that never answers.
 */
export function isEphemeral(
	sessions: Pick<ExtensionContext["sessionManager"], "getSessionFile">,
): boolean {
	return (
		typeof sessions.getSessionFile === "function" &&
		sessions.getSessionFile() === undefined
	);
}

/** A message with the attention it gets here. */
export interface Heeded {
	readonly message: Message;
	readonly heed: Heed;
}

/** A question left to another peer, and which peer had it. */
export interface Left extends Heeded {
	readonly by: string;
}

/** Whether the message at `at` answers, as `answering` says. */
export function answeringAt(
	answering: readonly boolean[],
	at: number,
): boolean {
	return answering[at] ?? false;
}

/** What a delivery carries for its renderer: the messages, the glances and when. */
export function delivered(
	messages: readonly Message[],
	glanced: readonly Message[],
	more: Pick<Delivered, "turn" | "why" | "forThisPeer" | "beside"> = {},
): Delivered {
	return {
		messages,
		glanced: glanced.map((one) => one.id),
		at: Date.now(),
		...more,
	};
}

/**
 * Count one thing that happened to this peer into the load its
 * presence says (lib/mesh/load.ts): a note handed into its context, a
 * run it began, a model call it made.
 */
export function countLoad(m: Pick<MeshState, "peer">, mark: LoadMark): void {
	m.peer?.setLoad(saidWith(m.peer.load, mark));
}

/**
 * What a delivery of these messages counts as to the peer's load, each
 * with the heed it got: those it had asked for and those that bear on
 * nothing it holds told from the rest.
 */
export function handedMark(
	heeds: readonly Heed[],
	glanced: number,
	asked: boolean,
): LoadMark {
	return {
		kind: "handed",
		at: Date.now(),
		heard: heeds.length,
		awaited: heeds.filter(({ why }) => isAwaited(why)).length,
		beside: heeds.filter(({ beside }) => beside).length,
		glanced,
		asked,
	};
}

/**
 * One peer's state, shared by every part of it: made once as the
 * extension loads, and read and changed by its handlers, so each part
 * sees what the others did.
 */
export interface MeshState {
	readonly pi: ExtensionAPI;
	readonly paths: MeshPaths;
	readonly env: NodeJS.ProcessEnv;
	readonly settling: Settling;
	readonly waitCheckMs: number;
	readonly lookAgainMs: number;
	own: OwnLeases | undefined;
	// The sessions last counted still there, so a quest's address is
	// left only to a peer that is (see address.ts).
	live: ReadonlySet<string> | undefined;
	untellAwaited: (() => void) | undefined;
	// The realms this one may send to, as the node last said; asked as
	// the session starts and again each time the node counts this
	// process present anew, as after it restarts (see lib/mesh/flow.ts).
	flows: Promise<readonly string[]>;
	unhearPresent: (() => void) | undefined;
	// Whose quest address this peer was told it left, and what it last
	// signed as, so each is said once.
	leftTo: string | undefined;
	signed: string | undefined;
	// Holds this peer waited on that are over, waiting to settle as acts
	// do, so peers held by one hold do not all carry on at once.
	resumes: Acts<HoldEnd> | undefined;
	waitClock: ReturnType<typeof setInterval> | undefined;
	acts: Acts<Heeded> | undefined;
	ctx: ExtensionContext | undefined;
	peer: Peer | undefined;
	// Whether this session keeps peers' news off its screen, and how many
	// messages it keeps off now (see quiet.ts).
	quiet: boolean;
	keptOff: number;
	// Woken from parking, this session reads what waited once its
	// catch-up is done; either can come first, since parking says so
	// from its own start (see readWhatWaited).
	woken: boolean;
	startCaughtUp: boolean;
	// A turn was asked for since this start, so what waited is read.
	turnAsked: boolean;
	// Messages handed over since this start without a turn.
	handedNow: number;
	// A note of the mesh asked the run that begins next, and who began
	// the run under way, for the load its presence says (countLoad).
	runAsked: boolean;
	runBy: Starter;
	// One of them asked a turn, since this start, and a pause held it.
	turnHeld: boolean;
	// The model call under way, timed for the usage presence says.
	call: { startedAt: number; firstTokenAt?: number } | undefined;
	// While a peer stands, its presence shows this session's wants, so
	// nothing else need notify the person of them (wants.ts).
	hideWants: (() => void) | undefined;
	settleClock: ReturnType<typeof setInterval> | undefined;
	// A session on no model is said at its start, perhaps before this
	// peer is made, and before every turn after: held until then, and
	// told once.
	onNoModelUntold: NoModelEvent | undefined;
	toldOnNoModel: boolean;
	classifier: Promise<FoundClassifier> | undefined;
	stopWatching: (() => void) | undefined;
	// Where this peer's catch-up began: a message stamped at or before it
	// was this peer's to read then, so one that turns up later is an old
	// copy and never a turn (see take).
	caughtUpFrom: string | undefined;
	// How far the read marker may move: only past what was handed over.
	front: ReturnType<typeof createReadFront>;
	lookClock: ReturnType<typeof setInterval> | undefined;
	// Asking GitHub about the person's looks at pull requests, a turn
	// across every session (lib/mesh/looks/github.ts).
	looksClock: ReturnType<typeof setInterval> | undefined;
	/**
	 * Hold this peer's asks true to the looks and to-dos they are of
	 * (tools/asks-true.ts), run on the looks clock; `ended` says
	 * whether a quest has. It never rejects.
	 */
	asksTrue?: (ended: (quest: string) => boolean) => Promise<void>;
	/**
	 * Send this peer's own need on where `message` is the word of the
	 * cell it reached that it is no work of its own, and say what became
	 * of it (tools/need-sent-on.ts); nothing for any other message. It
	 * never rejects.
	 */
	needOn?: (message: Message) => Promise<string | undefined>;
	/**
	 * Count `heard`, messages this peer was handed, toward its own
	 * overload, and put that as a need once it stands
	 * (tools/strain-need.ts). It answers at once and never throws.
	 */
	strained?: (heard: readonly Message[]) => void;
	/**
	 * Settles as work on what this peer heard next ends, or answers
	 * nothing where none is under way (handing.ts); a Park steered in
	 * waits on it, asking again until it answers nothing.
	 */
	heard?: () => Promise<void> | undefined;
	/**
	 * Whether a message heard is still on its way to being handed over
	 * (handing.ts); a carry that would land the session parked says
	 * nothing of its rest while one is (leaves-at-rest.ts).
	 */
	hearing?: () => boolean;
	steering: Steering | undefined;
	/** Where the steer inboxes are, once the mesh says. */
	steerRoot: string | undefined;
	/**
	 * The steer inboxes this session remembers as holding nothing, for
	 * its minute's look at parked peers' (lib/mesh/quiet-inboxes.ts);
	 * none where it watches no steer inbox, or in a mesh made in part.
	 */
	readonly inboxes?: QuietInboxes;
	/** The last restart in place asked of this session, if any. */
	restartAsked: RestartAsk | undefined;
	/**
	 * The asks about quests' own changes under way, by quest, and whether
	 * one more is owed as each ends (own-landed.ts), once one was asked.
	 */
	ownAsks?: Map<string, { again: boolean }>;
	// Prompts open for the person, which a move waits out.
	prompts: number;
	// What waits for this run's end, heard with the rest of it (runs.ts).
	readonly atRunEnd: (() => void)[];
	// What waits for this load's end, heard as the session shuts down.
	readonly atLoadEnd: (() => void)[];
	// When a key was last pressed in this window, which a move in place
	// waits to go quiet.
	keyedAt: number;
	unhearKeys: (() => void) | undefined;
	// Keeps again what this peer's log keeps of it, its senses and what
	// it hears, over the branch its leaf moved to (start-presence.ts).
	keepAfterMove: ((branch: readonly unknown[]) => void) | undefined;
	// What its presence says of its window, as its terminal and its park
	// say it (screen.ts), and the resizes heard for it.
	readonly screen: ScreenSaying;
	unhearResize: (() => void) | undefined;
	// The host this conversation runs in, by key, read where hosted() knows.
	hostKey: string | undefined;
	// Reads a message under a receptor's name as nothing, and marks one
	// the machine's node vouched for as its own word.
	readonly transport: Transport;
	// What the machine's node said to this process at a socket under its
	// own name, which alone makes a line its word (lib/mesh/node-word.ts).
	readonly nodeWord: NodeWord;
	// The addresses this session was told it goes on signing with, though
	// a line said a session elsewhere answers to each: said once a load.
	readonly unmovedSaid: Set<string>;
	// Reads one as it lies, off the thread, for mesh_read, which asks the
	// node to vouch.
	readonly asWrittenOff: (id: string) => Promise<Message | undefined>;
	// The same off the thread, or why it couldn't be read now, for a
	// start's catch-up, which holds what it couldn't read.
	readonly asWrittenOffNow: (
		id: string,
	) => Promise<Message | Unread | undefined>;
	// The same on the thread, for a message as it lands and the minute's
	// look, which keeps what it read as no message and never one it
	// couldn't read.
	readonly asWrittenNow: (id: string) => Message | Unread | undefined;
	readonly presences: ReturnType<typeof createPresences>;
	// Whether the machine's node keeps the presence folder, so a session
	// writes nothing there (lib/mesh/worker-presences.ts).
	readonly nodeKeepsPresence: () => boolean;
	// The node's worker socket, on a machine that names one; none, and the
	// folder of messages is the mesh (lib/mesh/worker-link.ts).
	readonly workerLink: WorkerLink | undefined;
	// Says what this session's hands laid for it to say, on a room
	// (lib/mesh/hand-lines.ts); nothing where no node is linked.
	readonly sayHandLines: () => void;
	readonly glances: ReturnType<typeof createGlances>;
	readonly damper: ReturnType<typeof createDamper>;
	readonly board: ReturnType<typeof createBoard>;
	readonly crossings: Crossings;
	readonly tidy: ReturnType<typeof sweeper>;
	readonly unowned: LeaseEvent[];
	readonly takenUnowned: TakenCall[];
	/** Background jobs judged by their whole command to only wait, by call. */
	readonly waitingCalls: Map<string, string>;
	readonly leasing: ReturnType<typeof createLeasing>;
	readonly answered: Set<string>;
	readonly left: Map<string, Left>;
	readonly owing: ReturnType<typeof createOwing>;
	readonly awaiting: ReturnType<typeof createAwaiting>;
	readonly waiting: Waiting | undefined;
	readonly settleWatch: ReturnType<typeof watchSettling> | undefined;
	readonly wanting: Map<WantKind, Want>;
	/**
	 * The strip as last said on the bus, and whose: held until the peer
	 * is made, which takes it only where it is its own session's.
	 */
	strip?: StripSaid;
	/** Each session's footer as last said on the bus, held as its code is. */
	footers?: Map<string, SaidFooter>;
	/**
	 * What says the peer's footer with its tones only as a try, what
	 * tells who draws its line by what its node holds, and whose they are.
	 */
	tones?: {
		readonly peer: Peer;
		readonly trier: ToneTrier;
		readonly laid: LaidWatcher;
	};
	/** The person's word as last said on the bus, held as the strip is. */
	person?: PersonWordSaid;
	/**
	 * What each session runs as last said on the bus, by session: held
	 * until the peer is made, which takes its own. A process comes to
	 * few sessions, one more at each rollover, so none is dropped.
	 */
	codes?: Map<string, SaidCode>;
	/**
	 * The asks each session holds for its person's word and says no
	 * more, as last said on the bus, by session: held until the peer is
	 * made, which takes its own in place of what its last presence
	 * named.
	 */
	heldAsks?: Map<string, readonly HeldAsk[]>;
	readonly unlanded: Landing[];
	readonly undone: SessionEvent[];
	/** What this session proposed before its peer was made, kept once it is. */
	readonly unproposed: string[];
	readonly seen: Set<string>;
	readonly talks: ReturnType<typeof createTalks>;
	readonly pausing: ReturnType<typeof createPausing>;
	readonly handOver: () => ReturnType<typeof handOverOf> | undefined;
	readonly ordering: OrderStanding;
	readonly moving: ReturnType<typeof createMoving>;
	/** What says the session's own stuck word in its presence (stuck.ts). */
	readonly stuck: ReturnType<typeof createStuckSaying>;
}
