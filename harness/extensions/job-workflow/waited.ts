/**
 * What a session's calls stood waiting on as it was cut off: the
 * approvals the person had not answered.
 *
 * On 18 December 2026 a session standing in an approval panel was
 * begun again in place. The message that began its next run said
 * only that the machine had ended it mid-run; the model took the cut
 * for a failure and made the same call again 31 seconds later, which
 * asked the person anew while they were away, and an ask that had
 * stood 83 minutes read a minute old on their list.
 *
 * So the record a cut leaves names each approval that stood
 * ({@link withWaited}), the session is told of them on its return
 * ({@link waitedSaid}), and the session that returns keeps when each
 * act first stood, for the gate that asks it again to say (cut-off.ts,
 * `takeUpWaited`; lib/internal/session/stood-before.ts). A cut whose
 * calls waited on nothing reads as it always did.
 */

import { isAway } from "../../lib/internal/away/state.ts";
import type {
	CutOff,
	CutWait,
} from "../../lib/internal/session/cut-off-record.ts";
import { stoodAtEnd } from "../../lib/ui/panel/stood-at-end.ts";

/** `record` with the approvals this session's calls stand waiting on. */
export function withWaited(record: CutOff): CutOff {
	const waited = stoodAtEnd();
	return waited.length === 0 ? record : { ...record, waited };
}

/** A field of an untyped entry. */
function field(value: unknown, key: string): unknown {
	return typeof value === "object" && value !== null
		? (value as Record<string, unknown>)[key]
		: undefined;
}

/** Whether `value` is one approval a record says a call waited on. */
function isCutWait(value: unknown): value is CutWait {
	const guard = field(value, "guard");
	const act = field(value, "act");
	return (
		typeof field(value, "title") === "string" &&
		typeof field(value, "since") === "number" &&
		(guard === undefined || typeof guard === "string") &&
		(act === undefined || typeof act === "string")
	);
}

/** Whether `value` is what a record may say its calls waited on. */
export function isWaited(value: unknown): value is CutOff["waited"] {
	return (
		value === undefined || (Array.isArray(value) && value.every(isCutWait))
	);
}

/** One approval as the return names it: its guard and act, and since when. */
function named(wait: CutWait, time: (at: number) => string): string {
	const what =
		wait.guard === undefined
			? `"${wait.title}"`
			: `${wait.guard} (${wait.title})`;
	return `${what}, unanswered since ${time(wait.since)}`;
}

/**
 * What a returning session is told of the approvals its calls stood
 * waiting on, or nothing where they waited on none. The call did not
 * fail, so the session is told not to take the cut for a failure:
 * while the person is here the call may be made again, once, and
 * asks as the ask it was; while they are `away` it is not to be made
 * again, since each making asks them anew.
 */
export function waitedSaid(
	cut: CutOff,
	time: (at: number) => string,
	away: boolean = isAway(),
): string {
	const waited = cut.waited ?? [];
	if (waited.length === 0) return "";
	const one = waited.length === 1;
	const names = waited.map((wait) => named(wait, time)).join(", and of ");
	const went = one
		? "the call did not fail, and its panel went down with the session"
		: "the calls did not fail, and their panels went down with the session";
	const next = away
		? `The person is away, so do not make ${one ? "that call" : "those calls"} again until they are back: take another road where there is one, or go on with other work.`
		: one
			? "Where the act is still wanted, make that call again, once: it asks the person as the ask it was."
			: "Where an act is still wanted, make its call again, once: it asks the person as the ask it was.";
	return ` When it ended, its ${one ? "call" : "calls"} stood waiting on the person's approval of ${names}: ${went}. ${next}`;
}
