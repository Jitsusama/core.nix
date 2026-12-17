/**
 * A look said as a want, for a session on a machine whose look list no
 * launcher reads, such as a cloud room's. A look kept in the room's own
 * folder never reached the person (2 December), while a want crosses in
 * the session's presence to the launcher's Needs You, and the person's
 * pick comes back as a steer the session takes up. So such a session
 * raises each look it points at as an approval, which is always the
 * person's to answer however the session is orchestrated, offering the
 * look's choices, or one that says it was seen; its pick is told to the
 * session as a message, the want is lowered, and the look's own record
 * ends as he answered it ({@link endLooksThrough}), so no reader of
 * presences lists it on. Taking the look back lowers it too, and so
 * does a look that ends by any other road (looks-clock.ts).
 *
 * One want stands per kind (wants.ts), so a look that asks something,
 * raised while a gate's approval waits, says the newer of the two until
 * one is answered, then the other again. A look that asks nothing back
 * stands beneath the gate's approval instead, and is said once that is
 * answered: a launcher lists such a want among the person's looks and
 * its session as wanting nothing, so over the gate it hid the gate. It
 * stands beneath a mark or an owner's standing want as well, which ask
 * for him at the session itself, and its raiser is told it waits. A
 * look that takes the person's own words takes them here too. The
 * want's ask carries the look itself, what it opens and its title, so
 * a launcher can draw it as a look.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { sessionCell } from "../../lib/core/session/index.ts";
import { questsDir } from "../../lib/internal/paths.ts";
import {
	fenceReadRefusal,
	sessionFileRefusal,
} from "../../lib/internal/sandbox/session-file-fence.ts";
import { isSaidNoticeKind } from "../../lib/internal/session/notice-kind.ts";
import { TAKEN } from "../../lib/internal/session/took.ts";
import {
	type GivenAnswer,
	isLay,
	LOOK_PART_CHARS,
	lookFrom,
	SEEN,
	sessionWants,
	type WantChoice,
	type WantLook,
	type Wants,
} from "../../lib/internal/session/wants.ts";
import type { LookCopy } from "../../lib/mesh/looks/copy.ts";
import { type Look, looksIn } from "../../lib/mesh/looks/looks.ts";
import {
	askingBeside,
	countsLooksBeside,
	listAsking,
	listStanding,
	lookLeft,
	looksStoodAgain,
	type Raised,
	raisedOn,
} from "../../lib/mesh/looks/raised.ts";
import {
	CALL_AGAIN,
	outsideTargetRefusal,
	ownTerminal,
	type Sayer,
	targetCall,
} from "../../lib/mesh/looks/target.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import type { Keeping } from "./look-copy.ts";
import {
	type Carried,
	carriedBy,
	carriedParts,
	carriedSaid,
	copyOf,
} from "./tools/look-carried.ts";

/**
 * Whether a look also goes as a want: on a machine whose node serves its
 * sessions through a worker socket, as a cloud room's does, no launcher
 * reads its look list, so the look crosses in presence instead.
 */
export function looksCross(env: NodeJS.ProcessEnv = process.env): boolean {
	return workerSocket(env) !== undefined;
}

/**
 * What a look of `kind` at `target` is kept under when `sayer` says it.
 * Where looks cross, a terminal opens by its session's id alone, so the
 * sayer's own address is taken as its own session (ownTerminal). Where
 * a launcher reads the list, a terminal named by an address always was
 * kept under that name, and a later session on its quest takes it back
 * or says it again by the same name: it stays as it was named.
 */
export function targetSaid(kind: string, target: string, sayer: Sayer): string {
	return looksCross() ? ownTerminal(kind, target, sayer) : target;
}

/** What a look raised as a want names, as the launcher reads it back. */
interface Crossing {
	readonly kind: string;
	readonly target: string;
	readonly title: string;
	readonly thread?: string;
}

/**
 * Why a look raised here as a want would reach the person's launcher
 * only as words, or nothing when its look crosses: the launcher reads it
 * back by {@link lookFrom}, which drops one show_person would otherwise
 * keep, so the session is told rather than the look lost unsaid
 * (council 000001 on #2677, A). A terminal refused says the id of `own`,
 * the session saying it.
 */
export function crossingRefusal(
	look: Crossing,
	own?: string,
): string | undefined {
	const refused = outsideTargetRefusal(look.kind, look.target);
	if (refused) {
		// The door is in the words: a session is told its id nowhere else.
		const mine =
			look.kind === "terminal" && own
				? ` This session's own id is ${own}.`
				: "";
		return `${refused} A look from this machine reaches the person only so. ${targetCall(look.kind)}${mine}`;
	}
	const parts = {
		kind: look.kind,
		target: look.target,
		title: look.title,
		...(look.thread === undefined ? {} : { thread: look.thread }),
	};
	if (lookFrom(parts) !== undefined) return undefined;
	return `A look from this machine reaches the person only with its title, target and thread in plain characters, with no control or format marks (an emoji joined from several among them), each at most ${LOOK_PART_CHARS} characters. ${CALL_AGAIN} title, target and thread so written.`;
}

/** The customType of the message telling a session the person's pick. */
export const LOOK_PICKED = "mesh-look-picked";

/** What a look's want says opens with, before the look's title. */
export const LOOK_SAID = "Look: ";

/** The parts of a look said in the want's whole ask, before what opens. */
const LOOK_LINES = ["happened", "matters"] as const;

/** The session cell keeping how the live load tells the session a pick. */
const TELLER = "agentic-harness.mesh-look-teller";

/**
 * Tell the session's picks through `tell` from now on, as each load does
 * when its session starts: a want raised before a reload outlives the
 * load that raised it, whose pi no longer reaches the session, so a pick
 * told through it was lost (council 000014, A).
 */
export function tellLooksThrough(tell: (text: string) => void): void {
	sessionCell<(text: string) => void>(TELLER).set(tell);
}

/** How a load tells its session a pick: a message that starts a turn. */
export function pickTeller(
	pi: Pick<ExtensionAPI, "sendMessage">,
): (content: string) => void {
	return (content) =>
		pi.sendMessage(
			{ customType: LOOK_PICKED, content, display: true },
			{ triggerTurn: true, deliverAs: "followUp" },
		);
}

/** Forget how the live load tells picks. For tests. */
export function forgetLookTeller(): void {
	sessionCell(TELLER).clear();
}

/** The session cell keeping how the live load ends a look once picked. */
const ENDER = "agentic-harness.mesh-look-ender";

/** What ends a look's record: the look as its want raised it, and the pick. */
type LookEnder = (look: Look, given: GivenAnswer) => void;

/**
 * End each look a pick answers through `end` from now on, as each load
 * does when its session starts: the want was the person's only row for
 * the look, and once it is lowered the look's own record must say it
 * ended, or a reader of presences lists an answered look as waiting
 * (12 December). Kept as the teller is, so a want raised before a
 * reload ends its look through the load that lives.
 */
export function endLooksThrough(end: LookEnder): void {
	sessionCell<LookEnder>(ENDER).set(end);
}

/** Forget how the live load ends a picked look. For tests. */
export function forgetLookEnder(): void {
	sessionCell(ENDER).clear();
}

/**
 * Lower and forget every look on `wants` that `which` picks, telling
 * of each, and whether his answer is what lowers it.
 */
function lowerWhere(
	wants: Wants,
	which: (one: Raised) => boolean,
	answered = false,
): void {
	const all = raisedOn(wants);
	for (const one of all.filter(which)) {
		all.splice(all.indexOf(one), 1);
		one.lower();
		lookLeft(wants, one, answered);
	}
}

/** The choices a look offers as a want's, or the one saying it was seen. */
function choicesOf(look: Look): WantChoice[] {
	if (look.choices && look.choices.length > 0) {
		return look.choices.map((one) => ({
			value: one.label,
			label: one.label,
			...(one.follows ? { description: one.follows } : {}),
		}));
	}
	return [{ value: SEEN, label: look.act?.trim() || "Seen" }];
}

/**
 * What a look offers the person to answer with, as one string to
 * compare: its choices in their order, with what follows each, and
 * whether it takes their own words.
 */
function offerOf(look: Look): string {
	return JSON.stringify([choicesOf(look), look.wants?.words === true]);
}

/** The whole of what a look's want asks: what happened, why, what opens. */
function askedOf(look: Look): string {
	const said = LOOK_LINES.map((line) => look[line]?.trim() ?? "").filter(
		(line) => line !== "",
	);
	return [...said, `Open: ${look.target}`].join("\n");
}

/** What the session is told of the person's pick. */
export function pickedText(look: Look, given: GivenAnswer): string {
	if ("other" in given) {
		return `The person answered the look "${look.title}" (${look.target}) in their own words: ${given.other}`;
	}
	const picked = given.value;
	return picked === SEEN
		? `The person saw the look "${look.title}" (${look.target}) from the launcher.`
		: `The person picked "${picked}" on the look "${look.title}" (${look.target}).`;
}

/**
 * What the pointing agent reads of where a look stands: on the person's
 * list, or, where it was raised as a want that waits beneath another
 * (see {@link raiseLook}), kept behind that, which no launcher lists.
 */
export function whereSaid(title: string, listed: boolean): string {
	return listed
		? `On the person's look list: ${title}.`
		: `Kept for the person, behind what this session already asks of them: ${title}. It reaches their look list once that is answered or taken back, and they are not shown it until then.`;
}

/**
 * Keep `look`, laid by a run on a machine whose launcher reads the
 * look list, as one that asks on the session's wants where it does
 * (raised.ts), so a line the run ends on asking the same thing is
 * not a second row; and answer what its pointing agent reads.
 */
export function listedSaid(look: Look, wants: Wants = sessionWants()): string {
	listAsking(wants, look, Date.now());
	return whereSaid(look.title, true);
}

/**
 * Hold what the session's wants keep of a list its launcher reads to
 * `looks`, its own as that list holds them now (raised.ts): nothing
 * where looks cross, whose wants are each lowered by their own road.
 */
export function heldToList(
	looks: readonly Look[],
	wants: Wants = sessionWants(),
): void {
	if (!looksCross()) listStanding(wants, looks);
}

/**
 * Have a start hold its session's own `looks` that stand again:
 * raised as wants where looks cross ({@link raiseStanding}), and kept
 * as asking where a launcher reads the list.
 */
export function standAgain(
	looks: readonly Look[],
	tell: (text: string) => void,
	wants: Wants = sessionWants(),
): void {
	if (looksCross()) raiseStanding(looks, tell, wants);
	heldToList(looks, wants);
}

/**
 * Have the session's wants count, as a question of its own is said,
 * the looks in `dir` that ask and another session of its hypha laid,
 * by who `holding` says it is then.
 */
export function countBeside(
	dir: string,
	holding: () => { session: string; quest?: string },
	wants: Wants = sessionWants(),
): void {
	countsLooksBeside(wants, () => {
		const { session, quest } = holding();
		return askingBeside(looksIn(dir), session, quest).length;
	});
}

/**
 * Whether the session of `ctx` may read a file with its own read
 * tool, which is what lets a look carry that file's text: the text is
 * read in pi's own process, where a fenced session's commands and
 * file tools are not, and a look names any absolute path. A call with
 * no session to judge by reads nothing.
 */
export function readableBy(
	ctx: ExtensionContext | undefined,
): (path: string) => boolean {
	return (path) =>
		ctx !== undefined && sessionFileRefusal("read", path, ctx) === undefined;
}

/**
 * How the session of `ctx` keeps a look's whole file in a quest's
 * record under `root`: in `quest`, its own; only a file a fence would
 * let be read, whatever sandbox the session asked; and only where its
 * own write tool may write.
 */
export function keepingBy(
	ctx: ExtensionContext | undefined,
	root: string,
	quest: string | undefined,
): Keeping {
	return {
		root,
		quest,
		mayCopy: (path) =>
			ctx !== undefined && fenceReadRefusal(path, ctx) === undefined,
		mayWrite: (path) =>
			ctx !== undefined && sessionFileRefusal("write", path, ctx) === undefined,
	};
}

/**
 * Raise `look` for the session of `ctx`, on `quest` where it is on
 * one, telling it of a pick through `tell`, and answer what its
 * pointing agent reads. `kept` is told where the whole of its file
 * is kept, where it is.
 */
export function raisedBy(
	look: Look,
	tell: (text: string) => void,
	ctx: ExtensionContext | undefined,
	quest: string | undefined,
	kept?: (copy: LookCopy) => void,
): string {
	tellLooksThrough(tell);
	return raisedSaid(
		look,
		tell,
		readableBy(ctx),
		keepingBy(ctx, questsDir(), quest),
		undefined,
		kept,
	);
}

/**
 * Raise `look` as an approval on the session's wants, telling `tell` the
 * person's pick, which lowers it; a look raised again replaces the one
 * standing at the same thing, or on the same thread, as the look list
 * folds them. A file's text goes with its look only where `mayRead`
 * says the session may read that file, and a raise told nothing reads
 * nothing. Answers whether the want says it now: a look that asks
 * nothing back waits beneath whatever else the session asks of him,
 * and reaches no launcher until that is answered or lowered.
 */
export function raiseLook(
	look: Look,
	tell: (text: string) => void,
	wants: Wants = sessionWants(),
	mayRead: (path: string) => boolean = () => false,
	keeping: Keeping | undefined = undefined,
): boolean {
	return raised(look, tell, wants, carriedBy(look, mayRead, keeping)).listed;
}

/**
 * Raise `look` as {@link raiseLook} does, and answer what its
 * pointing agent reads: where it stands, and what of it the person
 * gets on another machine. Where the whole of its file is kept in a
 * quest's record, `kept` is told the place, for the look's own record.
 */
export function raisedSaid(
	look: Look,
	tell: (text: string) => void,
	mayRead: (path: string) => boolean,
	keeping: Keeping | undefined,
	wants: Wants = sessionWants(),
	kept: (copy: LookCopy) => void = () => undefined,
): string {
	const carried = carriedBy(look, mayRead, keeping);
	const { listed, covers } = raised(look, tell, wants, carried);
	const copy = copyOf(carried);
	if (copy !== undefined) kept(copy);
	return `${whereSaid(look.title, listed)}${coversSaid(covers)}${carriedSaid(look, carried)}`;
}

/**
 * What a look's pointing agent reads of the looks it now stands over.
 * A session's looks cross as one want, which says one of them at a
 * time: on 13 December a session showed two with choices, was told of
 * each that it was on the person's list, and their list held the
 * second alone.
 */
function coversSaid(covers: readonly Raised[]): string {
	if (covers.length === 0) return "";
	const titles = covers.flatMap((one) => one.title ?? []);
	const one = covers.length === 1;
	const named =
		titles.length === 0
			? ""
			: `${titles.length === covers.length ? "" : ", among them"}: ${titles.join("; ")}`;
	const again = one
		? "It shows again once every look over it is"
		: "They show again one at a time, as each look over them is";
	return ` Their list shows one look of a session at a time, so this one stands over the ${one ? "look" : `${covers.length} looks`} raised before it${named}. ${again} answered or taken back.`;
}

/** The thread a look folds on, where it names one. */
function threadOf(look: Look): string | undefined {
	return look.thread?.trim() || undefined;
}

/**
 * The look itself as its want says it, so a launcher draws it as one,
 * with the kind of notice its session said it is where it asks nothing
 * back: a look with choices, or one that takes the person's words,
 * needs them by what it is, and a kind beside either would let a
 * reader file an ask as something to read.
 */
function lookSaid(look: Look, carried: Carried | undefined): WantLook {
	const thread = threadOf(look);
	const asksNothing =
		(look.choices?.length ?? 0) === 0 && look.wants?.words !== true;
	return {
		kind: look.kind,
		target: look.target,
		title: look.title,
		...(thread === undefined ? {} : { thread }),
		...carriedParts(carried),
		...(asksNothing && isSaidNoticeKind(look.noticeKind)
			? { noticeKind: look.noticeKind }
			: {}),
	};
}

/**
 * What a want's look shows the person, as one string to compare: all
 * it says but its title, its kind of notice and its thread, so what
 * it opens and what it carries of its file. The kind says where the
 * person's list files the look, not what the look shows: one laid
 * again under another kind is the look they already have. So is one
 * laid again with a thread, without one or on another: a thread only
 * folds its session's looks, and the person is shown none of it, so
 * a look raised anew for one rang them for nothing new.
 */
function shownOf(said: WantLook): string {
	return JSON.stringify({
		...said,
		title: "",
		noticeKind: undefined,
		thread: undefined,
	});
}

/**
 * Whether two looks a want says read the same past what they show:
 * by title, kind of notice and thread, which a look laid again in
 * place may change.
 */
function readsAs(said: WantLook, now: WantLook): boolean {
	return (
		said.title === now.title &&
		said.noticeKind === now.noticeKind &&
		said.thread === now.thread
	);
}

/** What is kept of `look` as it stands on the raising `lower` lowers. */
function keptOf(
	look: Look,
	asking: NonNullable<Raised["asking"]>,
	lower: () => void,
): Raised {
	const thread = threadOf(look);
	return {
		kind: look.kind,
		target: look.target,
		title: look.title,
		...(thread === undefined ? {} : { thread }),
		...(look.raised === undefined ? {} : { showing: look.raised }),
		offer: offerOf(look),
		asking,
		lower,
	};
}

/**
 * Say `look` on the raising `was` stands as, in place, where it
 * offers what that one offered: the want keeps its raising and its
 * place, so a launcher takes it for the ask it already listed and
 * rings for nothing, and a look beneath another stays beneath it. A
 * session that laid two looks again in other words, each over the
 * other, rang the person five times in twenty-two minutes for
 * nothing new to answer (14 December). The raising's count is what
 * holds a pick to the ask the person read, so it is kept only where
 * the look opens the same thing, carries the same of its file and
 * offers the same: its title, its lines, its kind of notice and the
 * thread it folds on alone are new. Any other
 * look is another ask, and is raised as one. Answers whether it was
 * said so; a raising that no longer stands, and wants from before a
 * look could change in place, say nothing.
 */
function saidInPlace(
	look: Look,
	wants: Wants,
	was: Raised,
	carried: Carried | undefined,
): boolean {
	const { asking } = was;
	const same =
		was.kind === look.kind &&
		was.target === look.target &&
		was.offer === offerOf(look);
	if (!same || asking === undefined || wants.resay === undefined) return false;
	const now = lookSaid(look, carried);
	let shown = false;
	const stood = wants.relook?.(was.lower, (said) => {
		shown = shownOf(said) === shownOf(now);
		return shown && !readsAs(said, now) ? now : said;
	});
	if (stood !== true || !shown) return false;
	wants.resay(was.lower, `${LOOK_SAID}${look.title}`, askedOf(look));
	// Its answer is told of the look as it reads now, and ends that one.
	// It rang nothing, so it is the look of the run that first raised it.
	asking.look = look;
	const all = raisedOn(wants);
	all[all.indexOf(was)] = keptOf(look, asking, was.lower);
	return true;
}

/**
 * When `look` was laid, which dates its want at the run that raises it
 * as at every start that raises it again, so both say one since to the
 * millisecond and what is kept by it meets the same ask; the clock
 * only where the record's time does not read.
 */
function laidAt(look: Look): Date {
	const laid = new Date(look.at);
	return Number.isNaN(laid.getTime()) ? new Date() : laid;
}

/**
 * Raise `look` with what it carries of its file, answering whether it
 * is said now and which looks raised before it wait beneath it. Its
 * want dates from when the look was laid ({@link laidAt}), which a
 * start that raises it again gives as `since`. A look
 * laid again over the one raising it replaces, offering the same, is
 * said there in place ({@link saidInPlace}).
 */
function raised(
	look: Look,
	tell: (text: string) => void,
	wants: Wants,
	carried: Carried | undefined,
	since?: Date,
): { listed: boolean; covers: Raised[] } {
	const thread = threadOf(look);
	const replaced = (one: Raised) =>
		(one.kind === look.kind && one.target === look.target) ||
		(thread !== undefined && one.thread === thread);
	const before = raisedOn(wants).filter(replaced);
	const [was] = before;
	const again =
		before.length === 1 &&
		was !== undefined &&
		saidInPlace(look, wants, was, carried);
	const lower = again
		? was.lower
		: raisedAnew(look, tell, wants, carried, since ?? laidAt(look));
	if (!again) {
		// Kept before the old is lowered, so what hears that one leave
		// finds this one asking; and raised anew before it, so the want
		// never ends between.
		const at = since === undefined ? { at: Date.now() } : {};
		raisedOn(wants).push(keptOf(look, { look, ...at }, lower));
		lowerWhere(wants, (one) => before.includes(one));
	}
	// Only those whose wants still stand: one ended whole, as his answer
	// to a gate ends its kind, is beneath nothing.
	const others = raisedOn(wants).filter(
		(one) =>
			one.lower !== lower &&
			(wants.relook?.(one.lower, (same) => same) ?? true),
	);
	// Wants kept by a copy from before they could say are taken as saying it.
	const listed = wants.saidNow?.(lower) ?? true;
	return { listed, covers: listed ? others : [] };
}

/**
 * Raise `look` as a new ask of the session's approval, and answer
 * what lowers it. Its answer is told of the look kept for the raising
 * as it comes, which is the newest said on it.
 */
function raisedAnew(
	look: Look,
	tell: (text: string) => void,
	wants: Wants,
	carried: Carried | undefined,
	since: Date,
): () => void {
	const asked = () =>
		raisedOn(wants).find((one) => one.lower === lower)?.asking?.look ?? look;
	// Taken only once the person answers, long after the raise returned.
	const lower: () => void = wants.raise(
		"approval",
		`${LOOK_SAID}${look.title}`,
		since,
		{
			choices: choicesOf(look),
			...(look.wants?.words === true ? { allowOther: true } : {}),
			look: lookSaid(look, carried),
			// Said as the look's record names it, and never made here: a look
			// laid before looks carried one says the ask it always said.
			...(isLay(look.lay) ? { lay: look.lay } : {}),
			take(given) {
				const now = asked();
				// Told before it is lowered, so a pick that can't be told leaves
				// the want standing to be answered again.
				const live = sessionCell<(text: string) => void>(TELLER).get() ?? tell;
				live(pickedText(now, given));
				// Word that he only saw it answers nothing a look asked.
				const saw = "value" in given && given.value === SEEN;
				lowerWhere(wants, (one) => one.lower === lower, !saw);
				lower();
				// The want was his row for the look, so the look's own record
				// ends with it, or a reader of presences lists it as waiting.
				try {
					sessionCell<LookEnder>(ENDER).get()?.(now, given);
				} catch {
					// The pick is told and the want lowered: the look's record
					// stands until the clock or he ends it.
				}
				return TAKEN;
			},
		},
		askedOf(look),
	);
	return lower;
}

/**
 * Whether `look` stood with a want when its pi ended, so a start
 * raises it again: laid as show_person lays it, saying what happened,
 * which is the one laying that raises a want (a parked question's look
 * is laid with none); still standing; and not about to leave at the
 * first tick, as one shown past its time or opened with nothing to
 * answer in place does (looks.ts reads both and says them to nobody).
 */
function wantLost(look: Look, now = Date.now()): boolean {
	const past =
		look.expiresAt !== undefined && Date.parse(look.expiresAt) <= now;
	const seen =
		look.state === "opened" &&
		(look.choices?.length ?? 0) === 0 &&
		look.wants?.words !== true;
	const stands = look.state === "waiting" || look.state === "opened";
	return look.happened !== undefined && stands && !past && !seen;
}

/**
 * Raise again each look of `looks` whose want was lost
 * ({@link wantLost}) and that no want of `wants` stands for, oldest
 * first and dated from when it was laid. A want lives in the process
 * that raised it, so a new pi on the same session, or a host started
 * again, holds none: the person's row for the look then leads to a
 * session that no longer waits on it, and his pick is lost (13
 * December). A look whose want stands, as after a reload, is left as
 * it is. A file's look is raised by the place its record keeps and
 * its file is not read again: its session chose those words when it
 * laid the look, and a start reads nothing on the thread. A record
 * that can't be raised costs the looks after it nothing.
 */
export function raiseStanding(
	looks: readonly Look[],
	tell: (text: string) => void,
	wants: Wants = sessionWants(),
): void {
	const held = raisedOn(wants);
	const lost = looks
		.filter(
			(look) =>
				wantLost(look) &&
				!held.some(
					(one) => one.kind === look.kind && one.target === look.target,
				),
		)
		.sort((one, other) => one.at.localeCompare(other.at));
	for (const look of lost) {
		const kept = look.copy === undefined ? undefined : { copy: look.copy };
		try {
			raised(look, tell, wants, kept && { kept }, laidAt(look));
		} catch {
			// A record no pi can raise: the rest are raised all the same.
		}
	}
	looksStoodAgain(wants);
}

/**
 * Say on the want `look` raised, if one stands, the sum `copy` names
 * for the whole of its file: the file was written again, so its sum is
 * another. Said in place and never by raising the look again, which
 * would bring it back to the person as a new one, and said only where
 * the want says another sum, so a want told at every tick costs the
 * person's list nothing. Only the sum moves: a `copy` that names
 * another place than the want's own changes nothing, since a look's
 * record is a file any session may have written. A want whose words
 * went whole says no place and is given none. Answers whether a want
 * of this showing of the look stood whose file lies nowhere else.
 */
export function lookCopiedAgain(
	look: Pick<Look, "kind" | "target" | "raised">,
	copy: LookCopy,
	wants: Wants = sessionWants(),
): boolean {
	let stood = false;
	for (const one of raisedOn(wants)) {
		if (one.kind !== look.kind || one.target !== look.target) continue;
		if (
			one.showing !== undefined &&
			look.raised !== undefined &&
			one.showing !== look.raised
		) {
			continue;
		}
		let elsewhere = false;
		const took = wants.relook?.(one.lower, (said) => {
			const lies = said.copy;
			if (lies === undefined || lies.sha256 === copy.sha256) return said;
			if (lies.quest !== copy.quest || lies.path !== copy.path) {
				elsewhere = true;
				return said;
			}
			return { ...said, copy: { ...lies, sha256: copy.sha256 } };
		});
		stood = stood || (took === true && !elsewhere);
	}
	return stood;
}

/**
 * Lower the want a look at this thing raised, if one stands. Where
 * `showing` is given, only a want raised for that showing of the look:
 * a record pointed at again by a road that raises no want (a parked
 * question folds into a terminal look's place) is another showing, and
 * its ending is not the ending of the look the want asks about.
 * `answered` says his answer ended the look, given away from its want.
 */
export function lowerLook(
	kind: string,
	target: string,
	wants: Wants = sessionWants(),
	showing?: number,
	answered = false,
): void {
	lowerWhere(
		wants,
		(one) =>
			one.kind === kind &&
			one.target === target &&
			(showing === undefined ||
				one.showing === undefined ||
				one.showing === showing),
		answered,
	);
}
