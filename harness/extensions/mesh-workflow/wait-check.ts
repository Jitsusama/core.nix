/**
 * A check nothing else judges, judged by the session that wrote it.
 */

import type { Sandbox } from "../../lib/internal/sandbox/sandbox.ts";
import type { Verdict, WaitingItem } from "../../lib/mesh/waiting.ts";
import type { Waiting } from "./wait.ts";

/** Runs one check as a command of its session's: whether it succeeded. */
export type RunsCheck = (check: string) => Promise<boolean>;

/** A check its own session judges, and the verdict it gives once it passes. */
export interface OwnCheck {
	readonly id: string;
	readonly state: Verdict["state"];
	readonly check: string;
}

/** The checks of `held` that `session` judges itself. A stub. */
export function ownChecks(
	_held: readonly WaitingItem[],
	_session: string,
	_daemon: boolean,
): OwnCheck[] {
	return [];
}

/** A look that judges this session's own checks. A stub. */
export function judgingOwn(
	_waiting: Waiting,
	_runs: RunsCheck,
	_now: () => Date = () => new Date(),
): () => Promise<void> {
	return async () => {};
}

/** What runs a check as a command of `place`'s session. A stub. */
export function sessionCheck(
	_place: { readonly session: string; readonly cwd: string },
	_sandbox: () => Sandbox,
	_clockMs = 90_000,
): RunsCheck {
	return async () => false;
}
