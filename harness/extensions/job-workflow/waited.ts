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
 *
 * A session that rests on an ask to the person is laid the same
 * approvals to read with a later turn ({@link waitedLaid};
 * laid-at-landing.ts): that none stands now, and what each call does
 * made again whether the person is then here or away.
 */

import { oneLine } from "../../lib/core/exec/call-asks.ts";
import { isAway } from "../../lib/internal/away/state.ts";
import type {
	CutOff,
	CutWait,
} from "../../lib/internal/session/cut-off-record.ts";
import { stoodAtEnd } from "../../lib/ui/panel/stood-at-end.ts";

/**
 * `record` with the approvals this session's calls stand waiting on.
 * What stood is an addition to the record: where it can't be read,
 * the record is left as it was, never lost with it.
 */
export function withWaited(record: CutOff): CutOff {
	try {
		const waited = stoodAtEnd();
		return waited.length === 0 ? record : { ...record, waited };
	} catch {
		return record;
	}
}

/** A field of an untyped entry. */
function field(value: unknown, key: string): unknown {
	return typeof value === "object" && value !== null
		? (value as Record<string, unknown>)[key]
		: undefined;
}

/**
 * One approval a record says a call waited on, or nothing where
 * `value` does not read as one: a title, and a start that is a time
 * no later than `at`, the record's own. Its guard and title are
 * said in the harness's words on the return, so each is put on one
 * line and cut here too, whoever wrote the record.
 */
function waitIn(value: unknown, at: number): CutWait | undefined {
	const title = field(value, "title");
	const since = field(value, "since");
	const guard = field(value, "guard");
	const act = field(value, "act");
	if (typeof title !== "string" || typeof since !== "number") return undefined;
	if (!Number.isFinite(since) || since <= 0 || since > at) return undefined;
	return {
		...(typeof guard === "string" ? { guard: oneLine(guard) } : {}),
		title: oneLine(title),
		...(typeof act === "string" ? { act } : {}),
		since,
	};
}

/**
 * The approvals a record ended at `at` says its calls waited on,
 * each that reads: one that does not is left out, and the record
 * stands without it, since a session told nothing of its cut sits.
 */
export function waitedIn(value: unknown, at: number): readonly CutWait[] {
	if (!Array.isArray(value)) return [];
	return value.flatMap((one) => waitIn(one, at) ?? []);
}

/**
 * One approval as the return names it: its guard, its title and
 * since when. The title is quoted, and holds no quote of its own,
 * since it can carry words a stranger wrote.
 */
function named(wait: CutWait, time: (at: number) => string): string {
	const title = `"${wait.title.replaceAll('"', "'")}"`;
	const what = wait.guard === undefined ? title : `${wait.guard} (${title})`;
	return `${what}, unanswered since ${time(wait.since)}`;
}

/**
 * What a session is told to do about `waited`, the person away. A
 * call a guard asks is held for their return made again, asks
 * nobody and is listed for them, so it is made once: told not to
 * make it, a session kept the act off the list they answer from. A
 * panel no guard asks would ask them anew, so that call is not made
 * until they are back. Neither is offered another road: a way round
 * a gate does the act on no yes of the person's.
 */
function awaySaid(waited: readonly CutWait[]): string {
	const held = waited.filter((wait) => wait.guard !== undefined).length;
	const one = waited.length === 1;
	const not =
		"again until they are back: carry on with work that does not depend on it, and do not try another way round the gate.";
	if (held === 0)
		return `The person is away, so do not make ${one ? "that call" : "those calls"} ${not}`;
	if (held < waited.length)
		return `The person is away: made again, a call named above by its guard is held for their return and asks nobody now, so make it once where its act is still wanted. A call named by its title alone would ask them now, so do not make it ${not}`;
	return one
		? "The person is away: made again, that call is held for their return and asks nobody now, so make it once where the act is still wanted, carry on with work that does not depend on it, and do not try another way round the gate."
		: "The person is away: made again, each of those calls is held for their return and asks nobody now, so make each once where its act is still wanted, carry on with work that does not depend on them, and do not try another way round the gate.";
}

/**
 * What a returning session is told of the approvals its calls stood
 * waiting on, or nothing where they waited on none. The call did not
 * fail, so the session is told not to take the cut for a failure:
 * while the person is here the call may be made again, once, where
 * no run has made it since, as one its host carried on may have;
 * while they are `away` it is told what the call does made again
 * ({@link awaySaid}).
 */
export function waitedSaid(
	cut: CutOff,
	time: (at: number) => string,
	away: boolean = isAway(),
): string {
	const waited = cut.waited ?? [];
	if (waited.length === 0) return "";
	const one = waited.length === 1;
	const next = away
		? awaySaid(waited)
		: one
			? "Where the act is still wanted and your log shows no such call made since, make that call again, once: its panel asks the person again."
			: "Where an act is still wanted and your log shows no such call made since, make its call again, once: its panel asks the person again.";
	return `${stood(waited, time)}. ${next}`;
}

/** What `waited` stood on as the session ended, and that no call failed. */
function stood(
	waited: readonly CutWait[],
	time: (at: number) => string,
): string {
	const one = waited.length === 1;
	const names = waited.map((wait) => named(wait, time)).join(", and of ");
	const went = one
		? "the call did not fail, and its panel went down with the session"
		: "the calls did not fail, and their panels went down with the session";
	return ` When it ended, its ${one ? "call" : "calls"} stood waiting on the person's approval of ${names}: ${went}`;
}

/**
 * What a session laid its cut-off, to read with a later turn, is told
 * of the approvals its calls stood waiting on, or nothing where they
 * waited on none: that none stands now, and what the call does made
 * again, said for the person here or away, since the turn that reads
 * it comes later than these words.
 */
export function waitedLaid(cut: CutOff, time: (at: number) => string): string {
	const waited = cut.waited ?? [];
	if (waited.length === 0) return "";
	const one = waited.length === 1;
	const held = waited.filter((wait) => wait.guard !== undefined).length;
	const gone = one
		? "so that approval asks the person nothing now"
		: "so none of those approvals asks the person anything now";
	const again = one
		? "In a later run, where the act is still wanted and your log shows no such call made since, make that call again, once"
		: "In a later run, where an act is still wanted and your log shows no such call made since, make its call again, once";
	const does =
		held === waited.length
			? ": its gate asks the person again, or holds the call for their return while they are away."
			: held === 0
				? ", and only while the person is here: its panel asks them again."
				: ": a call named above by its guard asks the person again, or is held for their return while they are away, and one named by its title alone is made only while the person is here.";
	return `${stood(waited, time)}, ${gone}. ${again}${does}`;
}
