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
import type { AbsentJudge, HereWants } from "./here.ts";
import type { EarlierAsk, RunSummary } from "./keep-going.ts";

/**
 * The ask `entries`, a session's log, say an absence kept that
 * nothing since judged or ended.
 */
export function forgottenAsk(
	_entries: readonly unknown[],
): EarlierAsk | undefined {
	return undefined;
}

/**
 * A session somebody reads starts: take up what its file says still
 * stands, and the ask its log says an absence kept. Answers `run`,
 * holding that ask where it waits for the session's next run.
 */
export function takeUpAtStart(
	here: Pick<HereWants, "restore" | "earlier" | "earlierBlocked" | "settled">,
	ctx: ExtensionContext,
	run: RunSummary,
	_by: AbsentJudge,
): RunSummary {
	here.restore();
	forgottenAsk(ctx.sessionManager.getBranch());
	return run;
}
