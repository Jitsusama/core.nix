/**
 * This session's own peer on the mesh: who it is, which groups it is
 * in, and the presence it publishes.
 *
 * A peer's addresses follow the quest it has loaded, so they are looked
 * up again whenever they might have changed, and each time its presence
 * is published afresh. It is in two kinds of group: those its work puts
 * it in (its scopes, see scope.ts), which are worked out again with its
 * work, and those it joined, which are its own to change and survive a
 * reload, because they are kept with its presence.
 *
 * Presence is published when something in it changes (its addresses,
 * its work, its groups, whether it is mid-run, what it waits on its
 * person for, what it landed), never on a clock, so a peer at rest
 * writes nothing however long it rests. The words a person reads (its
 * footer's, its usage, its step) are told for themselves at most once
 * in half a minute, and with anything else that moves
 * (presence-pace.ts). Its
 * file is written again only
 * when a refresh finds it names another process or host, which another
 * process must have written. What it landed is kept, like
 * its joined groups, across a reload and a rollover.
 *
 * What it waits on is never kept across a start, since whatever asked
 * belonged to the process that ended. What it wants word of from outside
 * (sense.ts) is kept, since the cell itself asked and its conversation
 * remembers asking: dropped at a start, it would wait on word nobody
 * watches for.
 *
 * Long because `localPeer` is one closure over the peer's state: its
 * addresses, groups, roles and the presence last published are refreshed
 * together, each read from the others, and split apart every part would
 * pass that state around. Pure readers it uses stand outside it, above.
 */

import type { LeavingFrom } from "../internal/carry/room-takes.ts";
import type { TickedOwner } from "../internal/process-ticks.ts";
import type { Mission } from "../internal/quest/fields/mission.ts";
import type { Served } from "../internal/quest/fields/serves.ts";
import { type Doing, readDoing } from "../internal/quest/sessions/doing.ts";
import type { SaidCode } from "../internal/session/code.ts";
import { recentEvents, type SessionEvent } from "../internal/session/events.ts";
import type { SaidFooter } from "../internal/session/footer.ts";
import { type HeldAsk, heldAsksFrom } from "../internal/session/held-asks.ts";
import {
	type LandingTakeBack,
	type LandingWithdrawn,
	takeBackLanding,
	withdrawnAmong,
} from "../internal/session/landing-withdrawn.ts";
import {
	type Landing,
	standing,
	withLanding,
	withoutLanding,
} from "../internal/session/landings.ts";
import type { SaidStrip } from "../internal/session/strip.ts";
import type { JobWait } from "../jobs/waits.ts";
import type { TerminalSessionHandle } from "../terminal/index.ts";
import {
	addressesOf,
	heldBy,
	loadedAddress,
	olderAddresses,
	olderAddressesOff,
	type QuestRecords,
	questAddress,
	sessionAddress,
	signaturesOfOthers,
	signingSince,
	yieldsTo,
} from "./address.ts";
import type { Receiver } from "./attention.ts";
import { heldAsSaid } from "./held-as-said.ts";
import { takeHeldAtStart } from "./kept-holding.ts";
import type { LandingKeeper } from "./landing-history.ts";
import { type SaidLoad, tellsAnew } from "./load.ts";
import type { Look } from "./looks/looks.ts";
import type { Listener } from "./message.ts";
import type { MoveOff, Moving } from "./moving.ts";
import { hubTakesNone } from "./need-route.ts";
import { olderKept } from "./older-kept.ts";
import {
	type FenceKind,
	joinedWithin,
	joinRefused,
	type Lineage,
	ownsWith,
	type PeerState,
	type Presence,
	type PresenceLeases,
	type Presences,
	type QuestInfo,
	questKeptHome,
	type StandsAtTop,
	workOf,
} from "./presence.ts";
import {
	type CarrySaid,
	carryToSay,
	leavesToSay,
	stepsToSay,
} from "./presence-carry.ts";
import { type Code, codeToSay } from "./presence-code.ts";
import { type Footer, footerToSay } from "./presence-footer.ts";
import { looksToSay, type SaidLook } from "./presence-looks.ts";
import { type Outgrown, outgrownToSay } from "./presence-outgrown.ts";
import { ranksByHand, WORDS_EVERY_MS, wordsPace } from "./presence-pace.ts";
import { personToSay, spokeKept, spokeNow } from "./presence-person.ts";
import { realmChosenKept } from "./presence-realm.ts";
import { liveRoles, type Roles } from "./presence-roles.ts";
import { rolledFromSaid } from "./presence-rolled-from.ts";
import { type QuestRead, roomsRefusedOf } from "./presence-rooms.ts";
import { beganKept, sameRun } from "./presence-run.ts";
import { type ScreenFocus, screenToSay } from "./presence-screen.ts";
import type { Share } from "./presence-shares.ts";
import { type Strip, stripToSay } from "./presence-strip.ts";
import { stuckHeld } from "./presence-stuck.ts";
import {
	type SaidToDo,
	toDosHeldBy,
	toDosNow,
	toDosToSay,
} from "./presence-to-dos.ts";
import { waitsToSay } from "./presence-waits.ts";
import { heldTreesOf, sharedRepositories } from "./scope.ts";
import { type Sense, sensesIn } from "./sense.ts";
import { type StepDetail, stepName } from "./step.ts";
import type { Stop } from "./stop.ts";
import { ownedPrefixes, subjectsOf } from "./subjects.ts";
import { carriedUsage, type SessionUsage } from "./usage.ts";
import type { WaitingItem } from "./waiting.ts";
import { everyItemKnown } from "./waiting-known.ts";
import {
	shownFirst,
	type Want,
	type WantKind,
	wantsThePerson,
} from "./want.ts";

export interface Peer {
	readonly session: string;
	/** Stop trailing publication when this runtime shuts down. */
	dispose(): void;
	/** The addresses it answers to, the one it signs with first. */
	readonly addresses: readonly string[];
	/** The address it signs with. */
	readonly signature: string;
	/**
	 * Every group it is in, its scopes and those it joined, sorted, less
	 * any joined group set aside (`setAside`).
	 */
	readonly groups: readonly string[];
	/** The groups its work puts it in, sorted. */
	readonly scopes: readonly string[];
	/** The groups it joined itself, sorted, set aside or not. */
	readonly joined: readonly string[];
	/**
	 * The groups it joined that its scopes leave no room for, sorted: it
	 * hears none of them, but they stay its choice and are in force again
	 * once there is room (`joinedWithin`).
	 */
	readonly setAside: readonly string[];
	/** The peers it has stopped reaching it (see stop.ts). */
	readonly stops: readonly Stop[];
	/** Who messages reach, as `reaches` asks. */
	readonly listener: Listener;
	/** What it works on and owns, as attention asks. */
	readonly receiver: Receiver;
	/** Whether it is in the middle of a run. */
	readonly busy: boolean;
	/** Whether it is paused, until a resume or a talk that may lift it. */
	readonly paused: boolean;
	/** The cell whose steer holds it paused; nothing while its person does. */
	readonly pausedBy: string | undefined;
	/** The move its person asked, while it waits for the session to be free. */
	readonly moving: Moving | undefined;
	/**
	 * Whether a person has written in its session (driven.ts), or in
	 * the log it rolled over from.
	 */
	readonly driven: boolean;
	/**
	 * When its person last wrote in it, as its presence says it; none
	 * while no time is known. Its own word, where a store read back may
	 * lag what it said or hold no file of it.
	 */
	readonly spokenAt: string | undefined;
	/** Whether it is its person's own window (own-window.ts). */
	readonly ownWindow: boolean;
	/** What it says of its window's focus; nothing while that is unknown. */
	readonly screen: ScreenFocus | undefined;
	/**
	 * The address of the person's steward above its quest, while a live
	 * session other than this one answers to it: who carries what needs
	 * the person, never work questions. A steward with nobody there
	 * carries nothing, so the person's path falls back as if none were set.
	 */
	readonly stewardedBy?: string;
	/**
	 * The address of its own quest, when that quest is the person's
	 * steward: this session ends the person's path, talking with the
	 * person rather than through another steward.
	 */
	readonly stewards?: string;
	/**
	 * Whether the steward it goes by is one it fell to, its quests
	 * naming none: told what it lays for the person, and no more.
	 */
	readonly stewardFell?: boolean;
	/**
	 * The stewards live sessions name, where its quests name none and
	 * they name more than one: it takes none of them, and its tools
	 * say why nobody was told.
	 */
	readonly stewardClash?: readonly string[];
	/**
	 * The quest it has loaded, as its session's record names it, when it
	 * has one; its presence says the same once published.
	 */
	readonly quest?: string;
	/**
	 * Whether the quest it is on keeps its documents home, so whatever
	 * tells of what it lands says none of the session's words.
	 */
	readonly keepsHome: boolean;
	/** What it waits on its person for, standing longest (see want.ts). */
	readonly wants: Want | undefined;
	/**
	 * The acts it holds for its person's word, longest standing first:
	 * what an end for good takes back, since nobody is left to do them
	 * (asks-ended.ts). A question or a blocked line is no such act.
	 */
	readonly asks: readonly Want[];
	/**
	 * The live peer it left its quest's address to, since that peer
	 * already signed with it (see address.ts).
	 */
	readonly yieldedTo: Presence | undefined;
	/** What it landed within the day, newest first. */
	readonly landings: readonly Landing[];
	/** What it did within the hour, newest first (internal/session/events.ts). */
	readonly events: readonly SessionEvent[];
	/** Say it did this, keeping the newest twenty of the hour. */
	did(event: SessionEvent): void;
	/** Say it landed this, in place of any earlier landing of its ref. */
	landed(landing: Landing): void;
	/** Take back what landed as `ref`, when it did. */
	unlanded(ref: string): void;
	/**
	 * The landings it took back from its person's list, of those it
	 * holds, newest first (internal/session/landing-withdrawn.ts).
	 */
	readonly landingsWithdrawn: readonly LandingWithdrawn[];
	/**
	 * Take the landing it said as `ref` back from its person's list,
	 * answering what became of it: the landing stays, said withdrawn.
	 */
	withdrawLanding(ref: string): LandingTakeBack;
	/** Say it waits on its person for this, in place of any of its kind. */
	want(want: Want): void;
	/** Say it no longer waits for this kind; answers whether it did. */
	settle(kind: WantKind): boolean;
	/**
	 * Say which asks it holds for its person's word and says no more,
	 * at once, in place of those it named before; none says it holds
	 * none (see Presence's `heldAsks`). What its last presence named
	 * stands until this is first said, so a session that wakes names
	 * them until it has raised them again.
	 */
	holds(held: readonly HeldAsk[]): void;
	/** What it wants word of from outside, oldest first (see sense.ts). */
	readonly senses: readonly Sense[];
	/** Say it wants word of this, in place of any sense of its id. */
	sense(sense: Sense): void;
	/** Say it no longer wants word of this; answers whether it did. */
	unsense(id: string): boolean;
	/**
	 * Look its addresses and work up again, and publish any change; from
	 * `everyone`, when a clock has just listed every peer off the thread,
	 * and otherwise from a listing of its own.
	 */
	refresh(everyone?: readonly Presence[]): void;
	/**
	 * The node says a session on another machine answers to `address`:
	 * sign as this session from now on, rather than with that address,
	 * for as long as this peer lasts: a start or reload makes another
	 * (heldElsewhereIn, address.ts). True only when it answered to
	 * `address` and now doesn't; an address it doesn't answer to is
	 * left alone, so a later quest of that name is judged afresh.
	 */
	heldElsewhere(address: string): boolean;
	/**
	 * A node this peer can't see refused words signed `address`, while
	 * nothing this machine shows holds it but this session: sign as this
	 * session from now on and go on answering to `address`, so a line
	 * put to it still arrives, for as long as this peer lasts. One stale
	 * node's word then costs a session its signature, not its name: on
	 * 5 December a room started with an old store told eight live seats
	 * their names were another's, and each gave its name up whole. True
	 * only when it signed with `address`, its loaded quest's or an older
	 * quest's, and now doesn't. A line signed `address` after that is
	 * another's, and is heard (`Listener.unsigned`).
	 */
	signAsItself(address: string): boolean;
	/**
	 * Answer again to an address given up with `heldElsewhere`, to offer
	 * it to the node once more. True only when it had been given up.
	 */
	answerAgain(address: string): boolean;
	/** Say whether it is in the middle of a run. */
	setBusy(busy: boolean): void;
	/** Say whether it is paused, and by which cell's steer where not its person's. */
	setPaused(paused: boolean, by?: string): void;
	/**
	 * Say the move it waits to make and what holds it, or that none waits;
	 * a move asked passes over why the last was called off.
	 */
	setMoving(moving: Moving | undefined): void;
	/** Say the move waiting is off rather than made, and why. */
	callOffMove(off: MoveOff): void;
	/** Say a person has written in its session, and when; it stays said. */
	setDriven(at?: number): void;
	/** Say whether it is its person's own window, where that changed. */
	setOwnWindow(own: boolean): void;
	/**
	 * Say it is parking: ending idle to hold no memory until it is woken
	 * (parked.ts). It says so to the end, and its next start, a new peer,
	 * does not carry it. `wake` is the file its holder wakes it on, said
	 * in its presence so a node steering it can wake it with no live
	 * session on the machine.
	 */
	park(wake?: string): void;
	/** Say a park that failed part-way is taken back: it is up after all. */
	unpark(): void;
	/**
	 * Say its session has ended for good, as its last word, so the
	 * presence it leaves reads apart from a crashed session's, and which
	 * to-dos of its own it still holds, read afresh from its waiting
	 * folder. A parked peer says nothing more: it is still there to wake.
	 */
	end(): void;
	/**
	 * Say the end its session is making was chosen, by the session or
	 * its person, in every presence from here: said once what it held
	 * for its person's word is settled, and before {@link end}.
	 */
	chooseEnd(): void;
	/**
	 * Say the step a run is on: the tool it is running, and what the call
	 * is about (see step.ts). Told at most once every STEP_MS, since a
	 * node watches presence and a run starts a tool every few seconds;
	 * the newest step said inside that window is told when it ends, or
	 * with whatever else is told first (presence-pace.ts).
	 */
	setStep(tool: string, detail?: string): void;
	/** Say the run is thinking between tools, under the same clock. */
	setThinking(): void;
	/**
	 * Tell now whatever of its presence is untold, as its runtime ends:
	 * the words it holds for their time (presence-pace.ts) and the usage
	 * no telling carried yet. What its log keeps of it is read after.
	 */
	tellHeld(): void;
	/** What its model calls took, carried in from its last presence today. */
	readonly usage: SessionUsage | undefined;
	/** Keep this usage, told with the next presence written (usage.ts). */
	setUsage(usage: SessionUsage): void;
	/** What the mesh took of its hour and its day, carried in from its last presence. */
	readonly load: SaidLoad | undefined;
	/**
	 * Keep this load (load.ts), said at once where it tells a reader
	 * something it acts on (`tellsAnew`), so a sender reads it before it
	 * sends the next, and as it stands at a run's end. A count that only
	 * moved lays no presence, and no other record written says it.
	 */
	setLoad(load: SaidLoad): void;
	/**
	 * Say the jobs it has running, as its running note names them, at
	 * once; none says it waits on nothing (see Presence's `waits`).
	 */
	setWaits(waits: readonly JobWait[]): void;
	/**
	 * Say how a carry ordered of it stands, at once; none says no order
	 * stands (see Presence's `carry`).
	 */
	setCarry(carry: CarrySaid | undefined): void;
	/**
	 * Say its strip as it stands, at once; one with no line says none
	 * (see Presence's `strip`).
	 */
	setStrip(strip: SaidStrip): void;
	/**
	 * Say its footer as it stands (see Presence's `footer`): who draws
	 * it, its parts' ranks and tones and a part set by hand at once, its
	 * other words at the pace of a step (presence-pace.ts).
	 */
	setFooter(footer: SaidFooter): void;
	/**
	 * Say its last telling that its work has outgrown one cell, at
	 * once (see Presence's `outgrown`). One out of shape leaves what
	 * stood as it was.
	 */
	setOutgrown(toldAt: string, signs: readonly string[]): void;
	/**
	 * Say what the person said in it of themselves, at once: that they
	 * left or are back, since when. One out of shape leaves what stood
	 * (see Presence's `person`).
	 */
	setPerson(word: unknown): void;
	/** Say why it is stuck, or nothing once it isn't (presence-stuck.ts). */
	setStuck(word: unknown): void;
	/**
	 * Say the looks it holds, as their folder keeps them, at once: those
	 * still standing are said and the rest left out, and none says it
	 * has none (see Presence's `looks`).
	 */
	setLooks(looks: readonly Look[]): void;
	/**
	 * Say what it has waiting on the person, as its quest's file
	 * keeps them, at once (see Presence's `toDos`), and with them which
	 * of its own its waiting folder still keeps, read then as it is
	 * when the peer is made, parks and ends (see Presence's
	 * `toDosHeld`).
	 */
	setToDos(items: readonly WaitingItem[]): void;
	/**
	 * Say what code it runs and whether it follows its install, at once,
	 * in place of what it said before (see Presence's `code`).
	 */
	setCode(code: SaidCode): void;
	/**
	 * Say whether the window showing it has its person's focus, as of
	 * `at`, a time in milliseconds. Told the same again, it keeps the time
	 * focus last changed; told a time that is none, it keeps what it said
	 * (see Presence's `screen`).
	 */
	setScreen(focused: boolean, at: number): void;
	/**
	 * Say of its window exactly `said`, its time as it was, or nothing:
	 * what it said before a park that was taken back, or nothing once
	 * what it last said may be of another window than the one showing it.
	 */
	sayScreen(said: ScreenFocus | undefined): void;
	/**
	 * Join a canonical group; answers whether it was new and is in force.
	 * One it may not join (`joinRefused`) is not joined, and answers false
	 * too, as does one the refresh after it must set aside at once.
	 */
	join(group: string): boolean;
	/**
	 * Leave a canonical group it joined; answers whether it had. A scope
	 * is not left this way: it follows the work.
	 */
	leave(group: string): boolean;
	/** Stop a peer reaching this one; answers whether it was new. */
	stop(stop: Stop): boolean;
	/** Lift the stop on an address; answers whether there was one. */
	lift(address: string): Stop | undefined;
}

/** Where a peer finds what it needs to know about itself. */
export interface Surroundings {
	readonly session: string;
	readonly cwd: string;
	readonly records: QuestRecords;
	readonly presences: Presences;
	/**
	 * The machine it would leave for a room, whose folders say which of
	 * its trees a room takes (presence-rooms.ts); this machine's home and
	 * the work broker's trees when not given.
	 */
	readonly leaving?: LeavingFrom;
	/** The process holding this session, when the machine would say. */
	readonly owner?: TickedOwner;
	readonly hosted?: Presence["hosted"];
	/**
	 * The session this one carries on from, when pi rolled its log over
	 * into a fresh one: the same peer under a new session id.
	 */
	readonly previous?: string;
	/**
	 * The sessions last counted still there (see liveness.ts), or nothing
	 * before any count, when every presence is taken as there.
	 */
	readonly live?: () => ReadonlySet<string> | undefined;
	/**
	 * The window title pi gives this session now, read at each publish so
	 * a rename reaches presence with the next thing the peer says.
	 */
	readonly title?: () => string | undefined;
	/** The terminal window this session runs in, when a driver names one. */
	readonly terminal?: TerminalSessionHandle;
	/** The clock, in milliseconds; the system's unless a test sets one. */
	readonly now?: () => number;
	/**
	 * Where what it lands is kept past its presence, told whose each one
	 * is (see landing-history.ts).
	 */
	readonly history?: LandingKeeper;
	/** How its commands are fenced, when the harness says. */
	readonly fence?: FenceKind;
	/**
	 * The word the starter of this run left that it chose the session's
	 * realm, as the start took it from its environment (presence-realm.ts).
	 */
	readonly realmChosenBy?: string;
	/** The failed-carry steps its harness believes, when it says. */
	readonly carryFailedSteps?: readonly string[];
	/** What its carry leaves where it lies, when its harness says. */
	readonly carryLeaves?: readonly string[];
	/** What its harness leases, when it says (see Presence's `leases`). */
	readonly leases?: PresenceLeases;
	/**
	 * The owner lines in Joel's config, `prefix=ADDRESS` each, read at
	 * each refresh so a switch that rewrites them is said with the next
	 * (see subjects.ts). Left out, it owns no subjects by them.
	 */
	readonly owners?: () => readonly string[];
	/**
	 * The areas a quest's landings led, read at each refresh for the
	 * quest it has loaded and said after its README's subjects (see
	 * led-areas.ts). Left out, it says none.
	 */
	readonly ledAreas?: (quest: string) => readonly string[];
	/**
	 * The folder of what waits on the person (waiting.ts), where it
	 * reads which to-dos of its own it still holds. Left out, it says
	 * nothing of them.
	 */
	readonly waiting?: string;
	/**
	 * Told the joined groups a refresh newly sets aside (`setAside`), as a
	 * scope gained at a refresh no join is asked about, so the session
	 * knows it no longer hears them, at its first refresh too for a scope
	 * gained while it was down. Not told of those its last presence held
	 * aside, which it was told of then, nor of a group its own join sets
	 * aside at once, which mesh_join says. One that throws is told again
	 * at the next refresh.
	 */
	readonly onSetAside?: (groups: readonly string[]) => void;
	/**
	 * Told the addresses its last presence held that it lets go, since
	 * their hyphae's records list it nowhere (older-kept.ts): once each,
	 * as the peer is made or at a later refresh, to say so in its log.
	 * One that throws costs only the saying.
	 */
	readonly onLetGo?: (addresses: readonly string[]) => void;
	/**
	 * The senses its log kept that it takes up (senses-kept.ts): on
	 * another machine, which it was carried from, or here, where no
	 * presence of it is left. They stand in place of any its presence
	 * here last held, which is older than its time there.
	 */
	readonly carriedSenses?: readonly Sense[];
	/**
	 * Told the senses it holds each time one is said or lowered, so its
	 * log keeps them for a machine it is carried to. One that throws
	 * costs only the keeping.
	 */
	readonly onSenses?: (senses: readonly Sense[]) => void;
}

/**
 * How long a step told stands before a newer one is told: the pace of
 * every word of a presence told for itself, a step being one.
 */
export const STEP_MS = WORDS_EVERY_MS;

/**
 * What a peer is doing, as the desktop shows it: paused by its person
 * (over all else, since nothing runs until they resume it), busy
 * (mid-run, since when and on what step), waiting on its person while
 * idle, or listening.
 */
export function stateOf(
	busy: boolean,
	waiting: boolean,
	paused = false,
	parked = false,
): PeerState {
	if (parked) return "parked";
	if (paused) return "paused";
	if (busy) return "busy";
	return waiting ? "waiting" : "listening";
}

/** A step as a run says it, and when it began. */
interface Step {
	readonly kind: "tool" | "thinking";
	readonly name: string;
	readonly detail: string;
	readonly began: number;
}

/** Whether two steps are the same, whenever each began. */
function sameStep(one: Step, other: Step): boolean {
	return (
		one.kind === other.kind &&
		one.name === other.name &&
		one.detail === other.detail
	);
}

/** A list under `name` as a presence says it: left out when empty. */
function listed<Name extends string, Item>(
	name: Name,
	items: readonly Item[],
): Partial<Record<Name, readonly Item[]>> {
	return items.length > 0
		? ({ [name]: items } as Record<Name, readonly Item[]>)
		: {};
}

/**
 * The step presence says in full: waiting, while the person's want
 * stands mid-run, since a gate is holding the run; else the step said.
 */
function stepDetailOf(
	busy: boolean,
	step: Step | undefined,
	want: Want | undefined,
): { stepDetail?: StepDetail } {
	if (!busy) return {};
	if (want) {
		return {
			stepDetail: {
				kind: "waiting",
				name: want.kind,
				detail: want.said,
				since: want.since,
			},
		};
	}
	if (!step) return {};
	return {
		stepDetail: {
			kind: step.kind,
			name: step.name,
			detail: step.detail,
			since: new Date(step.began).toISOString(),
		},
	};
}

/**
 * A presence's doing field, read from what the quest workflow last
 * said for this session, when it said anything.
 */
function doingOf(
	folder: string | undefined,
	session: string,
): { doing?: Doing } {
	const doing = folder ? readDoing(folder, session) : undefined;
	return doing ? { doing } : {};
}

/** A presence's title field, when there is a title to say. */
function titled(title: string | undefined): { title?: string } {
	return title ? { title } : {};
}

/** This session's peer, with the groups it last joined. */
export function localPeer(at: Surroundings): Peer {
	// A peer carried on from an earlier session is the same peer: it takes
	// that session's presence as its own, and the presence is forgotten,
	// so nobody signs with its addresses and this peer keeps them.
	const previous = rolledFromSaid(at.previous, at.session).rolled_from;
	const carried = previous ? at.presences.of(previous) : undefined;
	if (carried) at.presences.forget(carried.session);
	const before = at.presences.of(at.session) ?? carried;
	let joined = [...(before?.joined ?? before?.groups ?? [])].sort();
	let stops: Stop[] = [...(before?.stops ?? [])];
	const now = at.now ?? Date.now;
	let landings: Landing[] = standing(before?.landings ?? [], now());
	// Which of them it took back from its person's list, as it last said:
	// a start says them again, and one whose landing is gone is let go.
	let withdrawn: LandingWithdrawn[] = withdrawnAmong(
		landings,
		before?.landingsWithdrawn ?? [],
	);
	let events: SessionEvent[] = recentEvents(before?.events ?? [], now());
	// The trees it holds, read again at each publish (scope.ts), those it
	// said before standing until the process has read the records.
	const held = heldTreesOf(at.session, at.records.trees, before?.trees);
	// Why no room would take it for one of those trees, read as they are,
	// or for one of its quest's, as each refresh last read the quest.
	let questRead: QuestRead | undefined;
	const refused = roomsRefusedOf(
		at.session,
		at.records.trees,
		before?.refusesCarry,
		at.leaving,
		now,
		() => questRead,
	);
	// A pause outlasts a reload, as its person left it, and a park: a
	// paused session is idle, so it parks, and the wake after it is no
	// resume. Until 6 December a park lost the pause, since a parked
	// presence says `parked` for its state.
	let paused =
		before?.state === "paused" ||
		(before?.state === "parked" && before.paused === true);
	let pausedBy = paused ? before?.pausedBy : undefined;
	// A move outlasts a reload, in the same process; the conversation that
	// takes the moved file up runs in another, and must not move again.
	const sameProcessAsBefore =
		before?.owner !== undefined && before.owner.pid === at.owner?.pid;
	let moving = sameProcessAsBefore ? before?.moving : undefined;
	// Why its last move was called off, kept as its move would be.
	let moveOff = sameProcessAsBefore ? before?.moveOff : undefined;
	// What it said of its window stands through a reload, which leaves
	// its process and so its window as they were. A park ends the process
	// or the screen, and what wakes is shown wherever it is opened next.
	// A process killed leaves its presence as it stood, and a later one
	// given its pid is told apart by when it started (presence-run.ts).
	let screen = sameRun(before, at.owner) ? before?.screen : undefined;
	// Words a person wrote stay in its log, whichever process holds it,
	// and a log rolled over into a fresh one is the same conversation,
	// which holds none: so that and when they wrote is read from the
	// presence it carries on from too, and passes to no other session.
	let spoke = spokeKept(before);
	// What the person said in it of themselves is a dated state, which
	// stands through a start until they say otherwise in it.
	let person = at.presences.of(at.session)?.person;
	const stuck = stuckHeld();
	// Judged anew by each start, from its window and its log.
	let ownWindow = false;
	let parked = false;
	// When its run began, read once: the same at every write after.
	const began = beganKept(before, at, now());
	// Who chose its realm: what this start took, or what the session's
	// own presence here last said, read once as the peer is made.
	const realmChosenBy = realmChosenKept(before, at);
	// When its session ended for good, once it has.
	let ended: string | undefined;
	// Whether the end it is making was chosen, once it has said so.
	let endChosen = false;
	// The file its holder wakes it on, while it's parked.
	let wakeFile: string | undefined;
	let scopes: string[] = [];
	let addresses: string[] = [];
	// The addresses the node said a session elsewhere answers to, which
	// this peer can't see: a room hears only the machines it links to.
	const heldAway = new Set<string>();
	// The addresses it answers to and no longer signs with, a node it
	// can't see having refused words signed so, each with when it stopped.
	const signedAway = new Map<string, string>();
	// Since when it signs with its quest's address, which a restart keeps,
	// so a holder reloaded, parked, restarted in place or rolled over still
	// holds it longer than one that took it meanwhile (address.ts); a
	// hosted one's presence goes, so its process keeps it (kept-holding.ts).
	let signsSince = takeHeldAtStart(before, at, now());
	// Found once a start: reading every README on each refresh would
	// cost a few hundred file reads per message.
	const remembered = [
		...(carried?.addresses ?? []),
		// Its own last presence, which a reload or a rolled-over log may
		// no longer find through the quests or the carried presence.
		...(before?.addresses ?? []),
	];
	// A peer that answered before answers to that at once, and reads the
	// READMEs off the thread: on 26 November the reading on the thread
	// held one start for 12.7 s. One new to the mesh still waits for them.
	const readOff = remembered.length > 0;
	let older = [
		...new Set([
			...(readOff ? [] : olderAddresses(at.session, at.records)),
			...remembered,
		]),
	];
	// What it remembers stands only where a record bears it out, asked
	// before it first answers to any of it (older-kept.ts); what a
	// reading of the records found is borne out already.
	const olderJudged = olderKept({
		quests: at.records.quests,
		sessions: previous ? [at.session, previous] : [at.session],
		now,
		...(at.onLetGo ? { letGo: at.onLetGo } : {}),
	});
	if (!readOff) olderJudged.borneOut(older);
	// A cell never split from itself, as the asking cell's own session
	// would say once it loaded the quest it sprouted. In any letters.
	const isOwn = (from: string, mine: readonly string[]): boolean =>
		mine.some((one) => one.toUpperCase() === from.toUpperCase());
	// The quests are read afresh, since the quest it asked under may have
	// listed it after it began, or be signed for by another peer now, and
	// it was still this cell's. Read once per loaded quest and split, not
	// on each refresh: a quest loaded later is a new pair, so it's read.
	// A peer that reads its older addresses off the thread reads these
	// off it too, since every sprouted quest names a split: it says the
	// split meanwhile, and takes it back if the reading finds it its own.
	// The first to ask starts a reading and the other joins it, rather
	// than sweep the store twice at once; a disposed peer reads no more.
	// A joined reading may have passed a quest listed since it began, so
	// a split it doesn't find is judged again at the next refresh.
	let reading: Promise<string[]> | undefined;
	const readOlderOff = (): { found: Promise<string[]>; joined: boolean } => {
		if (reading) return { found: reading, joined: true };
		reading = olderAddressesOff(at.session, at.records, () => disposed).finally(
			() => {
				reading = undefined;
			},
		);
		return { found: reading, joined: false };
	};
	let splitJudged: { key: string; itself: boolean } | undefined;
	const splitFromItself = (from: string, loaded?: string): boolean => {
		if (isOwn(from, [...addresses, ...older, sessionAddress(at.session)])) {
			return true;
		}
		const key = `${loaded ?? ""}\u0000${from.toUpperCase()}`;
		if (splitJudged?.key === key) return splitJudged.itself;
		if (!readOff) {
			splitJudged = {
				key,
				itself: isOwn(from, olderAddresses(at.session, at.records)),
			};
			return splitJudged.itself;
		}
		const judging = { key, itself: false };
		splitJudged = judging;
		const { found: answer, joined } = readOlderOff();
		answer
			.then((found) => {
				if (disposed || splitJudged !== judging) return;
				if (!isOwn(from, found)) {
					if (joined) splitJudged = undefined;
					return;
				}
				judging.itself = true;
				refresh();
			})
			.catch(() => {
				// A refresh that threw has the judgement already made, so the
				// peer's next refresh, at its next message or publish, says it.
			});
		return judging.itself;
	};
	let receiver: Receiver = { addresses, worksOn: "", owns: [] };
	let roles: Roles = {};
	// As its presence says them: without a steward it only fell to.
	let saidRoles: Roles = {};
	// Kept beside the roles rather than in them, since the roles are said
	// in the presence and this is for the peer's own sends.
	// Kept beside the roles too: whether its own quest is the person's
	// steward, which ends the person's path here.
	let stewards: string | undefined;
	let stewardClash: readonly string[] = [];
	let quest: string | undefined;
	let questInfo: QuestInfo | undefined;
	let mission: Mission | undefined;
	let standsAtTop: StandsAtTop | undefined;
	let home = false;
	// What a quest kept home leaves behind it. The session's own words
	// name what it works on: its strip, what it landed and did, what it
	// asks its person, the step it is on. So while it is on such a quest,
	// and for whatever it said until it put the quest down, the row says
	// none of them, nor a window title it had then.
	let keptUntil: number | undefined;
	let keptQuest: string | undefined;
	const keptTitles = new Set<string>();
	const keep = () => {
		if (!home) return;
		keptUntil = now();
		keptQuest = quest ?? keptQuest;
		const title = at.title?.();
		if (title) keptTitles.add(title);
	};
	/** Whether something said at `when` was said on a quest kept home. */
	const kept = (when: string): boolean =>
		home || (keptUntil !== undefined && !(Date.parse(when) > keptUntil));
	/**
	 * A want as the row says it: that it stands, and no word of what.
	 * The whole of what it asked, the parts that make it whole, the
	 * choices it offered and the panel it would have drawn are its words
	 * too, so the person answers one kept home in the session's window.
	 */
	const asked = (want: Want): Want => {
		if (!kept(want.since)) return want;
		const {
			asked: _whole,
			ask: _choices,
			panel: _drawn,
			parts: _parts,
			...standing
		} = want;
		return {
			...standing,
			said: `kept home with ${keptQuest ?? "its hypha"}`,
		};
	};
	/** Whether the step it is on was said on a quest kept home. */
	const keptStep = (): boolean =>
		home ||
		(keptUntil !== undefined && step !== undefined && !(step.at > keptUntil));
	let subjects: readonly string[] = [];
	let serves: readonly Served[] = [];
	let lineage: Lineage | undefined;
	let shares: readonly Share[] = [];
	let repo: string | undefined;
	let workspace: string | undefined;
	let busy = false;
	// When the run in progress began, and the step it was last said on.
	let since: string | undefined;
	// When this peer was made, or its session last began or ended a
	// run: nothing else stamps it (Presence.changed).
	let changed: string | undefined;
	let step: (Step & { at: number }) | undefined;
	// The telling of the words it holds for their time, while it holds
	// any, and when that telling is due.
	let dueTelling: ReturnType<typeof setTimeout> | undefined;
	let dueAt = 0;
	// The newest step is the one told when the words' time is up, so a
	// long tool started just after a short one is not hidden by it.
	const offerStep = (next: Step) => {
		if (!busy) return;
		const same = step !== undefined && sameStep(step, next);
		if (same && !dueTelling) return;
		if (!same) {
			step = { ...next, at: now() };
			// Taken on a quest kept home, it is kept though no telling
			// follows: one put down before the next would tell it whole.
			keep();
		}
		// A run starts a tool every few seconds: while the words are held
		// for their time, the telling then says this step, and nothing
		// more is read.
		if (dueTelling && now() < dueAt) return;
		publish();
	};
	// Every want standing, the person's or not; presence says which.
	const wanting = new Map<WantKind, Want>();
	// The asks it holds and says no more, as its last presence named
	// them: a session its person's pick woke holds its rows unraised
	// until its start raises them, and a record that named none would
	// read as the asks taken back. Whoever keeps the rows says them anew.
	let heldAsks: readonly HeldAsk[] = heldAsksFrom(before?.heldAsks);
	const forPerson = (want: Want) => wantsThePerson(want.kind);
	const personal = () => [...wanting.values()].filter(forPerson);
	// What it wants word of from outside, as its last presence said it,
	// or as its log kept it: on the machine it was carried from, or
	// here where no presence of it is left.
	const senses = new Map<string, Sense>(
		(at.carriedSenses ?? sensesIn(before?.wanting)).map((one) => [one.id, one]),
	);
	const sensesChanged = () => {
		try {
			at.onSenses?.([...senses.values()]);
		} catch {
			// Only the keeping is lost: the presence still says them.
		}
	};
	let usage = carriedUsage(before?.usage, new Date(now()));
	let load = before?.load;
	// The load its presence carries: as last told (setLoad, setBusy).
	let loadSaid = load;
	// Never carried from its last presence: its job host says them again
	// at each start, and a start asks it (lib/jobs/waits.ts).
	let waits: readonly JobWait[] = [];
	// Never carried by a start: an order is of the process that took it.
	let carry: CarrySaid | undefined;
	// Never carried either: whoever keeps the strip says it again as the
	// session starts (lib/internal/session/strip.ts).
	let strip: Strip | undefined;
	// Never carried either: whoever draws the footer says it again as
	// the session starts (lib/internal/session/footer.ts).
	let footer: Footer | undefined;
	// Carried through a start: a session is told again only once it has
	// compacted since or gained a sign, so nothing would say it anew.
	let outgrown: Outgrown | undefined = before?.outgrown;
	// Never carried either: whoever keeps the looks says them again as
	// the session starts and on each tick of their clock.
	let looks: readonly SaidLook[] | undefined;
	// Never carried either: whoever keeps what waits says it at a start.
	let toDos: readonly SaidToDo[] = [];
	// Never carried either: what a last presence held may have settled
	// since, so it is read from its waiting folder as the peer is made,
	// before its first presence, and none of a quest kept home is named.
	const toDosHeldNow = () =>
		at.waiting === undefined
			? undefined
			: toDosHeldBy(everyItemKnown(at.waiting), at.session, (of) =>
					questKeptHome(at.records.quests, of),
				);
	let toDosHeld = toDosHeldNow();
	const readToDosHeld = () => {
		toDosHeld = toDosHeldNow();
	};
	// Never carried either: the code that loads says what it is as the
	// session starts (lib/internal/session/code.ts).
	let code: Code | undefined;
	// The joined groups in force: its scopes go first, as its work puts
	// it there, and those past the room are set aside, still its choice.
	const inForce = () => joinedWithin(scopes, joined);
	const groups = () => [...new Set([...scopes, ...inForce()])].sort();
	// What was last published, less its time, so an unchanged presence is
	// not written again.
	let published: string | undefined;
	let disposed = false;
	// The ranks of its footer's parts its person sets by hand, as whoever
	// says the footer marks them: told at once, where its other words wait.
	let byHand: ReadonlySet<number> = new Set();
	const pace = wordsPace(now, () => byHand);
	const dropHeld = () => {
		if (dueTelling) clearTimeout(dueTelling);
		dueTelling = undefined;
	};
	const tellLater = (afterMs: number) => {
		const timer = setTimeout(() => {
			// Before the telling: one that finds time still left, as where
			// a timer fires ahead of its clock, sets the next.
			dueTelling = undefined;
			try {
				publish();
			} catch {
				// What a publish reads may throw once pi switched its session
				// out, and a throw from a timer ends the process: the words
				// then go with the next thing said.
			}
		}, afterMs);
		timer.unref?.();
		dueAt = now() + afterMs;
		return timer;
	};
	const publish = (atOnce = false) => {
		if (disposed) return;
		keep();
		changed ??= new Date(now()).toISOString();
		const waited = shownFirst(personal());
		const doing = doingOf(at.records.doing, at.session);
		const title = at.title?.();
		const lines = Object.fromEntries(
			Object.entries(strip ?? {}).filter(([, line]) => !kept(line.at)),
		);
		const landingsSaid = landings.filter((landing) => !kept(landing.at));
		const said: Omit<Presence, "at"> = {
			session: at.session,
			addresses,
			groups: groups(),
			joined,
			...(stops.length > 0 ? { stops } : {}),
			worksOn: receiver.worksOn,
			owns: receiver.owns,
			...(quest ? { quest } : {}),
			busy,
			state: stateOf(busy, personal().length > 0, paused, parked),
			...(paused && parked ? { paused: true as const } : {}),
			...(paused && pausedBy !== undefined ? { pausedBy } : {}),
			...(parked && wakeFile ? { wake: wakeFile } : {}),
			began,
			...(realmChosenBy ? { realmChosenBy } : {}),
			...(ended ? { ended } : {}),
			...(endChosen ? { endChosen: true as const } : {}),
			...(busy && since ? { since } : {}),
			changed,
			...(busy && step ? { step: stepName(step) } : {}),
			// The step in full is the call's own words, as a ticked item's.
			...(keptStep() ? {} : stepDetailOf(busy, step, waited && asked(waited))),
			...(waited ? { wants: asked(waited) } : {}),
			// Its senses go after its wants, as the node reads them: each as
			// it was said, with no word of the person, whom none waits on.
			...(wanting.size + senses.size > 0
				? {
						wanting: [
							...[...wanting.values()]
								.sort(
									(one, other) =>
										Date.parse(one.since) - Date.parse(other.since),
								)
								.map((want) => ({
									...asked(want),
									forPerson: forPerson(want),
								})),
							...senses.values(),
						],
					}
				: {}),
			// An ended session holds nothing for its person's word.
			...(heldAsks.length > 0 && !ended ? { heldAsks } : {}),
			...(usage ? { usage } : {}),
			...(loadSaid ? { load: loadSaid } : {}),
			// An ended session runs nothing, whatever its job host last said.
			...(waits.length > 0 && !ended ? { waits } : {}),
			// An ended session carries nothing and refuses nothing more.
			...(carry && !ended ? { carry } : {}),
			...(Object.keys(lines).length > 0 ? { strip: lines } : {}),
			// An ended session draws no line, and a parked one's pi has
			// gone until it is woken, so none is said for either: what
			// one held from before would read as how it stands now.
			...(footer && !ended && !parked ? { footer } : {}),
			// Said by an ended session too: a cell it started may make its
			// hypha after, and reads the telling its start came after here.
			...(outgrown ? { outgrown } : {}),
			// Said by an ended session too: it is the person's word, not
			// the session's state.
			...(person ? { person } : {}),
			...stuck.said(paused || parked || Boolean(ended)),
			// A look's words are its quest's, so one kept home says none; an
			// ended session holds none, since whoever carries its quest on
			// says them and the rest resolve.
			...listed(
				"looks",
				ended ? [] : (looks ?? []).filter((look) => !kept(look.at)),
			),
			// Its loaded quest's: none ended, none of a quest kept home.
			...listed("toDos", toDosNow(toDos, quest, Boolean(ended) || home)),
			// Said by an ended session too, and empty where it holds none: a
			// reader lets go what it lacks, and keeps all where it is missing.
			...(toDosHeld ? { toDosHeld } : {}),
			// An ended session runs nothing, whatever it last said.
			...(code && !ended ? { code } : {}),
			...listed("landings", landingsSaid),
			// Those of them it took back from its person's list, said for as
			// long as the landing is.
			...listed("landingsWithdrawn", withdrawnAmong(landingsSaid, withdrawn)),
			...listed(
				"events",
				events.filter((event) => !kept(event.at)),
			),
			...held(),
			...refused(),
			...(at.owner ? { owner: at.owner } : {}),
			...(at.hosted ? { hosted: at.hosted } : {}),
			// A quest kept home names its session, so its window says it, and
			// goes on saying it once the quest is put down.
			...(home || (title !== undefined && keptTitles.has(title))
				? {}
				: titled(title)),
			...(at.terminal ? { terminal: at.terminal } : {}),
			...saidRoles,
			...(signsSince ? { signsSince: signsSince.since } : {}),
			...(workspace ? { workspace } : {}),
			...(questInfo ? { questInfo } : {}),
			// What its quest's cell is for: left out, never null, where
			// the quest states none, and of a quest kept home.
			...(mission ? { mission } : {}),
			// A line of its plan and of its Journey, which a quest kept home
			// keeps, as it does one still standing from before it was put down.
			...(doing.doing && kept(doing.doing.at) ? {} : doing),
			...(standsAtTop ? { standsAtTop } : {}),
			...(subjects.length > 0 ? { subjects } : {}),
			// An ended session works with nobody, so its last word serves and
			// shares none.
			...(serves.length > 0 && !ended ? { serves } : {}),
			// Where its work came from stays true once it ends, for the map.
			...(lineage ? { lineage } : {}),
			...(shares.length > 0 && !ended ? { shares } : {}),
			cwd: at.cwd,
			...(repo ? { repo } : {}),
			...(moving ? { moving } : {}),
			...(moveOff ? { moveOff } : {}),
			...spoke,
			...(previous ? { rolled_from: previous } : {}),
			// An ended session takes nothing, a turn or otherwise.
			...(ownWindow && !ended ? { ownWindow: true as const } : {}),
			// An ended session is shown in no window.
			...(screen && !ended ? { screen } : {}),
			...(at.fence ? { fence: at.fence } : {}),
			// Said by an ended session too: its node may still be writing
			// the word that its carry failed.
			...stepsToSay(at.carryFailedSteps),
			// Only while its pi runs: a parked or ended session is carried
			// by whichever harness next starts it, which this one can't say.
			...(ended || parked ? {} : leavesToSay(at.carryLeaves)),
			...(at.leases ? { leases: at.leases } : {}),
		};
		const text = JSON.stringify(said);
		if (text === published) {
			dropHeld();
			return;
		}
		// A parked or ended session tells its words now: no clock of its
		// own is left to tell them on. So does one whose file a refresh
		// found gone or another's, which is told whole.
		const holdFor =
			atOnce || published === undefined || parked || ended
				? 0
				: pace.holdsFor(said);
		if (holdFor > 0) {
			dueTelling ??= tellLater(holdFor);
			return;
		}
		dropHeld();
		try {
			at.presences.publish({ ...said, at: new Date().toISOString() });
			published = text;
			pace.told(said);
		} catch {
			// Unpublished, this peer still hears its groups until it ends;
			// it is only other senders who cannot see it there.
		}
	};
	// Whatever is untold, held for its time or not: usage is kept with
	// no telling of its own, and a telling that failed left its words.
	const tellHeld = () => {
		dropHeld();
		try {
			publish(true);
		} catch {
			// What a publish reads may throw as its session goes; only the
			// words held are lost.
		}
	};
	let yieldedTo: Presence | undefined;
	// The joined groups last found set aside, first those its last
	// presence held aside, which it was told of then, so a scope gained
	// while it was down is told at its first refresh; and the group a
	// join is adding, said by the join itself.
	const heardBefore = new Set(before?.groups ?? []);
	let aside: ReadonlySet<string> = new Set(
		(before?.joined ?? []).filter((group) => !heardBefore.has(group)),
	);
	let joining: string | undefined;
	const refresh = (listed?: readonly Presence[]) => {
		const everyone = listed ?? at.presences.all();
		// Another process wrote this peer's file: on 10 November a plain pi
		// opened a hosted conversation's log and left its own pid there,
		// which the host's peer, publishing only changes, never wrote over.
		// Two writers still alive would take turns at it each refresh; the
		// one-writer workflow ends a plain pi on a hosted log, so that's rare.
		// One that reads as nobody, as a host part no reader can name does,
		// or one swept away while this peer lives, is said again too, or the
		// peer stays unseen until something else it says changes (round
		// 000014 on #2803, B).
		const onDisk = everyone.find((one) => one.session === at.session);
		if (!onDisk || !heldAsSaid(onDisk, at)) published = undefined;
		const counted = at.live?.();
		const live = counted
			? everyone.filter((one) => counted.has(one.session))
			: everyone;
		const signing = loadedAddress(at.session, at.records);
		const heldSince =
			signsSince?.address === signing ? signsSince?.since : undefined;
		yieldedTo = yieldsTo(
			at.session,
			signing,
			signing !== undefined &&
				heldBy({ session: at.session, addresses }) === signing,
			live,
			heldSince,
		);
		older = olderJudged.keeps(older, signing);
		addresses = addressesOf(
			at.session,
			at.records,
			older,
			// An address the node says a session elsewhere answers to is as
			// taken as a local peer's, whichever quest of its it was.
			new Set([...signaturesOfOthers(at.session, everyone), ...heldAway]),
			yieldedTo !== undefined ||
				(signing !== undefined && heldAway.has(signing.toUpperCase())),
			new Set(signedAway.keys()),
		);
		signsSince = signingSince(signing, addresses, heldSince, now());
		const work = workOf(at.session, at.cwd, at.records);
		scopes = [...work.scopes];
		// A scope this refresh brought may leave no room for every joined
		// group; it owns only those in force, and those set aside stay
		// joined to come back once there is room.
		const kept = joinedWithin(scopes, joined);
		const inForceNow = new Set(kept);
		const nowAside = joined.filter((group) => !inForceNow.has(group));
		const newly = nowAside.filter(
			(group) => !aside.has(group) && group !== joining,
		);
		aside = new Set(nowAside);
		receiver = {
			addresses,
			worksOn: work.worksOn,
			owns: ownsWith(work.owns, kept),
			shared: sharedRepositories(work.owns, scopes),
			...(work.hears ? { hears: work.hears } : {}),
		};
		({
			said: saidRoles,
			roles,
			clash: stewardClash,
		} = liveRoles(work.orchestration, live, at.session, counted !== undefined));
		stewards = work.orchestration.stewards
			? questAddress(work.orchestration.stewards)
			: undefined;
		quest = work.quest;
		questRead = work.questRead;
		workspace = work.workspace;
		questInfo = work.questInfo;
		mission = work.mission;
		home = work.home === true;
		standsAtTop = work.standsAtTop;
		// Owned by the work it does now: the quest it signs for, unless it
		// yielded that to another live peer, and its session's own address,
		// never an older quest's it still answers to, or a need about that
		// quest's prefix would find every session that once ran it.
		const working = [
			...(signing && yieldedTo === undefined ? [signing] : []),
			sessionAddress(at.session),
		];
		// A README subject whose hub takes no need, declared before config
		// refused one, comes after the led areas, so within MOST_SUBJECTS it
		// never pushes out an area a need does reach (#2220's sixth
		// council, F58).
		const declared = work.subjects ?? [];
		subjects = subjectsOf(ownedPrefixes(at.owners?.() ?? [], working), [
			...declared.filter((one) => !hubTakesNone(one)),
			// The areas its changes led are read from the landing history,
			// which a quest kept home is kept out of.
			...(quest && !home && at.ledAreas ? at.ledAreas(quest) : []),
			...declared.filter(hubTakesNone),
		]);
		serves = work.serves ?? [];
		lineage =
			work.lineage && !splitFromItself(work.lineage.split_from, work.quest)
				? work.lineage
				: undefined;
		shares = work.shares ?? [];
		repo = work.repo;
		publish();
		// Told last, so the peer it tells of is whole and published first.
		if (newly.length === 0) return;
		try {
			at.onSetAside?.(newly);
		} catch {
			// Untold, as a stale pi throws once a reload replaced it: the next
			// refresh tells them, and the caller's refresh still stands.
			aside = new Set(nowAside.filter((group) => !newly.includes(group)));
		}
	};
	refresh();
	if (readOff) {
		readOlderOff()
			.found.then((found) => {
				olderJudged.borneOut(found);
				const more = found.filter((address) => !older.includes(address));
				if (disposed || more.length === 0) return;
				older = [...older, ...more];
				refresh();
			})
			.catch(() => {
				// A refresh that threw here has `older` already grown, so the
				// peer's next refresh, at its next message or publish, says it.
			});
	}
	return {
		session: at.session,
		get addresses() {
			return addresses;
		},
		get signature() {
			return addresses[0] ?? at.session;
		},
		get groups() {
			return groups();
		},
		get scopes() {
			return scopes;
		},
		get joined() {
			return joined;
		},
		get setAside() {
			const kept = new Set(inForce());
			return joined.filter((group) => !kept.has(group));
		},
		get stops() {
			return stops;
		},
		tellHeld,
		dispose() {
			// Its last words: a reload's next peer carries on from them.
			tellHeld();
			disposed = true;
			dropHeld();
		},
		get listener() {
			const unsigned = Object.fromEntries(
				[...signedAway].filter(([address]) => addresses.includes(address)),
			);
			return {
				addresses,
				groups: groups(),
				...(at.hosted ? { hosted: true } : {}),
				...(Object.keys(unsigned).length > 0 ? { unsigned } : {}),
			};
		},
		get receiver() {
			return receiver;
		},
		get busy() {
			return busy;
		},
		get paused() {
			return paused;
		},
		get pausedBy() {
			return pausedBy;
		},
		get moving() {
			return moving;
		},
		get driven() {
			return spoke.driven;
		},
		get spokenAt() {
			return spoke.spoken_at;
		},
		get ownWindow() {
			return ownWindow;
		},
		get screen() {
			return screen;
		},
		get stewardedBy() {
			return roles.stewardedBy;
		},
		get stewards() {
			return stewards;
		},
		get stewardFell() {
			return roles.stewardedBy !== saidRoles.stewardedBy;
		},
		get stewardClash() {
			return stewardClash;
		},
		get quest() {
			return quest;
		},
		get keepsHome() {
			return home;
		},
		get wants() {
			return shownFirst(personal());
		},
		get asks() {
			return personal()
				.filter((one) => one.kind === "approval")
				.sort((one, other) => Date.parse(one.since) - Date.parse(other.since));
		},
		get senses() {
			return [...senses.values()];
		},
		get usage() {
			return usage;
		},
		setUsage(next) {
			usage = next;
		},
		get load() {
			return load;
		},
		setLoad(next) {
			load = next;
			if (!tellsAnew(loadSaid, next)) return;
			loadSaid = next;
			publish();
		},
		setWaits(next) {
			waits = waitsToSay(next);
			publish();
		},
		setCarry(next) {
			carry = next && carryToSay(next);
			publish();
		},
		setStrip(next) {
			strip = stripToSay(next);
			publish();
		},
		setFooter(next) {
			footer = footerToSay(next);
			byHand = ranksByHand(next);
			publish();
		},
		setOutgrown(toldAt, signs) {
			const next = outgrownToSay(toldAt, signs);
			if (next === undefined) return;
			outgrown = next;
			publish();
		},
		setPerson(word) {
			const next = personToSay(word);
			if (next === undefined) return;
			person = next;
			publish();
		},
		setStuck(word) {
			if (stuck.told(word)) publish();
		},
		setLooks(next) {
			// A look's file outlives the session that laid it, so one laid on
			// a quest kept home is judged by its quest's README, which a
			// start that remembers nothing of the last still reads.
			const said = next.filter(
				(look) =>
					look.quest === undefined ||
					!questKeptHome(at.records.quests, look.quest),
			);
			looks = looksToSay(said);
			publish();
		},
		setToDos(next) {
			toDos = toDosToSay(next);
			readToDosHeld();
			publish();
		},
		setCode(next) {
			code = codeToSay(next);
			publish();
		},
		setScreen(focused, since) {
			if (screen?.focused === focused) return;
			const next = screenToSay(focused, since);
			if (next === undefined) return;
			screen = next;
			publish();
		},
		sayScreen(said) {
			if (screen?.focused === said?.focused && screen?.since === said?.since) {
				return;
			}
			screen = said;
			publish();
		},
		get yieldedTo() {
			return yieldedTo;
		},
		get landings() {
			return landings;
		},
		get events() {
			return events;
		},
		did(event) {
			events = recentEvents([event, ...events], now());
			publish();
		},
		landed(landing) {
			landings = withLanding(landings, landing, now());
			// A ref said again is another landing, which nothing took back.
			withdrawn = withdrawnAmong(landings, withdrawn);
			publish();
			// The history is a file the node serves whole, for a month: what
			// a quest kept home lands stays in this session's own memory.
			if (home) return;
			at.history?.landed(landing, {
				session: at.session,
				address: addresses[0] ?? at.session,
				...(quest ? { quest } : {}),
				...(repo ? { repo } : {}),
			});
		},
		unlanded(ref) {
			landings = withoutLanding(landings, ref);
			withdrawn = withdrawnAmong(landings, withdrawn);
			publish();
			at.history?.unlanded(at.session, ref);
		},
		get landingsWithdrawn() {
			return withdrawnAmong(landings, withdrawn);
		},
		withdrawLanding(ref) {
			const took = takeBackLanding(landings, withdrawn, ref, now());
			if (took.how !== "taken") return took;
			// Only the marks of landings it holds are kept, so they stay as
			// few as the landings. The history is told nothing: the landing
			// stands there as it was said.
			withdrawn = withdrawnAmong(landings, [...withdrawn, took.mark]);
			publish();
			return took;
		},
		want(want) {
			wanting.set(want.kind, want);
			publish();
		},
		settle(kind) {
			if (!wanting.delete(kind)) return false;
			publish();
			return true;
		},
		holds(held) {
			heldAsks = heldAsksFrom(held);
			publish();
		},
		sense(sense) {
			senses.set(sense.id, sense);
			publish();
			sensesChanged();
		},
		unsense(id) {
			if (!senses.delete(id)) return false;
			publish();
			sensesChanged();
			return true;
		},
		refresh,
		heldElsewhere(address) {
			const held = address.toUpperCase();
			const answers = () => addresses.some((one) => one.toUpperCase() === held);
			if (heldAway.has(held) || !answers()) return false;
			heldAway.add(held);
			refresh();
			return !answers();
		},
		signAsItself(address) {
			const held = address.toUpperCase();
			// Once said, it signs with it no longer, so a second word is no
			// news; its own address it has nothing to sign with in place of.
			if (addresses[0] !== held) return false;
			if (held === sessionAddress(at.session)) return false;
			signedAway.set(held, new Date(now()).toISOString());
			refresh();
			return true;
		},
		answerAgain(address) {
			if (!heldAway.delete(address.toUpperCase())) return false;
			refresh();
			return true;
		},
		setBusy(running) {
			const stamp = new Date(now()).toISOString();
			if (running && !busy) since = stamp;
			if (!running) since = undefined;
			if (running !== busy) changed = stamp;
			// A run's end says the load as it stands, in the record it lays
			// anyway; a step or a footer says it as last told (setLoad).
			if (busy && !running) loadSaid = load;
			step = undefined;
			busy = running;
			publish();
		},
		setPaused(now, by) {
			const cell = now ? by : undefined;
			if (paused === now && pausedBy === cell) return;
			paused = now;
			pausedBy = cell;
			publish();
		},
		setMoving(now) {
			moving = now;
			if (now !== undefined) moveOff = undefined;
			publish();
		},
		callOffMove(off) {
			moving = undefined;
			moveOff = off;
			publish();
		},
		setDriven(at) {
			if (spoke === spokeNow(spoke, at)) return;
			spoke = spokeNow(spoke, at);
			publish();
		},
		setOwnWindow(own) {
			if (ownWindow === own) return;
			ownWindow = own;
			publish();
		},
		park(wake) {
			parked = true;
			wakeFile = wake;
			// Read as it parks: no clock of its own reads it again until it wakes.
			readToDosHeld();
			publish();
			// A sender finds it parked by this, so it lands before the park.
			at.presences.settle();
		},
		unpark() {
			if (!parked) return;
			parked = false;
			wakeFile = undefined;
			publish();
		},
		end() {
			// A parked session is still there to wake, so it hasn't ended.
			if (parked) return;
			ended = new Date(now()).toISOString();
			// Read afresh: another hand may have settled one since it last read.
			readToDosHeld();
			publish();
		},
		chooseEnd() {
			if (endChosen) return;
			endChosen = true;
			publish();
		},
		setStep(tool, detail = "") {
			offerStep({ kind: "tool", name: tool, detail, began: now() });
		},
		setThinking() {
			offerStep({ kind: "thinking", name: "", detail: "", began: now() });
		},
		join(group) {
			if (joined.includes(group)) return false;
			if (joinRefused(groups(), group) !== undefined) return false;
			joined = [...joined, group].sort();
			joining = group;
			try {
				refresh();
			} finally {
				// Only this join's own refresh leaves its group untold.
				joining = undefined;
			}
			return groups().includes(group);
		},
		leave(group) {
			if (!joined.includes(group)) return false;
			joined = joined.filter((one) => one !== group);
			refresh();
			return true;
		},
		stop(stop) {
			if (stops.some((one) => one.address === stop.address)) return false;
			stops = [...stops, stop];
			publish();
			return true;
		},
		lift(address) {
			const lifted = stops.find((one) => one.address === address);
			if (!lifted) return undefined;
			stops = stops.filter((one) => one !== lifted);
			publish();
			return lifted;
		},
	};
}
