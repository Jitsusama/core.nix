/**
 * GitHub CLI Interceptor Extension
 *
 * Enforces the github-cli-convention skill's formatting rules
 * for gh pr/issue commands: an inline body goes through
 * `--body-file -` with a quoted heredoc, which the shell cannot
 * mangle. A body in a file and labels on a create go up as
 * written.
 *
 * A merge typed in the shell is sent to `review_offer merge`, but for
 * one that tool was making when it failed, which goes through here
 * once, in the minutes after (lib/internal/session/merge-faults.ts).
 *
 * Block messages say the form to use instead.
 */

import {
	type ExtensionAPI,
	isToolCallEventType,
	type ToolCallEventResult,
} from "@earendil-works/pi-coding-agent";
import {
	checkGithubCli,
	FAULT_ROAD_MS,
	type FaultedMerge,
	mergeByFaultRoad,
} from "../../lib/core/github-cli/index.ts";
import { refusalUnder } from "../../lib/guardian/apply.ts";
import { declareGuards, GUARDS } from "../../lib/internal/guardian/guards.ts";
import {
	onMergeFaulted,
	sayFaultRoadTaken,
} from "../../lib/internal/session/merge-faults.ts";

/** The most faulted merges kept at once, the oldest let go first. */
const MOST_FAULTS = 8;

export default function githubCliInterceptor(pi: ExtensionAPI) {
	declareGuards(GUARDS.githubCli);
	// The merges review_offer was making in this session when it
	// failed, each of which the shell lets through once, with when
	// the tool said so, since the road closes FAULT_ROAD_MS after. In
	// memory alone, so only the tool's own word opens the road.
	const faults: { readonly fault: FaultedMerge; readonly at: number }[] = [];
	onMergeFaulted(pi.events, (fault) => {
		// One a change, the newest: a merge that failed twice goes through once.
		const same = faults.findIndex(
			({ fault: one }) =>
				one.number === fault.number &&
				one.owner === fault.owner &&
				one.repo === fault.repo,
		);
		if (same >= 0) faults.splice(same, 1);
		faults.push({ fault, at: Date.now() });
		if (faults.length > MOST_FAULTS) faults.shift();
	});
	pi.on(
		"tool_call",
		async (event): Promise<ToolCallEventResult | undefined> => {
			if (!isToolCallEventType("bash", event)) return;

			// A fault past its minutes opens nothing, and is kept so its
			// merge typed late is told why and sent back to the tool.
			const now = Date.now();
			const within = (open: boolean) =>
				faults
					.filter(({ at }) => now - at <= FAULT_ROAD_MS === open)
					.map(({ fault }) => fault);
			const standing = within(true);
			const reason = checkGithubCli(
				event.input.command,
				standing,
				within(false),
			);
			const taken = reason
				? undefined
				: mergeByFaultRoad(event.input.command, standing);
			if (taken) {
				// Once: letting it through spends it, whatever comes of the
				// command, and a merge that fails again opens it again.
				faults.splice(
					faults.findIndex(({ fault }) => fault === taken),
					1,
				);
				sayFaultRoadTaken(pi.events, taken);
			}
			return refusalUnder(
				GUARDS.githubCli.name,
				reason ? { block: true, reason } : undefined,
				"gh command shape",
			);
		},
	);
}
