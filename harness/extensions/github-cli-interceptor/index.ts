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
 * once (lib/internal/session/merge-faults.ts).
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
	// failed, each of which the shell lets through once. In memory
	// alone, so only the tool's own word opens the road.
	const faults: FaultedMerge[] = [];
	onMergeFaulted(pi.events, (fault) => {
		// One a change, the newest: a merge that failed twice goes through once.
		const same = faults.findIndex(
			(one) =>
				one.number === fault.number &&
				one.owner === fault.owner &&
				one.repo === fault.repo,
		);
		if (same >= 0) faults.splice(same, 1);
		faults.push(fault);
		if (faults.length > MOST_FAULTS) faults.shift();
	});
	pi.on(
		"tool_call",
		async (event): Promise<ToolCallEventResult | undefined> => {
			if (!isToolCallEventType("bash", event)) return;

			const reason = checkGithubCli(event.input.command, faults);
			const taken = reason
				? undefined
				: mergeByFaultRoad(event.input.command, faults);
			if (taken) {
				// Once: the road goes as it is taken, whatever comes of the
				// command, and a merge that fails again opens it again.
				faults.splice(faults.indexOf(taken), 1);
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
