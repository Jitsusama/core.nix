/**
 * A check nothing else judges, judged by the session that wrote it.
 *
 * The desktop's daemon runs an item's check as the person, and refuses
 * a fenced session's rather than let it out of its fence; a machine
 * with no desktop has no daemon at all. So a session runs its own
 * checks wherever nothing else does, paced as the daemon paces its
 * own: as it starts and as each run of it ends, and between those on
 * its settle clock, after one tick and doubling to ten while a check
 * keeps failing. Each runs where the session's own commands run: in
 * its own fence, its conversation's environment and its ssh guard,
 * with no turn of the agent's. One that passes is written as the
 * verdict the daemon would have written, so what settles an item is
 * one path whoever judged it.
 *
 * A check written inside a fence runs only inside one. An item's
 * owner moves to the session that takes its quest up, and a check
 * stays the words of the session that wrote it, so an unfenced
 * session runs no check a fenced one wrote; nothing judges that item
 * until it is said again or the person says it is done.
 *
 * Not held: a check is no tool call, so no hook a command of the
 * agent's meets reads it, as none reads one the daemon runs. Its
 * clock kills its process group, so what left the group runs on
 * outside a fence that ends it. One that reads as heavy work waits
 * its turn in the machine's queue inside its clock. And one that
 * can't be run reads as not done, with nothing said of why.
 */

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { sessionEnv } from "../../../lib/core/session/env.ts";
import { commandWrapFor } from "../../../lib/internal/fence/fence-mac-command.ts";
import { placedCommand } from "../../../lib/internal/priority/place.ts";
import { processGlobal } from "../../../lib/internal/process/process-global.ts";
import type { Sandbox } from "../../../lib/internal/sandbox/sandbox.ts";
import {
	FENCE_TEXT,
	RUN_FENCE_TEXT,
} from "../../../lib/internal/sandbox/sandbox-shell.ts";
import {
	offeredShellEnvironment,
	WITHOUT_INTERACTION,
} from "../../../lib/internal/shell/environment.ts";
import { shellHere } from "../../../lib/internal/shell/shell-here.ts";
import {
	guardedEnvironment,
	readSshGuard,
	type SshGuard,
} from "../../../lib/internal/shell/ssh-guard.ts";
import {
	applyVerdicts,
	type Owner,
	type Verdict,
	verdictsFile,
	type WaitingItem,
	waitingOf,
	waitingOff,
} from "../../../lib/mesh/waiting.ts";
import type { Waiting } from "../wait.ts";

/** How long a check may run, as mesh_wait says of one. */
const CHECK_CLOCK_MS = 90_000;

/** The most ticks between two looks at a check that keeps failing. */
const MOST_TICKS = 10;

/**
 * Runs one check as a command of its session's: whether it succeeded.
 * It ends the check, as not passed, once `ending` says its session did.
 */
export type RunsCheck = (
	check: string,
	ending?: AbortSignal,
) => Promise<boolean>;

/** A session as it judges: its owner's mark and its fence, by name. */
type Judge = Owner & { readonly fence?: string };

/** A check its own session judges, and the verdict it gives once it passes. */
interface OwnCheck {
	readonly id: string;
	readonly state: Verdict["state"];
	readonly check: string;
}

/**
 * The checks of `held` that `judge` judges itself, in the file's
 * order: those of the items it owns, all of them where no `daemon`
 * judges, and only a fenced owner's where one does, since the daemon
 * refuses those. A fenced owner's are its own only where it is fenced
 * itself: the mark stays on an item an unfenced session took up, whose
 * check a fenced session wrote. An item not yet ready is asked whether
 * it is done first, and whether it is ready after.
 */
export function ownChecks(
	held: readonly WaitingItem[],
	judge: Judge,
	daemon: boolean,
): OwnCheck[] {
	return held.flatMap((one): OwnCheck[] => {
		if (one.owner?.session !== judge.session) return [];
		const fenced = one.owner.sandbox === "strict";
		if (fenced ? judge.sandbox !== "strict" : daemon) return [];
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
	 * changed what waits. A look asked while one runs, by this load of
	 * the session or another, runs once that one has ended. One whose
	 * quest was put down, or whose session ended, runs no further check
	 * and writes nothing.
	 */
	look(runs: RunsCheck): Promise<boolean>;
	/**
	 * Judge them if it is time, as its clock ticks: at the first tick
	 * after a look, then after two more, four, eight, and each ten.
	 */
	tick(runs: RunsCheck): Promise<boolean>;
	/** End the look under way, as its session ends: no check runs on. */
	end(): void;
}

/** A look under way, and the one asked for while it runs. */
interface Looking {
	again?: () => void;
}

/**
 * The looks under way in this process, by folder and session: a
 * reload loads this code again beside a look the load before began.
 */
const looks = () =>
	processGlobal("pi:mesh:own-checks:v1", () => new Map<string, Looking>());

/** What judges `waiting`'s session's own checks. */
export function judgingOwn(
	waiting: Waiting,
	now: () => Date = () => new Date(),
): OwnJudging {
	// Ticks to wait before the next look, and those gone since the last.
	let gap = 1;
	let since = 0;
	const keyOf = (owner: Owner) => `${waiting.folder}\n${owner.session}`;
	const look = async (runs: RunsCheck): Promise<boolean> => {
		const quest = waiting.quest();
		const owner = waiting.owner?.();
		if (!quest || !owner) return false;
		const under = looks().get(keyOf(owner));
		if (under) {
			under.again = () => void look(runs);
			return false;
		}
		const mine: Looking = {};
		looks().set(keyOf(owner), mine);
		const stands = () =>
			waiting.quest() === quest && waiting.owner?.()?.session === owner.session;
		try {
			const daemon = existsSync(verdictsFile(waiting.folder));
			// Off the thread: a host ticks this for every conversation.
			const held = await waitingOff(waiting.folder, quest);
			const passed: OwnCheck[] = [];
			for (const one of ownChecks(held, owner, daemon)) {
				if (!stands()) return false;
				// Found done, it needn't be found ready too.
				if (passed.some((found) => found.id === one.id)) continue;
				// One that can't be run isn't done, and the rest are still asked.
				if (await runs(one.check).catch(() => false)) passed.push(one);
			}
			if (passed.length === 0 || !stands()) return false;
			const apply = () => {
				// Only an item that still asks what was run: one said again
				// while its check ran, or taken by another session, waits.
				const still = ownChecks(
					waitingOf(waiting.folder, quest),
					owner,
					daemon,
				);
				const found = new Map<string, Verdict>(
					passed
						.filter((one) =>
							still.some(
								(asked) =>
									asked.id === one.id &&
									asked.state === one.state &&
									asked.check === one.check,
							),
						)
						.map((one) => [
							`${quest}:${one.id}`,
							{ state: one.state, at: now().toISOString() },
						]),
				);
				return applyVerdicts(waiting.folder, quest, found, now());
			};
			const applied = waiting.locked ? waiting.locked(quest, apply) : apply();
			return applied.changed;
		} catch {
			// A file being replaced: the next look reads it whole.
			return false;
		} finally {
			looks().delete(keyOf(owner));
			mine.again?.();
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
			const owner = waiting.owner?.();
			if (owner && looks().has(keyOf(owner))) return false;
			since += 1;
			if (since < gap) return false;
			since = 0;
			gap = Math.min(gap * 2, MOST_TICKS);
			return look(runs);
		},
		end() {
			// Nothing yet: the cases that want it fail.
		},
	};
}

/**
 * The ssh guard as each read finds it, read after the one before: a
 * node that doesn't answer keeps the machines the last read named, as
 * the guard the session's commands run under does.
 */
export function rememberedGuard(
	read: (before?: SshGuard) => Promise<SshGuard> = readSshGuard,
): () => Promise<SshGuard> {
	let last: SshGuard | undefined;
	return async () => {
		last = await read(last);
		return last;
	};
}

/**
 * What runs a check where `place`'s session's commands run: from its
 * conversation's environment with what is offered to its commands and
 * nothing asked on the person's screen, under `guard`, inside
 * `sandbox`, placed as its shell places a command, and killed at its
 * clock with its process group. A fence that can't be laid, or a
 * guard that can't be read, runs nothing.
 */
export function sessionCheck(
	place: { readonly session: string; readonly cwd: string },
	sandbox: () => Sandbox,
	{
		guard,
		clockMs = CHECK_CLOCK_MS,
	}: { guard: () => Promise<SshGuard>; clockMs?: number },
): RunsCheck {
	return async (check) => {
		const drawn = sandbox();
		if (drawn.kind === "refused") return false;
		const read = await guard().catch(() => undefined);
		if (!read) return false;
		const env = guardedEnvironment(
			{
				...sessionEnv(place.session).snapshot(),
				...offeredShellEnvironment(place.session),
				...WITHOUT_INTERACTION,
				PI_SESSION_ID: place.session,
			},
			read,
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
 * Whether `text` ends 0, run with exactly `env` in a group of its own,
 * nothing of it read, and that group killed at its clock. The shell is
 * the one the session's commands start in, found as they find it and
 * never by the `PATH` of `env`, which holds folders a fenced command
 * can write: this shell lays the fence. The text goes in a variable,
 * since a fence's can hold a token.
 */
function succeeds(
	text: string,
	env: NodeJS.ProcessEnv,
	{ cwd, clockMs }: { cwd: string; clockMs: number },
): Promise<boolean> {
	return new Promise((done) => {
		const { shell, args } = shellHere();
		const child = spawn(shell, [...args, RUN_FENCE_TEXT], {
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
