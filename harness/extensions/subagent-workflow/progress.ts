/**
 * Fleet progress reporter contract.
 *
 * The `subagent` tool fans N pi processes out concurrently;
 * without live feedback the user stares at dead air. This
 * observer mirrors pr-workflow's `CouncilProgress` shape
 * without the finding-specific fields, since the fleet doesn't
 * count findings, it just tracks subagent lifecycle, live
 * tool activity, and final usage.
 *
 * Production wiring (in `progress-render.ts`) pushes
 * snapshots into pi's status line and a focused prompt
 * panel; tests use an array-backed fake to assert
 * observability without driving a TUI.
 *
 * Every observer method is best-effort: errors thrown
 * inside callbacks must never take down a live fleet run.
 */

import type {
	SubagentSpec,
	SubagentUsage,
} from "../../lib/subagent/subagent.ts";

/** Per-subagent lifecycle state surfaced to the UI. */
export type FleetProgressState =
	| "pending"
	| "running"
	| "complete"
	| "cancelled"
	| "failed";

/** Snapshot of a single subagent's lifecycle. */
export interface FleetProgressEntry {
	readonly spec: SubagentSpec;
	readonly state: FleetProgressState;
	/** Warnings reported by the engine or parser. */
	readonly warnings: readonly string[];
	/** Error message when state is `failed`. Empty otherwise. */
	readonly error: string;
	/**
	 * Short live-activity hint while `state` is
	 * `running` (e.g. "reading task.go", "running
	 * bash..."). Empty when no activity has been reported
	 * or after the subagent settles.
	 */
	readonly activity: string;
	/** Usage from the final message_end event, when present. */
	readonly usage?: SubagentUsage;
}

/** Completed subagent payload. */
export interface FleetProgressCompletion {
	readonly subagentId: string;
	readonly warnings: readonly string[];
	readonly usage?: SubagentUsage;
}

/** Observer notified as subagents progress. */
export interface FleetProgress {
	/**
	 * Called once at the start of a run with the full
	 * roster, all in `pending` state. The reporter can
	 * use this to size the widget.
	 */
	start(entries: readonly FleetProgressEntry[]): void;

	/** A subagent has begun dispatch (subprocess spawned). */
	subagentStarted(subagentId: string): void;

	/**
	 * Mid-flight activity hint. Fires when the subagent
	 * calls a tool worth surfacing (file read, bash,
	 * grep). The orchestrator decides what counts; the
	 * reporter just renders the latest one.
	 */
	subagentActivity?(subagentId: string, activity: string): void;

	/** A subagent has finished successfully. */
	subagentCompleted(subagentId: string, output: FleetProgressCompletion): void;

	/** A subagent was cancelled by the user. */
	subagentCancelled?(subagentId: string): void;

	/** A subagent's dispatch threw. */
	subagentFailed(subagentId: string, error: string): void;

	/** All subagents have settled; orchestrator is wrapping up. */
	finish(): void;
}

/**
 * Run an observer notification safely. Errors thrown
 * inside the callback are caught and surfaced as warnings
 * so a broken reporter never takes down the run.
 */
export function safelyNotify(
	fn: () => void,
	tag: string,
	warnings: string[],
): void {
	try {
		fn();
	} catch (err) {
		const message = err instanceof Error ? err.message : String(err);
		warnings.push(`Progress reporter ${tag} failed: ${message}`);
	}
}

/** No-op reporter; used when the caller doesn't supply one. */
export const NULL_FLEET_PROGRESS: FleetProgress = {
	start() {},
	subagentStarted() {},
	subagentActivity() {},
	subagentCompleted() {},
	subagentCancelled() {},
	subagentFailed() {},
	finish() {},
};
