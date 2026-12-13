/**
 * A check nothing else judges, judged by the session that wrote it.
 *
 * The desktop's daemon runs an item's check as the person, and refuses
 * a fenced session's rather than let it out of its fence; a machine
 * with no desktop has no daemon at all. So a session runs its own
 * checks wherever nothing else does, paced as the daemon paces its
 * own: as it starts and as each run of it ends, and between those on
 * its settle clock, after one tick and doubling to ten while a check
 * keeps failing. Each runs as one of the session's own commands, in
 * its own fence and its conversation's environment, with no turn of
 * the agent's. One that passes is written as the verdict the daemon
 * would have written, so what settles an item is one path whoever
 * judged it.
 */

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { sessionEnv } from "../../../lib/core/session/env.ts";
import { commandWrapFor } from "../../../lib/internal/fence/fence-mac-command.ts";
import { placedCommand } from "../../../lib/internal/priority/place.ts";
import type { Sandbox } from "../../../lib/internal/sandbox/sandbox.ts";
import {
	FENCE_TEXT,
	RUN_FENCE_TEXT,
} from "../../../lib/internal/sandbox/sandbox-shell.ts";
import { offeredShellEnvironment } from "../../../lib/internal/shell/environment.ts";
import {
	guardedEnvironment,
	readSshGuard,
} from "../../../lib/internal/shell/ssh-guard.ts";
import {
	applyVerdicts,
	type Verdict,
	verdictsFile,
	type WaitingItem,
	waitingOff,
} from "../../../lib/mesh/waiting.ts";
import type { Waiting } from "../wait.ts";

/** How long a check may run, as mesh_wait says of one. */
const CHECK_CLOCK_MS = 90_000;

/** The most ticks between two looks at a check that keeps failing. */
const MOST_TICKS = 10;

/** Runs one check as a command of its session's: whether it succeeded. */
export type RunsCheck = (check: string) => Promise<boolean>;

/** A check its own session judges, and the verdict it gives once it passes. */
interface OwnCheck {
	readonly id: string;
	readonly state: Verdict["state"];
	readonly check: string;
}

/**
 * The checks of `held` that `session` judges itself, in the file's
 * order: those of the items it raised, all of them where no `daemon`
 * judges, and only a fenced session's where one does, since the daemon
 * refuses those. An item not yet ready is asked whether it is done
 * first, and whether it is ready after.
 */
export function ownChecks(
	held: readonly WaitingItem[],
	session: string,
	daemon: boolean,
): OwnCheck[] {
	return held.flatMap((one): OwnCheck[] => {
		if (one.owner?.session !== session) return [];
		if (daemon && one.owner.sandbox !== "strict") return [];
		const { id, doneWhen, readyWhen } = one;
		return [
			...("check" in doneWhen
				? [{ id, state: "done" as const, check: doneWhen.check }]
				: []),
			...(!one.ready && readyWhen && "check" in readyWhen
				? [{ id, state: "ready" as const, check: readyWhen.check }]
				: []),
		];
	});
}

/** A session's own checks, judged at its events and on its clock. */
export interface OwnJudging {
	/**
	 * Judge them now, as a session starts or a run of it ends, one at a
	 * time, and write what passed into its quest's file: whether that
	 * changed what waits. A look asked while one runs does nothing, and
	 * one whose quest was put down while its checks ran writes nothing.
	 */
	look(runs: RunsCheck): Promise<boolean>;
	/**
	 * Judge them if it is time, as its clock ticks: at the first tick
	 * after a look, then after two more, four, eight, and each ten.
	 */
	tick(runs: RunsCheck): Promise<boolean>;
}

/** What judges `waiting`'s session's own checks. */
export function judgingOwn(
	waiting: Waiting,
	now: () => Date = () => new Date(),
): OwnJudging {
	let looking = false;
	// Ticks to wait before the next look, and those gone since the last.
	let gap = 1;
	let since = 0;
	const look = async (runs: RunsCheck) => {
		const quest = waiting.quest();
		const owner = waiting.owner?.();
		if (!quest || !owner || looking) return false;
		looking = true;
		try {
			const daemon = existsSync(verdictsFile(waiting.folder));
			// Off the thread: a host ticks this for every conversation.
			const held = await waitingOff(waiting.folder, quest);
			const found = new Map<string, Verdict>();
			for (const one of ownChecks(held, owner.session, daemon)) {
				const key = `${quest}:${one.id}`;
				// Found done, it needn't be found ready too.
				if (found.get(key)?.state === "done") continue;
				if (await runs(one.check)) {
					found.set(key, { state: one.state, at: now().toISOString() });
				}
			}
			if (found.size === 0 || waiting.quest() !== quest) return false;
			const apply = () => applyVerdicts(waiting.folder, quest, found, now());
			const applied = waiting.locked ? waiting.locked(quest, apply) : apply();
			return applied.changed;
		} catch {
			// A file being replaced: the next look reads it whole.
			return false;
		} finally {
			looking = false;
		}
	};
	return {
		look(runs) {
			gap = 1;
			since = 0;
			return look(runs);
		},
		async tick(runs) {
			// A tick during a look is none: its turn isn't spent unrun.
			if (looking) return false;
			since += 1;
			if (since < gap) return false;
			since = 0;
			gap = Math.min(gap * 2, MOST_TICKS);
			return look(runs);
		},
	};
}

/**
 * What runs a check as a command of `place`'s session: from its
 * conversation's environment with what is offered to its commands, the
 * ssh guard as it stands, inside `sandbox`, placed as its shell places
 * a command, and stopped at its clock with all it started. That
 * environment already asks nothing on the person's screen, as every
 * command of the session's. A fence that can't be laid, or a guard
 * that can't be read, runs nothing.
 */
export function sessionCheck(
	place: { readonly session: string; readonly cwd: string },
	sandbox: () => Sandbox,
	clockMs = CHECK_CLOCK_MS,
): RunsCheck {
	return async (check) => {
		const drawn = sandbox();
		if (drawn.kind === "refused") return false;
		const guard = await readSshGuard().catch(() => undefined);
		if (!guard) return false;
		const env = guardedEnvironment(
			{
				...sessionEnv(place.session).snapshot(),
				...offeredShellEnvironment(place.session),
				PI_SESSION_ID: place.session,
			},
			guard,
			drawn.kind === "seatbelt" ? drawn.asked : drawn.kind,
		);
		const wrap = commandWrapFor(drawn, { cwd: place.cwd, env }, homedir());
		return succeeds(placedCommand(check, place.cwd, wrap), env, {
			cwd: place.cwd,
			clockMs,
		});
	};
}

/**
 * Whether `text` ends 0, run by bash with exactly `env` in a group of
 * its own, nothing of it read, and killed whole at its clock. The text
 * goes in a variable, since a fence's can hold a token.
 */
function succeeds(
	text: string,
	env: NodeJS.ProcessEnv,
	{ cwd, clockMs }: { cwd: string; clockMs: number },
): Promise<boolean> {
	return new Promise((done) => {
		const child = spawn("bash", ["-c", RUN_FENCE_TEXT], {
			cwd,
			env: { ...env, [FENCE_TEXT]: text },
			detached: true,
			stdio: "ignore",
		});
		const clock = setTimeout(() => {
			try {
				if (child.pid) process.kill(-child.pid, "SIGKILL");
			} catch {
				// It ended as its clock ran out.
			}
		}, clockMs);
		clock.unref();
		const ended = (passed: boolean) => {
			clearTimeout(clock);
			done(passed);
		};
		child.once("error", () => ended(false));
		child.once("close", (code) => ended(code === 0));
	});
}
