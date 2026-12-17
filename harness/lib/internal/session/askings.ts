/**
 * Which asking of a session's question or block the person's words
 * were written to, once that asking has given way.
 *
 * A launcher gives the person's answer to the asking it showed them,
 * named by its want and its count. A session can ask again or ask
 * something else before the answer arrives, and then the want takes
 * nothing of it (wants.ts): until this, their words reached no
 * session at all. They are handed on as a line of theirs, and what
 * the session is told with it turns on what became of the asking:
 * the same ask said again, another ask, or none (DM2UB0, VV0WMB and
 * XL4N3E, 16 December 2026). A yes to one question must never mark
 * the next as written to, so "the same" is said only where the line
 * they were shown is remembered and is one ask with the line that
 * stands (same-ask.ts): whatever can't be shown the same is another.
 *
 * The memory is of what the session's wants said, as they said it on
 * its bus: a want's line, which is cut to a launcher's width. Two
 * long asks can share all of a cut line, so a line that was cut shows
 * nothing the same. It lives no longer than the extension that keeps
 * it is loaded: after a reload or a start the askings from before it
 * are unnamed, and read as another.
 *
 * Words can also name no asking at all, as a launcher sends them for
 * an ask of no choices. A want that has said one ask takes them as
 * written to it. One that has said more can't show which they read
 * (wants.ts), so they are handed on as `unshown`: the session is told
 * so and judges by the words, and nothing is marked or ended by them.
 *
 * An ask said less than a minute before such words came can't be
 * shown read at all: a line that would answer the ask before it alike,
 * as a bare yes would, is then held to neither, once (VV0WMB, 17
 * December 2026). The memory keeps when each kind's ask was first
 * said and the line said before it, so the session can be told both.
 */

import { sameAsk } from "./same-ask.ts";
import { SAID_CHARS, type WantEvent, type WantKind } from "./wants.ts";

/** The kinds a session asks by the line its reply closes on. */
type LineKind = Extract<WantKind, "question" | "blocked">;

const LINE_KINDS: readonly string[] = ["question", "blocked"];

/** How many askings are remembered, newest kept. */
const MOST_ASKINGS = 32;

/** How long after an ask is said nothing shows its person read it. */
const UNREAD_MS = 60_000;

/** Whether `line` is all of what was asked: a want's line cut short ends on the cut's mark. */
const whole = (line: string): boolean => !line.endsWith("\u2026");

/** What became of the asking the person's words were written to. */
export interface Earlier {
	/**
	 * `again`: the same ask stands, said again under another count.
	 * `other`: its kind stands and asks something else, or can't be
	 * shown the same. `none`: nothing of its kind stands. `unshown`:
	 * they named no asking, and the want has said more than one ask.
	 */
	readonly asking: "again" | "other" | "none" | "unshown";
	/** The kind of want they wrote to: any kind, where they named no asking. */
	readonly kind: WantKind;
	/** The line they were shown, where it is remembered and gave way. */
	readonly was?: string;
}

/** A session's askings, as its wants said them. */
export interface Askings {
	/** Hear a want of the session's said, changed or ended. */
	heard(event: WantEvent): void;
	/**
	 * What became of the asking `raised` of the want `id`, for words
	 * written to it that the want took nothing of; nothing for a want
	 * that is no question or block, whose answers a panel takes.
	 */
	of(id: string, raised: number | undefined): Earlier | undefined;
	/**
	 * The line the want `id` said before the ask it says now, where
	 * that ask was first said less than a minute before `at`, when
	 * words naming no asking came for it: nothing shows they read it.
	 * Answered once for an ask, and never for the ask said next after
	 * one it was answered for, which is the session asking anew, so a
	 * line is turned back once and not again.
	 */
	inTheMinute(id: string, at: number): string | undefined;
}

/** The ask a kind's want says now, when it was first said and what it said before. */
interface Saying {
	readonly id: string;
	readonly raised: number;
	readonly since: number;
	line: string;
	readonly before?: string;
	/** Whether words in its first minute are held to no ask: once at most. */
	holds: boolean;
	/** Whether it was answered for, so the ask said next is held to nothing. */
	held: boolean;
}

/** One asking: its want, its count and the line it asked on. */
interface Asked {
	readonly id: string;
	readonly raised: number;
	readonly said: string;
}

/** The kind the want `id` names, where it asks by a line. */
function lineKind(id: string): LineKind | undefined {
	const kind = id.slice(0, Math.max(0, id.indexOf("@")));
	return LINE_KINDS.includes(kind) ? (kind as LineKind) : undefined;
}

/**
 * The asking `event` says, where it asks for the person's own words
 * and nothing else: never a reply kept to be read, nor an ask that
 * offers choices or stands for a look, which their words don't answer.
 */
function askedBy(
	event: Extract<WantEvent, { since: string }>,
): Asked | undefined {
	const ask = "ask" in event ? event.ask : undefined;
	const answer = "answer" in event && event.answer === true;
	if (ask?.raised === undefined || answer) return undefined;
	const words = ask.allowOther === true && ask.choices.length === 0;
	if (!words || ask.look !== undefined) return undefined;
	const id = `${event.kind}@${event.since}`;
	return { id, raised: ask.raised, said: event.said };
}

/** Every kind a want is of, to read one from its id. */
const KINDS: readonly WantKind[] = [
	"question",
	"blocked",
	"approval",
	"secret-ask",
];

/**
 * What is said of words that named no asking of the want `id`, which
 * has said more than one ask: its kind, a question's where the id
 * names none, since such words are never dropped for their id.
 */
export function unshown(id: string): Earlier {
	const kind = KINDS.find((one) => id.startsWith(`${one}@`)) ?? "question";
	return { asking: "unshown", kind };
}

/** A memory of a session's askings, holding none, on `clock`'s time. */
export function createAskings(clock: () => number = Date.now): Askings {
	/** What stands of each kind: its asking, or that it takes no words. */
	const now = new Map<string, Asked | "no words">();
	const was: Asked[] = [];
	/** The ask each kind's want says, of any kind. */
	const says = new Map<string, Saying>();
	const saying = (event: WantEvent) => {
		if (event.said === null) {
			says.delete(event.kind);
			return;
		}
		const raised = "ask" in event ? event.ask?.raised : undefined;
		if (raised === undefined) return;
		const id = `${event.kind}@${event.since}`;
		const last = says.get(event.kind);
		const same = last?.id === id;
		// Said again in place, an ask keeps its count and its time.
		if (last !== undefined && same && last.raised === raised) {
			last.line = event.said;
			return;
		}
		says.set(event.kind, {
			id,
			raised,
			since: clock(),
			line: event.said,
			...(last !== undefined && same ? { before: last.line } : {}),
			holds: !(same && last?.held),
			held: false,
		});
	};
	return {
		inTheMinute(id, at) {
			const ask = says.get(id.slice(0, Math.max(0, id.indexOf("@"))));
			if (ask?.id !== id || !ask.holds || at - ask.since >= UNREAD_MS) {
				return undefined;
			}
			if (ask.before === undefined) return undefined;
			ask.held = true;
			ask.holds = false;
			return ask.before;
		},
		heard(event) {
			saying(event);
			if (!LINE_KINDS.includes(event.kind)) return;
			if (event.said === null) {
				now.delete(event.kind);
				return;
			}
			const asked = askedBy(event);
			now.set(event.kind, asked ?? "no words");
			if (asked === undefined) return;
			// Said again in place, an asking keeps its count: the line is
			// the newest it was shown under.
			const at = was.findIndex(
				(one) => one.id === asked.id && one.raised === asked.raised,
			);
			if (at >= 0) was.splice(at, 1);
			was.push(asked);
			if (was.length > MOST_ASKINGS) was.shift();
		},
		of(id, raised) {
			const kind = lineKind(id);
			if (kind === undefined) return undefined;
			const shown = was.find((one) => one.id === id && one.raised === raised);
			const stands = now.get(kind);
			if (stands === undefined) {
				return { asking: "none", kind, ...(shown ? { was: shown.said } : {}) };
			}
			const same =
				stands !== "no words" &&
				stands.id === id &&
				shown !== undefined &&
				whole(shown.said) &&
				whole(stands.said) &&
				sameAsk(shown.said, stands.said);
			if (same) return { asking: "again", kind };
			// The asking that stands is no line it gave way to.
			const gave = shown !== undefined && shown !== stands;
			return { asking: "other", kind, ...(gave ? { was: shown.said } : {}) };
		},
	};
}

/** Each owner's memory of its session's askings. */
const kept = new WeakMap<object, Askings>();

/**
 * The memory of askings `owner` keeps, made where it has none: one
 * for as long as its owner lives. Kept beside the owner rather than
 * as a field of it, so what hears a session's wants and what reads
 * them share one memory without the owner's maker making it.
 */
export function askingsOf(owner: object): Askings {
	const made = kept.get(owner) ?? createAskings();
	kept.set(owner, made);
	return made;
}

/**
 * What a talk said on a session's bus says of the asking its words
 * were written to; nothing for a talk that names none, which was
 * written to no asking that gave way. One it names in a way this
 * harness can't read is another ask, unnamed: such words must never
 * pass for a line written to what stands. The line is cut to what a
 * want's line holds.
 */
export function earlierIn(said: unknown): Earlier | undefined {
	if (typeof said !== "object" || said === null) return undefined;
	if (!("earlier" in said) || said.earlier === undefined) return undefined;
	const unread: Earlier = { asking: "other", kind: "question" };
	const { earlier } = said;
	if (typeof earlier !== "object" || earlier === null) return unread;
	const { asking, kind, was } = earlier as Record<string, unknown>;
	const known =
		asking === "again" ||
		asking === "other" ||
		asking === "none" ||
		asking === "unshown";
	// Words that named no asking may come for a want of any kind.
	const kinds: readonly string[] = asking === "unshown" ? KINDS : LINE_KINDS;
	if (!known || typeof kind !== "string" || !kinds.includes(kind)) {
		return unread;
	}
	const line = typeof was === "string" ? was.slice(0, SAID_CHARS) : undefined;
	return {
		asking,
		kind: kind as WantKind,
		...(line === undefined ? {} : { was: line }),
	};
}
