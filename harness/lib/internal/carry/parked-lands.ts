/**
 * Landing a session that left at rest, parked, with no pi started:
 * what `pi-carry arrive --parked` does once the arrival itself has
 * laid the session's log, trees and scratch and written its record,
 * all as any arrival does.
 *
 * A session at rest that software moves has nothing to do where it
 * lands until a word comes for it, and starting a pi to find that out
 * cost every such move a start and a model's turn. So its landing
 * leaves it as its park left it, a step at a time, each of which can
 * be refused:
 *
 * 1. `said`: its done file says it left at rest, with what its park
 *    kept (parked-said.ts).
 * 2. `record`: this arrival's record says it came whole. A scratch in
 *    parts, or an archive that follows its session, lands after and is
 *    laid then against a parked session; nothing here waits for it.
 * 3. `copy`: no copy of the session here may answer its address.
 * 4. `moment`: the moment its done file says its park began is not
 *    after this machine's clock now. That moment goes into the marker
 *    of step 13, and the retire of a park that is packed away tells
 *    it from a later park by it; one said ahead of now, which only a
 *    wrong clock or a forged done file says, would read as a later
 *    park to every retire here from then on.
 * 5. `again`: no marker here is of this very park. One is only where
 *    this park already landed here and no pi of the session has run
 *    since, so the arrival was started again in its hold: by a wake
 *    that ran the hold's first words, or after a landing that died
 *    past its marker. Either way the session comes up, awake, and
 *    takes that marker as a woken pi takes its own; parked again, the
 *    word that woke it would wait unread, and the warms sent while it
 *    was parked would be laid twice.
 * 6. `warm`: its cache carry and the warms sent while it was parked
 *    are laid (parked-warm.ts), waited for a little where they haven't
 *    landed whole. A carry drawn on its machine's default is laid
 *    only where the node says the machine it left was made by the
 *    one that made this, so the node is asked of the hold here, once, ahead of
 *    the carry; what it answers of the hold is judged at step 10. It
 *    writes nothing for that ask.
 * 7. `time`: a timed wake that travelled has not come yet. One whose
 *    instant has passed wakes at once: the session lands awake.
 * 8. `log`: its log is where `pi --session` finds it.
 * 9. `wake`: a wake of it on this machine would come back as itself,
 *    as a pi that parks here is held to (parked-wake.ts).
 * 10. `hold`: this machine's node says the hold this process runs in
 *    was started as this session's arrival, so the park marks no
 *    other hold: the node finds a hold by its asker's forebears, and
 *    a landing asked from inside a session's own hold would park that
 *    session. It is told by the words the hold was started with: the
 *    line that runs pi-carry's arrive, then the hypha, the machine it
 *    left and the session, with who carried it and why after them. A
 *    hold its node says is another session's own is refused whatever
 *    it was started with.
 * 11. `presence`: its last presence, as its log keeps it, is said to
 *    the node (parked-presence.ts), which judges it as a pi's, the
 *    addresses it names among the rest.
 * 12. `named`: the node names what a wake starts the hold with, the
 *    session itself, as a parking session names its own.
 * 13. `marker`: its park's marker is written, this boot's, with what
 *     travelled and this machine's own log, folder, wake and process,
 *     paused where the presence said is, and answering to the
 *     addresses of that presence: those its node took, never the done
 *     file's, which a fenced command of the hypha could have written
 *     as another session's.
 *     With it, where a timed wake travelled with its will, the will
 *     is kept as a parking session keeps its own, so the start its
 *     node makes at that time reads as that wake (lib/mesh/
 *     own-wake.ts). A will signed by an address its presence doesn't
 *     name is refused at step 11, before the node is told anything.
 * 14. `park`: the node marks the hold parked, until the instant a
 *     timed wake travelled with where one did. It is asked last, since
 *     nothing takes that mark back.
 *
 * The marker is written before the hold is parked, as a park writes
 * its own before its holder is told, so a line sent between the two
 * finds a session that says it is parked and is kept for it by its
 * node, which wakes the hold for it once it has parked.
 *
 * Where a step is refused, what the steps before it laid for a park is
 * taken back (the will, the marker, the naming, the presence said), the step and
 * why are answered, and the caller starts the session's pi: awake and
 * whole, as every arrival landed before. What was laid for the session
 * itself stays: the cache carry is its pi's to take up.
 *
 * One naming is never taken back: where the node never said whether
 * it parked the hold (it hung up, or stayed silent), it may have
 * marked it all the same. The pi then started in that hold parks it
 * by ending, and the wake of a hold so parked must start the session
 * itself, not the arrival it was started as, which would lay the
 * session's log over what it wrote since.
 */

import type { Will } from "../../mesh/own-wake.ts";
import type { Parked } from "../session/park-marker.ts";
import { messageOf } from "./message.ts";
import type { SaidPresence } from "./parked-presence.ts";
import { addressesIn, type ParkedCame, parkedSaidIn } from "./parked-said.ts";
import type { Unwarmed, WarmLaid } from "./parked-warm.ts";

/** The step a parked landing was refused at. */
export type LandingStep =
	| "said"
	| "record"
	| "copy"
	| "moment"
	| "again"
	| "warm"
	| "time"
	| "log"
	| "wake"
	| "hold"
	| "presence"
	| "named"
	| "marker"
	| "park";

/** What a node answered an ask: done, or why not. */
export type NodeAnswer =
	| { readonly ok: true }
	| {
			readonly ok: false;
			readonly why: string;
			/** It never said either way: what was asked may be done all the same. */
			readonly unanswered?: true;
	  };

/** The asks a parked landing makes of this machine's node. */
export interface NodeAsks {
	/**
	 * The command the hold this process runs in was started with, and
	 * the session its node holds as that hold's own, where it says one.
	 */
	held(): Promise<
		| {
				readonly ok: true;
				readonly command: readonly string[];
				readonly ownSession?: string;
				/**
				 * The machine its session left was made by the machine
				 * that made this one: said only where its node says so.
				 */
				readonly madeAlike?: true;
		  }
		| { readonly ok: false; readonly why: string }
	>;
	/** Says `presence` on a connection held until this process ends. */
	present(presence: SaidPresence): Promise<NodeAnswer>;
	/** Lets that presence go, for a pi started in the landing's place to say its own. */
	absent(): void;
	/** Names what a wake starts the hold with, and no sooner. */
	name(command: readonly string[]): Promise<NodeAnswer>;
	/** Takes that naming back. */
	unname(): Promise<NodeAnswer>;
	/** Marks the hold parked, to be woken at `wakesAt` where one is given. */
	park(wakesAt: string | undefined): Promise<NodeAnswer>;
}

/** How long a file its done file names is waited for, where it hasn't landed whole. */
export const WARM_AWAITED_MS = 30_000;

/** How long between two looks for such a file. */
export const WARM_LOOKS_EVERY_MS = 250;

/** A session landing parked, and what its landing asks of this machine. */
export interface ParkedLanding {
	readonly session: string;
	readonly quest: string;
	/** The machine it left. */
	readonly from: string;
	/** Its done file, as it was read. */
	readonly done: unknown;
	/** Whether this arrival's record says it came whole. */
	readonly recordedWhole: () => boolean;
	/** Whether a copy of the session here may answer its address. */
	readonly copyHere: boolean;
	/** When the park a marker here says the session is in began, where one stands. */
	readonly markedAt: () => string | undefined;
	/** The folder it landed in, as `pi-carry where` answers. */
	readonly cwd: string;
	/** Its log as placed here, where one is found. */
	readonly log: string | undefined;
	/**
	 * Lays its cache carry (parked-warm.ts's `layWarm`), told whether
	 * its node says the machine it left was made by the machine that
	 * made this one.
	 */
	readonly warm: (parked: ParkedCame, madeAlike: boolean) => WarmLaid;
	/** Why a wake of it here would not come back as itself (parked-wake.ts). */
	readonly wakeStrays: (log: string) => string | undefined;
	/** Its last presence as `log` keeps it, made this machine's. */
	readonly presence: (log: string) => SaidPresence | undefined;
	/** This machine's node, where it names a worker socket. */
	readonly node: NodeAsks | undefined;
	/** What a wake starts it with, given the flags it was started with. */
	readonly command: (flags: readonly string[]) => readonly string[];
	/** Writes its park's marker. */
	readonly mark: (marker: Parked) => void;
	/** Takes that marker away. */
	readonly unmark: () => void;
	/** Keeps the will a timed wake travelled with; whether it was kept. */
	readonly keepWill: (will: Will) => boolean;
	/** Lets that will go. */
	readonly dropWill: () => void;
	/** The wake its marker names, as a parking session names its own. */
	readonly wake: string;
	/** This process. */
	readonly pid: number;
	readonly clock: {
		now(): number;
		sleep(ms: number): Promise<void>;
	};
}

/** How a parked landing ended. */
export type Landed =
	| {
			readonly parked: true;
			/** The instant its hold is parked until, where a timed wake travelled. */
			readonly until?: string;
			/** Whether a cache carry was laid, and how many warms beside it. */
			readonly carry: boolean;
			/**
			 * Why the carry its park kept wasn't laid, where nothing here
			 * would warm it: its next wake past its cache's life is cold.
			 */
			readonly warm?: Unwarmed;
			readonly warms: number;
	  }
	| {
			readonly parked: false;
			readonly step: LandingStep;
			readonly why: string;
			/** What was laid for a park and couldn't be taken back, where any. */
			readonly left?: readonly string[];
	  };

const refused = (
	step: LandingStep,
	why: string,
	left: readonly string[] = [],
): Landed => ({
	parked: false,
	step,
	why,
	...(left.length === 0 ? {} : { left }),
});

/**
 * Whether `command`, the words a hold was started with, are the
 * arrival of `landing`'s session, as a node's start of a parked
 * arrival gives them: a shell's one line that runs pi-carry's arrive,
 * the name that line runs under, then its hypha, the machine it left
 * and the session, in that order. Who carried it and why follow those
 * where a node says them, and are never read: they are any words at
 * all, so a check that read the last three would take another's
 * arrival, carried «by» this hypha «for» this session, as this one's.
 */
function arrivesThis(
	command: readonly string[],
	landing: Pick<ParkedLanding, "quest" | "from" | "session">,
): boolean {
	const line = command.findIndex((word) => word.includes("pi-carry arrive"));
	return (
		line >= 0 &&
		command[line + 2] === landing.quest &&
		command[line + 3] === landing.from &&
		command[line + 4] === landing.session
	);
}

/** Lays the cache carry, looking again for a file that hasn't landed whole. */
async function warmLaid(
	landing: ParkedLanding,
	parked: ParkedCame,
	madeAlike: boolean,
): Promise<Exclude<WarmLaid, { kind: "lacking" }>> {
	const began = landing.clock.now();
	for (;;) {
		const laid = landing.warm(parked, madeAlike);
		if (laid.kind !== "lacking") return laid;
		if (landing.clock.now() - began >= WARM_AWAITED_MS) {
			return {
				kind: "refused",
				why: `${laid.file}, which its done file names beside it, hadn't landed whole after ${WARM_AWAITED_MS / 1000} s`,
			};
		}
		await landing.clock.sleep(WARM_LOOKS_EVERY_MS);
	}
}

/** How far a landing has come: the step it is at, and what it laid for a park. */
interface Progress {
	step: LandingStep;
	/** Its presence is said, on a connection still held. */
	present: boolean;
	named: boolean;
	/** The naming stays: its node never said whether the hold is parked. */
	staysNamed: boolean;
	marker: boolean;
	/** The will its timed wake travelled with is kept, or half kept. */
	will: boolean;
}

/** Takes back what was laid for a park, answering what couldn't be. */
async function takenBack(
	landing: ParkedLanding,
	laid: Progress,
): Promise<string[]> {
	const left: string[] = [];
	if (laid.will) {
		try {
			landing.dropWill();
		} catch (error) {
			left.push(`its timed wake's will: ${messageOf(error)}`);
		}
	}
	if (laid.marker) {
		try {
			landing.unmark();
		} catch (error) {
			left.push(`its park's marker: ${messageOf(error)}`);
		}
	}
	const { node } = landing;
	if (node === undefined) return left;
	if (laid.named && !laid.staysNamed) {
		const unnamed = await node
			.unname()
			.catch(
				(error: unknown) => ({ ok: false, why: messageOf(error) }) as const,
			);
		if (!unnamed.ok)
			left.push(`what a wake starts its hold with: ${unnamed.why}`);
	}
	if (laid.present) node.absent();
	return left;
}

/**
 * Lands `landing`'s session parked, a step at a time, answering that
 * it is parked, for the caller to exit as a park does, or the step
 * that was refused and why, for the caller to start its pi. Whatever
 * a step throws is that step's refusal, with what was laid for a park
 * taken back as for any.
 */
export async function landParked(landing: ParkedLanding): Promise<Landed> {
	const laid: Progress = {
		step: "said",
		present: false,
		named: false,
		staysNamed: false,
		marker: false,
		will: false,
	};
	let landed: Landed;
	try {
		landed = await stepped(landing, laid);
	} catch (error) {
		landed = refused(laid.step, messageOf(error));
	}
	if (landed.parked) return landed;
	const left = await takenBack(landing, laid);
	return left.length === 0 ? landed : { ...landed, left };
}

/** The steps of {@link landParked}, `laid` saying how far they came. */
async function stepped(
	landing: ParkedLanding,
	laid: Progress,
): Promise<Landed> {
	const said = parkedSaidIn(landing.done);
	if (said.lands === "awake") {
		return refused("said", "Its done file doesn't say it left at rest.");
	}
	if (said.lands === "unread") return refused("said", said.why);
	const { parked } = said;
	laid.step = "record";
	if (!landing.recordedWhole()) {
		return refused(
			"record",
			"This arrival's record doesn't say it came whole.",
		);
	}
	if (landing.copyHere) {
		return refused(
			"copy",
			"A copy of the session here may answer its address.",
		);
	}
	laid.step = "moment";
	if (Date.parse(parked.parkedAt) > landing.clock.now()) {
		return refused(
			"moment",
			`The moment its park is said to have begun at, ${parked.parkedAt}, is after this machine's clock now.`,
		);
	}
	laid.step = "again";
	if (landing.markedAt() === parked.parkedAt) {
		return refused(
			"again",
			"This park is marked here already, so its arrival started again is its wake.",
		);
	}
	laid.step = "warm";
	const { node } = landing;
	const held = await node?.held();
	const madeAlike = held?.ok === true && held.madeAlike === true;
	const warm = await warmLaid(landing, parked, madeAlike);
	if (warm.kind !== "laid") {
		return refused("warm", `Its cache carry wasn't laid: ${warm.why}.`);
	}
	const { wakesAt } = parked;
	if (wakesAt !== undefined && Date.parse(wakesAt) <= landing.clock.now()) {
		return refused(
			"time",
			`The instant its timed wake fell at, ${wakesAt}, has come, so it wakes at once.`,
		);
	}
	const { log } = landing;
	if (log === undefined) {
		return refused("log", "Its log wasn't found where it was placed.");
	}
	laid.step = "wake";
	const strays = landing.wakeStrays(log);
	if (strays !== undefined) {
		return refused(
			"wake",
			`A wake of it here would not come back as itself: ${strays}.`,
		);
	}
	laid.step = "hold";
	if (node === undefined || held === undefined) {
		return refused(
			"hold",
			"This machine names no worker socket, so no node here keeps its hold.",
		);
	}
	if (!held.ok) {
		return refused(
			"hold",
			`Its node didn't say what the hold this runs in was started with: ${held.why}.`,
		);
	}
	const anothers =
		held.ownSession !== undefined && held.ownSession !== landing.session;
	if (anothers || !arrivesThis(held.command, landing)) {
		return refused(
			"hold",
			"The hold this runs in wasn't started as this session's arrival, so parking it would park another's.",
		);
	}
	laid.step = "presence";
	const presence = landing.presence(log);
	if (presence === undefined) {
		return refused(
			"presence",
			`Its log keeps no presence it last said on ${landing.from}.`,
		);
	}
	const addresses = addressesIn(presence.addresses);
	if (addresses === undefined) {
		return refused(
			"presence",
			`The presence its log keeps names no address it answers to on ${landing.from}.`,
		);
	}
	const { will } = parked;
	if (will !== undefined && !addresses.includes(will.cell)) {
		return refused(
			"presence",
			"The will its timed wake travelled with is signed by an address the presence its log keeps doesn't name.",
		);
	}
	const present = await node.present(presence);
	if (!present.ok) {
		return refused(
			"presence",
			`Its node refused its presence: ${present.why}.`,
		);
	}
	laid.present = true;
	laid.step = "named";
	const named = await node.name(landing.command(parked.flags));
	if (!named.ok) {
		return refused(
			"named",
			`Its node wouldn't name what a wake starts it with: ${named.why}.`,
		);
	}
	laid.named = true;
	laid.step = "marker";
	laid.marker = true;
	try {
		landing.mark({
			session: landing.session,
			sessionFile: log,
			cwd: landing.cwd,
			addresses,
			...(presence.paused === true ? { paused: true } : {}),
			quest: landing.quest,
			parkedAt: parked.parkedAt,
			...(parked.afterMs === undefined ? {} : { afterMs: parked.afterMs }),
			pid: landing.pid,
			wake: landing.wake,
			...(parked.goesOn === true ? { goesOn: true } : {}),
		});
	} catch (error) {
		throw new Error(
			`Its park's marker couldn't be written: ${messageOf(error)}.`,
		);
	}
	if (will !== undefined && wakesAt !== undefined) {
		laid.will = true;
		const { session } = landing;
		const kept = { session, ...will, wakes_at: wakesAt };
		if (!landing.keepWill(kept)) {
			return refused(
				"marker",
				"The will its timed wake travelled with couldn't be kept, so nothing here would say why its node woke it.",
			);
		}
	}
	laid.step = "park";
	const marked = await node.park(wakesAt);
	if (!marked.ok && marked.unanswered === true) {
		laid.staysNamed = true;
		return refused(
			"park",
			`Its node never said whether it marked its hold parked (${marked.why}), so what a wake starts that hold with stays named: the session itself.`,
		);
	}
	if (!marked.ok) {
		return refused(
			"park",
			`Its node didn't mark its hold parked: ${marked.why}.`,
		);
	}
	return {
		parked: true,
		...(wakesAt === undefined ? {} : { until: wakesAt }),
		carry: warm.carry,
		...(warm.unwarmed === undefined ? {} : { warm: warm.unwarmed }),
		warms: warm.warms,
	};
}
