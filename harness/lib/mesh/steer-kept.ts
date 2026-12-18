/**
 * What a steer says of an answer kept before it was handed on, and
 * what its session is told of that.
 *
 * The person can answer a session's ask while that session can't be
 * reached: its node is off, or it is parked. The machine's daemon
 * keeps the answer and hands it on once the session can take it. The
 * steer's `at` is the handing, so the answer read as a line typed that
 * second, and one kept for hours would be acted on as fresh (seen on
 * 18 December 2026: given at 06:57:56Z, handed at 06:59:33Z). A kept
 * answer is their word of the second they gave it, for what the ask
 * showed them then.
 *
 * Only that daemon's kept handing lays the word, `"kept": {"given",
 * "since", "hash"}`: `given` the second the answer was given, as an
 * ISO time; `since` the `since` of the ask their row showed; `hash`
 * the daemon's own sum of what that ask said, which is read past
 * here. The daemon judges whether an ask changed, by that sum, and
 * hands on no answer to one that did. So an ask that began at another
 * second than the one they answered is the same ask said again, and
 * the answer is still theirs to it: the session is told so as a fact,
 * and nothing is refused for it.
 *
 * A node that doesn't know the word drops it, and the steer then
 * reads as it did before.
 */

import { automatedHeader } from "../internal/automated.ts";
import { count } from "../ui/count.ts";

/** What a steer says of an answer kept before it was handed on. */
export interface KeptAnswer {
	/** When the person gave it, as an ISO time. */
	readonly given: string;
	/** The `since` of the ask their row showed, as an ISO time, where the keep had one. */
	readonly since?: string;
}

/** What of a steer says how its answer was kept and what it answers. */
type KeptSteer = { readonly kept?: KeptAnswer; readonly want?: string };

/**
 * How long past the second it was given a steer reaches its session
 * before it is said kept: under it the steer was handed at once, give
 * or take two machines' clocks, and reads as one with no such second.
 */
const KEPT_PAST_MS = 10_000;

/** `value` as an ISO time, or nothing where it reads as none. */
function timeOf(value: unknown): string | undefined {
	const at = typeof value === "string" ? Date.parse(value) : Number.NaN;
	return Number.isFinite(at) ? new Date(at).toISOString() : undefined;
}

/**
 * What a steer's file says of its answer's keeping, as a part of the
 * steer read from it: nothing where it names no second that reads as
 * a time.
 */
export function keptIn(parsed: object): { kept?: KeptAnswer } {
	const said = "kept" in parsed ? parsed.kept : undefined;
	if (typeof said !== "object" || said === null) return {};
	const given = timeOf("given" in said ? said.given : undefined);
	if (given === undefined) return {};
	const since = timeOf("since" in said ? said.since : undefined);
	return { kept: { given, ...(since === undefined ? {} : { since }) } };
}

/** An ISO time to the second, as a session is told it. */
const second = (at: number): string =>
	new Date(at).toISOString().replace(/\.\d+Z$/, "Z");

/** `n` of `unit`, in words; nothing for none. */
const some = (n: number, unit: string): string =>
	n === 0 ? "" : count(n, unit);

/** How long `ms` is, in its two largest parts: seconds, minutes, hours or days. */
function lasted(ms: number): string {
	const seconds = Math.floor(ms / 1000);
	const minutes = Math.floor(seconds / 60);
	const hours = Math.floor(minutes / 60);
	const parts =
		hours >= 24
			? [some(Math.floor(hours / 24), "day"), some(hours % 24, "hour")]
			: hours > 0
				? [some(hours, "hour"), some(minutes % 60, "minute")]
				: [some(minutes, "minute"), some(seconds % 60, "second")];
	return parts.filter(Boolean).join(" ");
}

/** What is told of a kept answer that reached its session. */
interface Kept {
	/** When it was given, to the second. */
	readonly given: string;
	/** When it reached its session, to the second. */
	readonly reached: string;
	/** How long between the two, in words. */
	readonly lasted: string;
	/** When the ask it answered began, to the second, where the steer says. */
	readonly since?: string;
	/** When the ask it is handed to began, where that is another second. */
	readonly again?: string;
}

/**
 * What is told of the answer `steer` hands on, which reached its
 * session at `reached`, in ms: nothing where it names no second it
 * was given, or one no more than {@link KEPT_PAST_MS} before.
 */
function keptOf(steer: KeptSteer, reached: number): Kept | undefined {
	const { kept, want } = steer;
	if (kept === undefined) return undefined;
	const given = Date.parse(kept.given);
	if (!(reached - given > KEPT_PAST_MS)) return undefined;
	const since = Date.parse(kept.since ?? "");
	// A want's id ends with when it began (wants.ts, `wantId`).
	const stands = Date.parse(want?.slice(want.indexOf("@") + 1) ?? "");
	const named = Number.isFinite(since);
	return {
		given: second(given),
		reached: second(reached),
		lasted: lasted(reached - given),
		...(named ? { since: second(since) } : {}),
		...(named && Number.isFinite(stands) && stands !== since
			? { again: second(stands) }
			: {}),
	};
}

/** Which ask a kept answer was given to, as its session is told it, the session named as `you`. */
function askOf({ since, again }: Kept, you: "you" | "it"): string {
	if (since === undefined) return "";
	const have = you === "you" ? "have" : "has";
	return again === undefined
		? `, to the ask ${you} ${have} made since ${since}`
		: `, to the ask ${you} made since ${since} and ${have} said again since their word, in the same words, at ${again}`;
}

/**
 * What the person's frame says, after who asks, of words of theirs
 * kept before they reached the session at `reached`, in ms, now where
 * none is said: when they were given, when they came and how long
 * between, the ask they answered, and that they are to be weighed by
 * that age. It holds no bracket, so the frame closes once. Nothing
 * where the steer was handed at once or names no such second.
 */
export function keptSaid(
	steer: KeptSteer,
	reached: number = Date.now(),
): string {
	const kept = keptOf(steer, reached);
	if (kept === undefined) return "";
	const answers = steer.want !== undefined;
	const gave = answers ? "given this answer" : "written this";
	const still = kept.again === undefined ? "" : "still their answer, ";
	return `, having ${gave} at ${kept.given}, ${kept.lasted} before it reached you at ${kept.reached}${askOf(kept, "you")}, so it is ${still}their word of that second and no line typed now, to weigh as any ${answers ? "yes" : "word"} of that age`;
}

/**
 * What a session is told of a kept answer one of its asks took with
 * no line of the person's handed over, as a pick is: the same as
 * their frame says, of the session, with no header. An ask whose take
 * tells its session of the answer in a line of its own says this in
 * that line, which the session reads before it acts on the answer
 * (lib/internal/session/given-by.ts). Nothing where {@link keptSaid}
 * says nothing.
 */
export function keptPassedSaid(
	steer: KeptSteer,
	reached: number = Date.now(),
): string | undefined {
	const kept = keptOf(steer, reached);
	if (kept === undefined) return undefined;
	return `What this session asked the person was answered just now by an answer they gave at ${kept.given}, ${kept.lasted} before it reached this session at ${kept.reached}${askOf(kept, "it")}. It is their word of that second, for what the ask showed them then: weigh what it lets through as any yes of that age, and stop where what it acts on has moved since.`;
}

/**
 * {@link keptPassedSaid} as a message of its own, under the
 * harness's header, since no words of the person's come with it: for
 * an ask whose take says nothing to its session itself.
 */
export function keptTakenSaid(
	steer: KeptSteer,
	reached: number = Date.now(),
): string | undefined {
	const said = keptPassedSaid(steer, reached);
	if (said === undefined) return undefined;
	const header = automatedHeader(
		"said by the harness of an answer of the person's it handed on, not typed by them now",
	);
	return `${header} ${said}`;
}
