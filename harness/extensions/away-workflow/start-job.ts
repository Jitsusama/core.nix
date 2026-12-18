/**
 * How away mode starts a turn of its own: as a job whose summary the
 * job workflow says, since only that host starts a turn from rest.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { findJobHost, type Job } from "../../lib/jobs/index.ts";

/**
 * A starter of jobs on `pi`: each a job whose summary will start the
 * next turn once it is finished, or nothing, said to the session
 * `latest` gives, when no job host is loaded.
 */
export function jobStarter(
	pi: ExtensionAPI,
	latest: () => ExtensionContext | undefined,
): (kind: string, label: string) => Job | undefined {
	return (kind, label) => {
		const host = findJobHost(pi.events);
		if (!host) {
			latest()?.ui.notify(
				"Away mode cannot send the run back to work: job-workflow is not loaded.",
				"warning",
			);
			return undefined;
		}
		return host.start({ kind, label });
	};
}
