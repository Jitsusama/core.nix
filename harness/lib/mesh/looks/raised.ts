/**
 * The looks a session has standing as wants, on a machine whose look
 * list no launcher reads (extensions/mesh-workflow/look-want.ts raises
 * them). Kept here so what judges a run's end reads them too: a look
 * the person can answer is an ask already, and the line a run ends on
 * must not say it a second time.
 *
 * Where a launcher does read the list, a look is raised as no want,
 * and until 16 December 2026 nothing here knew of it: a run that laid
 * a look with two choices and ended on a line asking the same choice
 * put two rows on its person's list, counted as two. So a look that
 * asks is kept here on such a machine too ({@link listAsking}), with
 * no want of its own. It leaves as one raised does, and is held to
 * the list at each reading of it besides ({@link listStanding}),
 * since nothing else would end one whose look left by a road that
 * lowers no want.
 */

import { sessionCell } from "../../core/session/index.ts";
import type { Wants } from "../../internal/session/wants.ts";
import type { Look } from "./looks.ts";

/** A look raised as a want: what it opens, its thread, and its lowering. */
export interface Raised {
	readonly kind: string;
	readonly target: string;
	readonly thread?: string;
	/** Its title, where the load that raised it kept one. */
	readonly title?: string;
	/** The showing of the look the want was raised for, where it has one. */
	readonly showing?: number;
	/**
	 * What it offers the person to answer with, and the look its answer
	 * is told of, the newest said on this raising. A list kept through a
	 * reload from a copy of before 14 December says neither.
	 */
	readonly offer?: string;
	/**
	 * `at` is when a run raised the look, by this machine's clock and
	 * never by the look's own record, which any session may have
	 * written: none where a start raised it again, which no run did.
	 */
	readonly asking?: { look: Look; at?: number };
	readonly lower: () => void;
	/**
	 * Set where it stands on a list a launcher reads and no want was
	 * raised for it: it stands for as long as it is kept here, which
	 * whoever keeps that list ends as the look leaves it.
	 */
	readonly listed?: true;
}

/** A look standing as a want that asks the person something back. */
export interface Asking {
	readonly look: Look;
	/** When a run raised it, where one did. */
	readonly at?: number;
	/** What lowers its raising, which names it. */
	readonly lower: () => void;
}

/** The session cell keeping the looks each session's wants hold. */
const RAISED = "agentic-harness.mesh-look-wants";

/**
 * The looks raised on `wants`, kept in the session's cell rather than
 * the module, so a reload still lowers what an earlier load raised, and
 * by the wants they stand on, so no session lowers another's (council
 * 000035, D).
 */
export function raisedOn(wants: Wants): Raised[] {
	const cell = sessionCell<WeakMap<Wants, Raised[]>>(RAISED);
	const byWants = cell.get() ?? new WeakMap<Wants, Raised[]>();
	cell.set(byWants);
	const there = byWants.get(wants);
	if (there) return there;
	const made: Raised[] = [];
	byWants.set(wants, made);
	return made;
}

/** Whether `look` asks the person something back: a choice, or his words. */
function asksBack(look: Look): boolean {
	return (look.choices?.length ?? 0) > 0 || look.wants?.words === true;
}

/** Whether `look` is on the person's list still: unanswered and not gone. */
function standsOn(look: Look): boolean {
	return look.state === "waiting" || look.state === "opened";
}

/**
 * Keep `look` as one that asks on `wants`, laid at `at` by a run, or
 * by no run where none is given, on a machine whose launcher reads
 * the look list: no want is raised, since the list is its row. One
 * kept before for the same record, at the same thing or on the same
 * thread is let go as the list folds them (a look laid again under
 * another spelling of its thing keeps its record), after this one is
 * kept, so what hears it leave finds this one asking. A look that
 * asks nothing back is not kept, and lets go of the one it was laid
 * over.
 */
export function listAsking(wants: Wants, look: Look, at?: number): void {
	const all = raisedOn(wants);
	const thread = look.thread?.trim() || undefined;
	const before = all.filter(
		(one) =>
			one.asking?.look.id === look.id ||
			(one.kind === look.kind && one.target === look.target) ||
			(thread !== undefined && one.thread === thread),
	);
	if (asksBack(look)) {
		all.push({
			kind: look.kind,
			target: look.target,
			title: look.title,
			...(thread === undefined ? {} : { thread }),
			...(look.raised === undefined ? {} : { showing: look.raised }),
			asking: { look, ...(at === undefined ? {} : { at }) },
			lower: () => undefined,
			listed: true,
		});
	}
	for (const one of before) {
		all.splice(all.indexOf(one), 1);
		one.lower();
		lookLeft(wants, one, false);
	}
}

/**
 * Whether `looks` holds the record `one` was kept for as it was
 * kept: standing, asking, and at the same showing. A record pointed
 * at again by a road that keeps nothing here is another ask, whoever
 * laid it, and the first is gone.
 */
function listedStill(one: Raised, looks: readonly Look[]): boolean {
	const now = looks.find((look) => look.id === one.asking?.look.id);
	if (now === undefined || now.raised !== one.showing) return false;
	return standsOn(now) && asksBack(now);
}

/**
 * Hold what `wants` keeps of a list its launcher reads to `looks`,
 * the session's own as that list holds them now: at a start, and at
 * each reading of the list after, so that nothing kept here outlives
 * its look by whichever road the look left. One kept whose record is
 * gone from them, stands no more, asks nothing now or was laid again
 * since is let go, unanswered; one of them that stands and is not
 * kept is kept as {@link listAsking} keeps it, laid by no run. The
 * first such holding says the start has its looks again
 * ({@link looksStoodAgain}), so a question kept under a look not
 * among them is said by itself.
 */
export function listStanding(wants: Wants, looks: readonly Look[]): void {
	const held = raisedOn(wants);
	const gone = held.filter(
		(one) => one.listed === true && !listedStill(one, looks),
	);
	for (const one of gone) {
		held.splice(held.indexOf(one), 1);
		lookLeft(wants, one, false);
	}
	for (const look of looks) {
		const kept = held.some((one) => one.asking?.look.id === look.id);
		if (standsOn(look) && !kept) listAsking(wants, look);
	}
	if (!looksStood(wants)) looksStoodAgain(wants);
}

/** The session cell keeping what counts the looks beside each session's own. */
const BESIDE = "agentic-harness.mesh-looks-beside";

/**
 * Have `count` say, for `wants`, how many looks that ask stand on the
 * person's list for its session's hypha, laid by another session:
 * each is a row beside a question this session asks, which nothing
 * folds, and is counted where the question is said.
 */
export function countsLooksBeside(wants: Wants, count: () => number): void {
	const cell = sessionCell<WeakMap<Wants, () => number>>(BESIDE);
	const byWants = cell.get() ?? new WeakMap<Wants, () => number>();
	cell.set(byWants);
	byWants.set(wants, count);
}

/** How many such looks stand beside `wants`' session's own: none where unread. */
export function looksBeside(wants: Wants): number {
	try {
		const count = sessionCell<WeakMap<Wants, () => number>>(BESIDE).get();
		return count?.get(wants)?.() ?? 0;
	} catch {
		// The list unreadable now: nothing is counted of it.
		return 0;
	}
}

/**
 * Which of `listed` ask the person something back, stand, and are
 * held for `quest` by another session than `session`.
 */
export function askingBeside(
	listed: readonly Look[],
	session: string,
	quest: string | undefined,
): Look[] {
	return listed.filter(
		(look) =>
			quest !== undefined &&
			look.quest === quest &&
			look.session !== session &&
			standsOn(look) &&
			asksBack(look),
	);
}

/**
 * The looks standing on `wants` that ask the person something back,
 * by a choice or his own words, each as it was last laid. One whose
 * want ended whole, as his answer to a gate ends its kind, stands no
 * more; one kept by a copy from before a raising kept its look says
 * nothing of what it asks, and is left out, as is every one where the
 * wants can't say what stands: a look taken wrongly as the ask would
 * leave a line unsaid.
 */
export function looksAsking(wants: Wants): Asking[] {
	return raisedOn(wants).flatMap((one) => {
		const { asking, lower } = one;
		if (asking === undefined) return [];
		const { look, at } = asking;
		const stands =
			one.listed === true || (wants.relook?.(lower, (same) => same) ?? false);
		return asksBack(look) && stands
			? [{ look, lower, ...(at === undefined ? {} : { at }) }]
			: [];
	});
}

/**
 * What hears of a look's want lowered: which, and whether they
 * answered it. No look is named where a start has raised again those
 * that still stand: one not among them left while no load ran.
 */
type Left = (
	look: Pick<Raised, "kind" | "target"> | undefined,
	answered: boolean,
) => void;

/** The session cell keeping what each session's wants tell of a look gone. */
const LEFT = "agentic-harness.mesh-look-left";

/**
 * Have `heard` told each look on `wants` whose want is lowered: by
 * the person's answer, or unanswered, by its time, its change
 * merging, the session taking it back or laying another in its
 * place. A question that look asked (extensions/away-workflow/here.ts)
 * is ended by the one and would else be asked by nothing after the
 * other. The newest to ask is the one told, so a reload's load takes
 * the place of the one before.
 */
export function onLookLeft(wants: Wants, heard: Left): void {
	const cell = sessionCell<WeakMap<Wants, Left>>(LEFT);
	const byWants = cell.get() ?? new WeakMap<Wants, Left>();
	cell.set(byWants);
	byWants.set(wants, heard);
}

/** The session cell keeping the wants a start has raised its looks on. */
const STOOD = "agentic-harness.mesh-looks-stood";

/**
 * Say that a start has raised again the looks that stand on `wants`,
 * and tell whoever asked: a look not among them left while no load
 * ran, so what it asked is said now and not at whichever run ends
 * next.
 */
export function looksStoodAgain(wants: Wants): void {
	const cell = sessionCell<WeakSet<Wants>>(STOOD);
	cell.set((cell.get() ?? new WeakSet<Wants>()).add(wants));
	lookLeft(wants, undefined, false);
}

/**
 * Whether a start has raised again the looks that stand on `wants`:
 * what reads a session's kept question after that knows a look not
 * standing is gone.
 */
export function looksStood(wants: Wants): boolean {
	return sessionCell<WeakSet<Wants>>(STOOD).get()?.has(wants) ?? false;
}

/**
 * Tell whoever asked that `look`'s want on `wants` is lowered, and
 * whether the person's answer lowered it; with no look, that a start
 * has raised those that stand. What hears it may throw, as
 * a context a reload replaced does: the look is lowered all the same,
 * and a question it asked is said at the next run's end.
 */
export function lookLeft(
	wants: Wants,
	look: Pick<Raised, "kind" | "target"> | undefined,
	answered: boolean,
): void {
	try {
		sessionCell<WeakMap<Wants, Left>>(LEFT).get()?.get(wants)?.(look, answered);
	} catch {
		// Unheard: the run that ends next finds the look gone.
	}
}
