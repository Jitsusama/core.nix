/**
 * A guard that asks an approval, declared as a case's gate needs it:
 * by its name alone, blocking where nothing says otherwise. A file's
 * cases can have it declared for each of them, with what it reports
 * kept.
 */

import { afterEach, beforeEach, vi } from "vitest";
import { declareGuard } from "../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { resetUnanswered } from "../../../lib/guardian/unanswered.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";

/** Declare `name` as a guard that asks the person an approval. */
export function declareApproval(name: string): void {
	declareGuard({
		name,
		class: "approval",
		description: "",
		defaultMode: "block",
	});
}

/**
 * Declares `guard` afresh for each case of the file that calls it, in
 * a session no worker's socket serves, and answers what the guard
 * reported in the case that runs, newest last. What stood unanswered
 * and away mode are put back as each case ends.
 */
export function reportsEachCase(guard: string): readonly GuardReport[] {
	const reports: GuardReport[] = [];
	beforeEach(() => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		reports.length = 0;
		setGuardReportSink((report) => reports.push(report));
		declareApproval(guard);
	});
	afterEach(() => {
		vi.unstubAllEnvs();
		setGuardReportSink(undefined);
		resetUnanswered();
		resetAway();
	});
	return reports;
}
