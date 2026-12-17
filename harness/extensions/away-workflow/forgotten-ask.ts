/**
 * The ask a start of its session forgot.
 *
 * An absence keeps the ask a reply ended on in memory alone
 * (keep-going.ts), until a reply ends it or the session rests on it
 * and it is listed. A start of the session holds none of that: a lay
 * of the harness restarts every host, and lays go on through the
 * person's absences, so the ask the absence kept was lost at the very
 * start that came while it waited. The log still says it: the entry
 * a send-back that named it left ({@link EARLIER_ASK_ENTRY}, `away`),
 * with nothing after it that judged or ended it.
 *
 * So a start reads its log for that ask and takes it up. While its
 * person is away the session rests on it as it starts, so it is
 * listed, as of when its reply ended, and the session is told. Where
 * they are back it is one their absence ended on, and waits for the
 * session's next run to be judged as it settles, as an earlier
 * reply's ask is: nothing is listed as a session starts with them
 * here.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { isAway } from "../../lib/internal/away/state.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { askIn } from "./asking.ts";
import { TAKEN_BACK_ENTRY } from "./carry-on.ts";
import { type AbsentJudge, type HereWants, judgeAbsent } from "./here.ts";
import {
	combine,
	type EarlierAsk,
	earlierAskOf,
	NOTHING_RUN,
	type RunSummary,
	summarize,
} from "./keep-going.ts";
import { AWAY_ENTRY, isAwaySnapshot } from "./lifecycle.ts";
import {
	type CarriedAsk,
	EARLIER_ASK_ENTRY,
	restsAskingText,
	type SettleFirstMemory,
} from "./settle-first.ts";

/** What a start takes of the session to take a kept ask up. */
type StartHere = Pick<
	HereWants,
	"restore" | "asksAnew" | "earlier" | "earlierBlocked" | "settled"
>;

/** What the log says of a kept ask once it was judged. */
const JUDGED: readonly string[] = [
	"raised",
	"stood",
	"told",
	"sent-back",
	"weighed-at-return",
	"at-return",
] satisfies readonly CarriedAsk["did"][];

/** What `entry` holds where it is a log entry named `name`. */
function custom(entry: unknown, name: string): unknown {
	const named =
		isRecord(entry) && entry.type === "custom" && entry.customType === name;
	return named ? entry.data : undefined;
}

/** What `entry` says was done with an ask, where it says so. */
function didOf(entry: unknown): string | undefined {
	const data = custom(entry, EARLIER_ASK_ENTRY);
	return isRecord(data) && typeof data.did === "string" ? data.did : undefined;
}

/** Whether `entry` says a kept ask was judged, taken back, or its absence over. */
function closes(entry: unknown): boolean {
	const did = didOf(entry);
	if (did !== undefined && JUDGED.includes(did)) return true;
	if (custom(entry, TAKEN_BACK_ENTRY) !== undefined) return true;
	// The session saw them return, and judged what it kept then.
	const state = custom(entry, AWAY_ENTRY);
	return isAwaySnapshot(state) && state.since === undefined;
}

/** The replies among `entries`, as pi's messages hold them. */
function replies(entries: readonly unknown[]): unknown[] {
	return entries.flatMap((entry) =>
		isRecord(entry) && entry.type === "message" ? [entry.message] : [],
	);
}

/**
 * The ask `entries`, a session's log, say an absence kept that
 * nothing since judged or ended: the newest a send-back named, with
 * no entry after it that {@link closes} it and no reply after it
 * that ended or replaced it, as a settling reads its replies
 * (keep-going.ts). Its reply is the one in the log that asks on its
 * line, and its line alone where the log holds that reply no more.
 */
export function forgottenAsk(
	entries: readonly unknown[],
): EarlierAsk | undefined {
	let at = entries.length - 1;
	while (at >= 0 && didOf(entries[at]) !== "away") at -= 1;
	const kept = custom(entries[at], EARLIER_ASK_ENTRY);
	if (!isRecord(kept) || typeof kept.asked !== "string") return undefined;
	const endedAt = Date.parse(String(kept.endedAt));
	const after = entries.slice(at + 1);
	if (!Number.isFinite(endedAt) || after.some(closes)) return undefined;
	const asked = replies(entries.slice(0, at))
		.map((message) => summarize([message], endedAt).lastText)
		.reverse()
		.find((text) => askIn(text) === kept.asked);
	const lastText = asked ?? `Needs you: ${kept.asked}`;
	const since = { ...NOTHING_RUN, earlierAsk: { lastText, endedAt } };
	return earlierAskOf(summarize(replies(after), endedAt, since));
}

/**
 * The ask a starting session's log says an absence kept. Read
 * before the start follows the machine's word: a return it hears
 * of then is said in the log at once, which reads from there on as
 * the session having judged what it kept ({@link forgottenAsk}).
 */
export function keptBeforeStart(ctx: ExtensionContext): EarlierAsk | undefined {
	try {
		return forgottenAsk(ctx.sessionManager.getBranch());
	} catch {
		// No history to read: it kept no ask.
		return undefined;
	}
}

/**
 * A session somebody reads starts: take up what its file says still
 * stands, and `ask`, the one its log said an absence kept. With its person
 * away it is listed, as a session resting on it in their absence
 * is, and the session told. With them back, nothing is listed: it
 * rides `run` as an earlier reply's ask, to be judged as the
 * session's next run settles. Answers `run`.
 */
export function takeUpAtStart(
	here: StartHere,
	ctx: ExtensionContext,
	run: RunSummary,
	by: AbsentJudge,
	_memory: SettleFirstMemory,
	ask: EarlierAsk | undefined,
): RunSummary {
	here.restore();
	if (ask === undefined) return run;
	if (!isAway()) {
		const kept: EarlierAsk = { ...ask, absent: true };
		return combine({ ...NOTHING_RUN, earlierAsk: kept }, run);
	}
	judgeAbsent(here, ctx, { kind: "quiet", ask }, by);
	by.tell(restsAskingText(askIn(ask.lastText) ?? ""));
	return run;
}
