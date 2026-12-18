/**
 * An approval panel nobody answers is taken back.
 *
 * A panel waits for a person, and a session waits for its panel. On
 * 3 December a guard's panel on a room, where nobody sits, held its
 * session for 90 minutes: its peers' questions waited on it, and so did
 * the work it had promised (PUR3W9 bd983db9). Away mode holds a call
 * rather than ask, but only where somebody said they were leaving, and a
 * person who walks off mid-run has said nothing.
 *
 * So a panel that stands for {@link TAKEN_BACK_AFTER_MS} with nobody
 * seen comes off the screen, and so does one standing when its session
 * goes away. The call is refused with a reason that says why and to
 * carry on, as a call held for an absence is. Nothing is approved by
 * it: a panel taken back answers as Escape does, and the call made again
 * asks again (85PKB2 000f47a8).
 *
 * The time is counted for the person, not for the panel:
 *
 * - It starts when the panel has the screen. One that waits behind
 *   another hasn't been seen, so its wait there counts for nothing.
 * - Anything that shows the person is here starts it again: a key
 *   pressed in the panel; on a terminal a key, a click, a scroll or the
 *   window gaining focus, since somebody reading a panel presses
 *   nothing; a line they say to the session; and their return from an
 *   absence, wherever they said it.
 * - Once a panel has gone unanswered, the session takes it that nobody
 *   is there until one of those is seen. Until then a call that would
 *   ask is refused at once, panels waiting their turn included, so a
 *   session nobody is at waits ten minutes once and not once for every
 *   call. A session that neither watches its window nor listens for a
 *   line could never see them, so there each call asks.
 * - What the panel began is kept in the session's file (kept-rows.ts)
 *   until they are seen, so a start of the session in another process
 *   refuses as the one before it did and says its mark again as the
 *   mark it was ({@link takeUpUnanswered}). On 18 December a session
 *   laid on a new install came back knowing none of it, and its row
 *   left the person's list with no act of theirs.
 * - The mark says the session wants them, so it comes down as a run
 *   ends that leaves no ask of theirs standing
 *   ({@link restUnanswered}): that day one stood for an hour after
 *   its session said it needed nothing of them. What the panel began
 *   stays, so the next call that would ask is refused at once, and
 *   that refusal says the mark again.
 *
 * `PI_TAKE_BACK=off` turns the ten minutes off, so a panel waits for as
 * long as it takes, as every panel did before; one standing when its
 * session goes away is taken back all the same.
 *
 * The ask tool parks its questions the same way (ask-workflow's
 * parking.ts); an approval nobody answered goes on no list, since it
 * leaves nothing to pick.
 *
 * A panel is its call's: it comes down the second the call that asked
 * is stopped, as a job stopped stops its script, and its session may
 * take it back itself ({@link takeBackStanding}). On 17 December one
 * stood, and its row on the person's list with it, for 149 seconds
 * after its script was stopped, until the process ended, and the away
 * tool's withdraw said nothing was held. A call with no signal of its
 * own (lib/core/exec/call-signal.ts) has nothing to follow, and its
 * panel stands as before.
 *
 * And a panel is its person's to clear from their list, giving no yes
 * and no no (lib/ui/panel/panel-cleared.ts): it comes down as one
 * taken back does, and the call is refused in words that say they
 * cleared it. A clearing never grants.
 *
 * One act is one ask: a guard's act asked again while its first
 * asking stands is refused at once and shows no panel
 * (asked-already.ts). A panel standing is told to the call that
 * asked, where that call may move to the background, so its job says
 * what it waits on (lib/core/exec/call-asks.ts).
 */

import { callAsks } from "../core/exec/call-signal.ts";
import { callSignal, onCallEnded } from "../core/exec/index.ts";
import { sessionEnv, sessionSlot } from "../core/session/index.ts";
import {
	heldCalls,
	isAway,
	linesHeard,
	onAwayChange,
	onTyping,
	saidHereAt,
} from "../internal/away/state.ts";
import { takeFirstStood } from "../internal/session/stood-before.ts";
import {
	sessionWants,
	type WantKind,
	type Wants,
} from "../internal/session/wants.ts";
import { keysWatched, lastSeenAt } from "../ui/dock.ts";
import { OUTCOME_GLYPH } from "../ui/outcome-glyphs.ts";
import {
	type StandingAsk,
	type Stood,
	stand,
	stood,
} from "../ui/panel/panel-standing.ts";
import type { PromptCloser } from "../ui/types.ts";
import { actOf, askedAlready, refusedAsAsked } from "./asked-already.ts";
import { readKeptUnanswered, writeKeptUnanswered } from "./kept-rows.ts";
import { keptToWindow } from "./policy.ts";
import { reportGuard } from "./report.ts";

/** How long an approval panel stands with nobody seen before it is taken back. */
export const TAKEN_BACK_AFTER_MS = 10 * 60 * 1000;

/** What asking came to: the panel's answer, or why the call is refused. */
export type Asked<T> = { readonly answer: T } | { readonly takenBack: string };

/**
 * Shows an approval panel through `show`, which gives it the closer it
 * is handed, and answers what it came to.
 */
export type AskInTime = <T>(
	show: (closer: PromptCloser) => Promise<T>,
) => Promise<Asked<T>>;

/** The approval a panel asks for. */
export interface Asking {
	/** The guard that asks; a gate that names none reports nothing. */
	readonly guard?: string;
	readonly title: string;
	/** What the panel shows, as markdown, made only when it is said. */
	readonly body?: () => string;
	/**
	 * The refusal for a call held because the session went away, which
	 * also keeps it for the person's return; nothing while they are here.
	 */
	readonly heldAway: () => string | undefined;
}

/**
 * Why a call's panel isn't answered: it stood unanswered, the session
 * went away while it stood, the session was away already, nobody has
 * been here since another went unanswered, the call that asked was
 * stopped, its session took it back, or its person cleared it.
 */
type Cause =
	| "unanswered"
	| "away"
	| "gone"
	| "nobody"
	| "stopped"
	| "withdrawn"
	| "cleared";

/** What the panel's record says of each. */
const VERDICT: Record<Cause, string> = {
	unanswered: "taken back, unanswered for ten minutes",
	away: "taken back, the person away",
	gone: "not shown, the person away",
	nobody: "taken back, nobody here since the last went unanswered",
	stopped: "taken back, its call stopped",
	withdrawn: "taken back by its session",
	cleared: "cleared by the person, no yes and no no",
};

/** What the guard's report adds to the title for each, where anything. */
const REPORTED: Record<Cause, string> = {
	unanswered: "",
	away: ", the person away",
	gone: ", not shown: the person away",
	nobody: ", not shown: nobody here since the last went unanswered",
	stopped: ", its call stopped",
	withdrawn: ", taken back by its session",
	cleared: ", cleared by the person",
};

/** What the model is told happened, for each. */
const HAPPENED: Record<Cause, string> = {
	unanswered:
		"asked the person, and nobody answered its panel in ten minutes, so it was taken back",
	away: "asked the person, and they went away while its panel stood, so it was taken back",
	gone: "didn't ask: the person is away, and it keeps nothing for their return",
	nobody:
		"didn't ask: a panel here went unanswered for ten minutes, and the person hasn't been seen here since",
	stopped:
		"asked the person, and the call was stopped while its panel stood, so it was taken back",
	withdrawn:
		"asked the person, and this session took it back while its panel stood",
	cleared:
		"asked the person, and its panel was cleared by the person: no yes and no no, which grants nothing, so the call is refused",
};

export type { StandingAsk };

/** Each approval panel standing in this session, in the order asked. */
export function standingAsks(): readonly StandingAsk[] {
	return stood().map((one) => one.ask);
}

/**
 * Take back the panel standing in this session that `named` names,
 * as its session does once it no longer wants the yes: by its title,
 * whole, the case of its letters aside, or by its place among those
 * standing, from 1. The panel comes down and its want with it, so
 * its row leaves the person's list, and the call that asked is
 * refused, never approved. Answers the panel taken back, or nothing
 * where none goes by that.
 */
export function takeBackStanding(
	named: number | string,
): StandingAsk | undefined {
	const all = stood();
	const title =
		typeof named === "string" ? titleSaid(named).toLowerCase() : undefined;
	const at =
		title === undefined
			? Number(named) - 1
			: all.findIndex(
					(one) => titleSaid(one.ask.title).toLowerCase() === title,
				);
	const one = all[at];
	return one?.takeBack() ? one.ask : undefined;
}

/** What a session knows of whether anybody answers its panels. */
interface Quiet {
	/** When a panel here last went unanswered. */
	since?: number;
	/**
	 * Lowers the want that marks the session while calls are refused
	 * for a panel left unanswered. The panel's own want ends with the
	 * panel, and a person at work in another window would lose the one
	 * mark that this session needs them just as it starts refusing.
	 * None where a run's end that asked nothing brought it down
	 * ({@link restUnanswered}): a run that still wants the call asks
	 * for it as it ends, and that ask is its row.
	 */
	lower?: () => void;
	/**
	 * The start that want was said under, as an ISO time, where its
	 * wants could say: kept so the mark is said again as the mark it
	 * was, by a start in another process.
	 */
	began?: string;
	/**
	 * Stops hearing the person's lines and returns, which are heard
	 * from when the mark is first said until they are seen.
	 */
	unhear?: () => void;
	/** The session whose file keeps this, once a start of it has said. */
	session?: string;
}

function quiet(): Quiet {
	return sessionSlot<Quiet>("pi:approval-unanswered", undefined, () => ({}));
}

/**
 * Forgets that a panel went unanswered here, for tests: file and
 * all, or with `ended` only what this process holds, the session's
 * file left as it lies, as a process that ends leaves it.
 */
export function resetUnanswered(ended = false): void {
	const known = quiet();
	if (ended) known.session = undefined;
	forget(known);
	known.session = undefined;
	stood().length = 0;
}

/**
 * Forgets that a panel went unanswered, lowers the want that said
 * so and takes it out of the session's file.
 */
function forget(known: Quiet): void {
	const kept = known.since !== undefined;
	known.since = undefined;
	known.began = undefined;
	known.lower?.();
	known.lower = undefined;
	known.unhear?.();
	known.unhear = undefined;
	if (kept) keep(known);
}

/**
 * Writes what `known` holds to its session's file, or takes it out
 * where nothing stands. A session no start has named keeps it in
 * its process alone, as every session did.
 */
function keep(known: Quiet): void {
	const { session, since, began } = known;
	if (session === undefined) return;
	// A mark said and standing no longer came down at a run's end.
	const down = began !== undefined && known.lower === undefined;
	const holds =
		since === undefined
			? undefined
			: {
					since,
					...(began === undefined ? {} : { began }),
					...(down ? { lowered: true as const } : {}),
				};
	writeKeptUnanswered(session, holds);
}

/** What the launcher says of a session whose panel went unanswered. */
const UNANSWERED_WANT =
	"A panel here went unanswered, so calls that need a yes are refused until you are seen here";

/** What the mark says of itself beside its line: that it asks nothing new. */
const WENT_UNANSWERED = { unanswered: true } as const;

/**
 * Says the mark on `wants` and answers what lowers it. Beneath what
 * stands, so a look's choices stay answerable; a look that only
 * shows something waits beneath the mark. Said as the panel's ask
 * gone unanswered, which asks nothing new, so nothing rings for it
 * a second time; wants from before that word say it as any approval.
 * One said before is said under the start it had, where no approval
 * stands to say it under: a reader that knows a want by its kind
 * and its start then reads the want it knew.
 */
function sayMark(known: Quiet, wants: Wants): () => void {
	const { began } = known;
	const lower =
		began !== undefined && wants.stands?.("approval") === false
			? wants.raise(
					"approval",
					UNANSWERED_WANT,
					new Date(began),
					undefined,
					undefined,
					false,
					false,
					WENT_UNANSWERED,
				)
			: (wants.raiseBeneath?.("approval", UNANSWERED_WANT, WENT_UNANSWERED) ??
				wants.raise("approval", UNANSWERED_WANT));
	known.began ??= wants.namedAs?.(lower)?.since;
	return lower;
}

/**
 * Hears the person's lines and their returns for `known`, and
 * answers what stops it: a line typed here, or a return said in
 * another window with no key or line here, is the person seen, and
 * neither waits for a call.
 */
function hearReturn(known: Quiet): () => void {
	const unlistenTyping = onTyping(() => {
		if (known.since !== undefined) nobodySince(known);
	});
	const unlistenReturn = onAwayChange((now) => {
		if (now.since === undefined && known.since !== undefined)
			nobodySince(known);
	});
	return () => {
		unlistenTyping();
		unlistenReturn();
	};
}

/**
 * Takes up, at a start of `session`, what a panel left unanswered
 * began there, and has its file keep it from now on. A process that
 * holds it, as after a reload, says nothing again. One that holds
 * none reads the session's file: what it finds refuses calls as the
 * process that wrote it did, until the person is seen, and where its
 * mark stood the mark is said again as it was; one a run's end had
 * brought down is said at the first call refused. A start that could
 * never see them forgets it, as a call there does, so it is taken
 * up once the window is watched or their lines are heard, where
 * they are. So does a start with the ten minutes off, which refuses
 * no call for it.
 */
export function takeUpUnanswered(session: string): void {
	const known = quiet();
	const was = known.session;
	known.session = session;
	if (known.since !== undefined) {
		if (was === session) return;
		// The process carries on as another session: its file follows.
		if (was !== undefined) writeKeptUnanswered(was, undefined);
		keep(known);
		return;
	}
	const kept = readKeptUnanswered(session);
	if (kept === undefined) return;
	// With the ten minutes off no call is refused, so none is marked.
	if (waitsForGood()) {
		writeKeptUnanswered(session, undefined);
		return;
	}
	known.since = kept.since;
	known.began = kept.began;
	if (!nobodySince(known)) return;
	known.unhear = hearReturn(known);
	// One whose start nothing kept can't be said as the mark it was.
	if (kept.began === undefined || kept.lowered === true) return;
	known.lower = sayMark(known, sessionWants());
}

/** The kinds of want that are an ask of the person whatever they say. */
const ASKS: readonly WantKind[] = ["question", "blocked", "secret-ask"];

/**
 * Brings the mark down as a run of the session ends that leaves no
 * ask of the person standing: no reply's ask, no blocked end, no
 * secret ask sent home, no call held for their return and no ask
 * over the mark, as a row held for their word is. The mark says the
 * session wants them, and a session that asks nothing wants nobody:
 * its row would stand on their list with nothing to do for it. What
 * the panel began stays, so nobody is taken to be here until they
 * are seen, and the first call refused for that says the mark
 * again. Called once whatever judges a run's end has said what the
 * run asks (away-workflow), since a want said after would be missed.
 */
export function restUnanswered(): void {
	const known = quiet();
	const { lower } = known;
	if (known.since === undefined || lower === undefined) return;
	const wants = sessionWants();
	if (ASKS.some((kind) => wants.stands?.(kind) !== false)) return;
	if (heldCalls().length > 0) return;
	// Said now, it has no ask over it; wants that can't say are left.
	if (wants.saidNow?.(lower) !== true) return;
	lower();
	known.lower = undefined;
	keep(known);
}

/**
 * Says the mark again as a call is refused for nobody here, where a
 * run's end brought it down or a start found it down: the session
 * wants the person again.
 */
function markRefusing(known: Quiet, wants: Wants): void {
	if (known.since === undefined || known.lower !== undefined) return;
	known.lower = sayMark(known, wants);
	known.unhear ??= hearReturn(known);
	keep(known);
}

/**
 * Ends what a panel left unanswered began, once the person has been
 * seen: whatever sees them says so here, so the want that marks the
 * session comes down when they are back and not at its next call.
 */
export function settleUnanswered(): void {
	const known = quiet();
	if (known.since !== undefined) nobodySince(known);
}

/** Whether `PI_TAKE_BACK=off` has panels wait for as long as it takes. */
function waitsForGood(): boolean {
	return sessionEnv().get("PI_TAKE_BACK") === "off";
}

/**
 * When the person last showed they were here, or undefined for never:
 * in the window, by a line they said, or by ending an absence. A time
 * ahead of now, as a clock set back leaves it, is none: it would say
 * somebody is here for as long as the clock was moved.
 */
function lastHere(): number | undefined {
	const now = Date.now();
	const said = saidHereAt();
	let latest: number | undefined;
	for (const at of [lastSeenAt(), said && Date.parse(said)]) {
		if (typeof at !== "number" || at > now) continue;
		if (latest === undefined || at > latest) latest = at;
	}
	return latest;
}

/**
 * Whether a panel here went unanswered and the person hasn't been seen
 * since. Seeing them forgets it, and so does a clock set back past it,
 * which would otherwise refuse somebody plainly here until it caught
 * up: the cost of forgetting is one more panel shown. So does a
 * session where nothing watches the window or listens for a line: the
 * person could never be seen there, and its calls would be refused for
 * good, so each asks and waits its own ten minutes.
 */
function nobodySince(known: Quiet): boolean {
	if (known.since === undefined) return false;
	const here = lastHere();
	const seen = here !== undefined && here >= known.since;
	const told = keysWatched() || linesHeard();
	if (told && known.since <= Date.now() && !seen) return true;
	forget(known);
	return false;
}

/**
 * An asker for `asking`: its panel is taken back once it has stood ten
 * minutes with nobody seen, or its session goes away, and the call is
 * then refused, never approved.
 */
export function askInTime(asking: Asking): AskInTime {
	return async (show) => {
		const known = quiet();
		// Read here, since the timer runs with no conversation around it.
		const wants = sessionWants();
		const told = keysWatched() || linesHeard();
		const timed = !waitsForGood();
		if (isAway()) return { takenBack: refusalFor(asking, "gone") };
		if (timed && nobodySince(known)) {
			markRefusing(known, wants);
			return { takenBack: refusalFor(asking, "nobody") };
		}
		// The call this panel is asked for, where it has a signal of its
		// own: one stopped already asks nobody.
		const call = callSignal();
		if (call?.aborted) return { takenBack: refusalFor(asking, "stopped") };
		// Read here, as the wants are: what takes it back may run later.
		const standing = stood();
		const act = actOf(asking);
		const first = askedAlready(standing, act);
		const under = callAsks();
		if (first) {
			const said = titleSaid(asking.title);
			return { takenBack: refusedAsAsked(asking, said, first, under) };
		}
		const closing = new AbortController();
		const taken: { cause?: Cause } = {};
		let settled = false;
		// When the panel had the screen, for the entry of its taking back.
		let since: number | undefined;
		const takeBack = (cause: Cause): boolean => {
			if (settled || taken.cause !== undefined) return false;
			taken.cause = cause;
			leave();
			closing.abort();
			return true;
		};
		const callStopped = (): void => void takeBack("stopped");
		call?.addEventListener("abort", callStopped, { once: true });
		// A call that ends with its panel standing, as a script ended at
		// its limit does, fires no signal and leaves nobody to answer.
		const unhearEnd = onCallEnded(callStopped);
		// Where a cut left this act standing, it is the ask it was.
		const before = takeFirstStood(act);
		const self: Stood = {
			ask: {
				title: asking.title,
				...(asking.guard !== undefined ? { guard: asking.guard } : {}),
				since: Date.now(),
			},
			takeBack: () => takeBack("withdrawn"),
			...(act !== undefined ? { act } : {}),
			...(before !== undefined ? { first: before } : {}),
			...(under ? { under } : {}),
		};
		// It stands no longer, whatever took it down.
		const leave = stand(standing, self);
		let timer: ReturnType<typeof setTimeout> | undefined;
		const waitFor = (ms: number): void => {
			clearTimeout(timer);
			// A panel that has answered or been taken back waits for nobody.
			if (!timed || settled || taken.cause !== undefined) return;
			timer = setTimeout(due, ms);
			timer.unref?.();
		};
		const due = (): void => {
			if (settled || taken.cause !== undefined) return;
			// Somebody seen beside the panel is the person too.
			const here = seenFromTimer();
			const left =
				here === undefined ? 0 : here + TAKEN_BACK_AFTER_MS - Date.now();
			if (left > 0) {
				waitFor(left);
				return;
			}
			known.since = Date.now();
			// Where nobody could be seen the next call asks, so nothing is marked.
			if (told && known.lower === undefined) {
				known.lower = sayMark(known, wants);
				// Heard from here on, and no longer only while the panel stands.
				if (known.unhear === undefined) {
					known.unhear = settleOnReturn;
					settleOnReturn = undefined;
				}
			}
			// Kept only where it refuses: a start that could see them would
			// else refuse for a session whose every call asked.
			if (told) keep(known);
			takeBack("unanswered");
		};
		const stopListening = onAwayChange((now) => {
			if (now.since !== undefined) takeBack("away");
		});
		// Heard from here, in the call, since the timer that says the mark
		// runs with no conversation around it.
		let settleOnReturn: (() => void) | undefined = hearReturn(known);
		try {
			const answer = await show({
				signal: closing.signal,
				// Listed above and followed here, where the cause is known.
				listed: true,
				...(asking.guard !== undefined ? { guard: asking.guard } : {}),
				...(keptToWindow(asking.guard ?? "") ? { atWindow: true } : {}),
				...(before !== undefined
					? { firstSince: new Date(before).toISOString() }
					: {}),
				get verdict() {
					return `${OUTCOME_GLYPH.cancelled} ${VERDICT[taken.cause ?? "unanswered"]}`;
				},
				shown: () => {
					since ??= Date.now();
					if (timed && nobodySince(known)) takeBack("nobody");
					else waitFor(TAKEN_BACK_AFTER_MS);
				},
				touched: () => waitFor(TAKEN_BACK_AFTER_MS),
				cleared: () => takeBack("cleared"),
			});
			// An answer that crossed the taking back is not taken: nobody
			// saw which came first, and a refusal can be asked again.
			if (taken.cause === undefined) return { answer };
		} finally {
			settled = true;
			clearTimeout(timer);
			stopListening();
			settleOnReturn?.();
			call?.removeEventListener("abort", callStopped);
			unhearEnd?.();
			leave();
		}
		if (taken.cause === "nobody") markRefusing(known, wants);
		return { takenBack: refusalFor(asking, taken.cause, since) };
	};
}

/**
 * {@link lastHere} for a timer, which a host may run with no
 * conversation around it: what can't be read there is nobody seen, so
 * the panel comes down rather than the timer throwing where nothing
 * catches it.
 */
function seenFromTimer(): number | undefined {
	try {
		return lastHere();
	} catch {
		return undefined;
	}
}

/**
 * Why the call is refused, with the one report that it was: a
 * guard's is drawn as it was, and that of a gate naming no guard,
 * which was never drawn, is kept to be counted. `since` is when its
 * panel had the screen, where it had: the report then says how long
 * it stood, the road it came down by and that its guard keeps it to
 * its window, where it does, since the panel leaves this
 * entry to its asker (lib/ui/panel/panel-answered.ts).
 */
function refusalFor(asking: Asking, cause: Cause, since?: number): string {
	if (cause === "away" || cause === "gone") {
		const held = asking.heldAway();
		if (held !== undefined) return held;
	}
	const markdown = asking.guard !== undefined ? asking.body?.() : undefined;
	// One the person cleared came down by its asker's closer, as its
	// clock's does: a road from their list would say they answered it.
	const road = cause === "stopped" ? "stop" : "closer";
	const atWindow = keptToWindow(asking.guard ?? "");
	const kept = atWindow ? { atWindow: true as const } : {};
	reportGuard({
		guard: asking.guard ?? "",
		kind: "unanswered",
		title: `${asking.title}${REPORTED[cause]}`,
		...(markdown ? { body: markdown } : {}),
		...(asking.guard === undefined ? { counted: true as const } : {}),
		...(since !== undefined
			? { answered: { road, waitedMs: Date.now() - since, ...kept } as const }
			: {}),
	});
	return takenBackReason(asking, cause);
}

/**
 * When a call refused for each may be made again, where that is not
 * once the person has been seen: the person was never missing where
 * the call was stopped or its session took the panel back, and one
 * they cleared is asked again only as another ask.
 */
const AGAIN: Partial<Record<Cause, string>> = {
	gone: "When the person is back, make the call again if it is still wanted and they will be asked.",
	stopped: "If it is still wanted, make the call again and they will be asked.",
	withdrawn:
		"If it is still wanted, make the call again and they will be asked.",
	cleared: "Make the call again only if what it asks changes.",
};

/** The longest a gate's title is said at in a refusal. */
const TITLE_CHARS = 120;

/**
 * A gate's title as a refusal says it: on one line and cut to
 * {@link TITLE_CHARS}, since a title can carry words a stranger wrote, an event's
 * name or a channel's, and the refusal is the harness speaking.
 */
export function titleSaid(title: string): string {
	const line = title.replace(/\s+/g, " ").trim();
	return line.length <= TITLE_CHARS
		? line
		: `${line.slice(0, TITLE_CHARS - 1).trimEnd()}\u2026`;
}

/**
 * What the model is told when its call's panel was taken back, on a
 * room as at a desk. Where a gate names no guard, or nobody could be
 * seen, nothing is kept and no want stands, at either.
 */
function takenBackReason(asking: Asking, cause: Cause): string {
	const asker =
		asking.guard === undefined ? "its gate" : `the ${asking.guard} guard`;
	return [
		`Not done (${titleSaid(asking.title)}): ${asker} ${HAPPENED[cause]}. Nothing was sent.`,
		"Carry on with work that does not depend on it, and do not try another way round the gate.",
		AGAIN[cause] ??
			"Do not make the call again until the person shows they are here, as a line they type does; if it is still wanted then, make it again and they will be asked.",
	].join(" ");
}
