/**
 * A session at its window with a guard that asks an approval, as the
 * cases of a panel left unanswered start one: a desk's session on a
 * clock the case moves, its person's lines listened for and its
 * window's keys watched, settling what stands unanswered.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { vi } from "vitest";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	settleUnanswered,
} from "../../../lib/guardian/unanswered.ts";
import { hearLines, resetAway } from "../../../lib/internal/away/state.ts";
import { watchKeys } from "../../../lib/ui/dock.ts";
import { declareApproval } from "./declared-approval.ts";

/** What the terminal sends a session's window. */
export type HeardInWindow = (data: string) => unknown;

/**
 * Start the session under `guard` with its clock at `at`, giving
 * `hears` what the terminal would send its window through, and answer
 * what ends it.
 */
export function watchedSession(
	guard: string,
	at: number,
	hears: (heard: HeardInWindow) => void = () => {},
): () => void {
	vi.useFakeTimers();
	vi.setSystemTime(at);
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	resetAway();
	setGuardReportSink(() => {});
	declareApproval(guard);
	// As away mode and the panel lifecycle do at a session's start.
	hearLines();
	const unwatch = watchKeys(
		{
			hasUI: true,
			ui: {
				onTerminalInput: (heard: HeardInWindow) => {
					hears(heard);
					return () => {};
				},
			},
		} as unknown as ExtensionContext,
		settleUnanswered,
	);
	return () => {
		unwatch();
		vi.useRealTimers();
		vi.unstubAllEnvs();
		setGuardReportSink(undefined);
		resetUnanswered();
		resetAway();
	};
}
