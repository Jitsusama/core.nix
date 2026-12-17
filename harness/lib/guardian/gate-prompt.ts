/**
 * A guard's gate put to its person, wherever they read the session.
 *
 * On pi's screen a gate is a panel: its guard shows what the call
 * would do, Enter lets it run and a key of the panel's stops it. A
 * session its host bound with no screen of pi's
 * (lib/internal/session/no-screen.ts) has a person all the same, at a
 * window that reads the session from its machine's node, and until 17
 * December a gate there could not reach them: one refused its call
 * saying it could not ask, the others let theirs through and reported
 * what they would have shown.
 *
 * So there the gate is said as an approval (lib/ui/panel/panel-said.ts):
 * the session's want, risen at once since no panel can be answered
 * first, with going ahead and each of the panel's own actions as its
 * choices, the guard's own words for what the call does, and the panel
 * whole. One call is one raising; made again after it was taken back
 * it is another, never the first put back. Its answer comes by the
 * want's id, naming that raising, and is taken only where the node
 * vouched it was given at a window of the person's own
 * (approval-vouch.ts). Nobody
 * answering, it is taken back as a panel is and its call refused
 * (unanswered.ts), never let through.
 *
 * Each rise and each answer is a guard's report (report.ts), so the
 * transcript that window shows says what was asked and what became of
 * it, and the tally counts them: `asked`, then `approved` or
 * `rejected`, or `unanswered` where it was taken back. One with none
 * after it ended with its turn or its session.
 *
 * Anywhere else it is `promptSingle`'s to show or to answer as
 * cancelled, as before. Only a gate that calls this is said: a write
 * in the person's name still refuses where it can't be shown
 * (`unattendedRefusal`).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { drawsNothing } from "../internal/session/no-screen.ts";
import { approvalSaid } from "../ui/panel/panel-said.ts";
import { promptSingle } from "../ui/panel.ts";
import { ENTER_ACTION } from "../ui/prompt/prompt-single.ts";
import type { PromptResult, SinglePromptConfig } from "../ui/types.ts";
import { reportGuard } from "./report.ts";

/** What a guard says of its gate: itself, the gate's title and what it shows. */
export interface GuardGate {
	/** The guard's declared name, which its reports are filed under. */
	readonly guard: string;
	/** What the approval is titled, as the guard's reports title it. */
	readonly title: string;
	/** What the gate shows, as markdown, made only where it is said. */
	readonly body?: (() => string) | undefined;
}

/**
 * Put `gate` to the session's person: its `panel` on pi's screen where
 * there is one, and said as an approval where the session was bound
 * with none, which reports that it asked and what its person answered.
 * With no interface for another reason it answers as cancelled.
 */
export async function promptGate(
	ctx: ExtensionContext,
	gate: GuardGate,
	panel: SinglePromptConfig,
): Promise<PromptResult | null> {
	if (ctx.hasUI || !drawsNothing(ctx)) return promptSingle(ctx, panel);
	const body = gate.body?.();
	const { guard, title } = gate;
	reportGuard({ guard, kind: "asked", title, ...(body ? { body } : {}) });
	const result = await approvalSaid(
		ctx,
		{ ...panel, want: { kind: "approval", said: title } },
		body,
	);
	if (result?.type === "action") {
		const kind = result.key === ENTER_ACTION ? "approved" : "rejected";
		reportGuard({ guard, kind, title });
	}
	return result;
}
