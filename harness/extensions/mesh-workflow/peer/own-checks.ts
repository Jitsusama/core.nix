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
 * A session runs only a check it wrote, in the fence it wrote it in.
 * An item's owner moves to the session that takes its quest up, and
 * a check stays the words of the session that wrote it, which
 * mesh_wait marks on the item with its fence by name. So a session
 * runs no check of an item it took up, wrote in another fence or
 * finds unmarked; nothing judges that item until its owner says it
 * again or the person says it is done.
 *
 * A check ends with its session: the one under way is killed with
 * its process group as the session shuts down, and no other starts.
 *
 * A signal its session hears itself (own-signals.ts) is judged in
 * the same looks, where the session has what hears one: it is no
 * command, so it is asked of whichever session owns the item.
 *
 * Not held: a check is no tool call, so no hook a command of the
 * agent's meets reads it, as none reads one the daemon runs. It
 * starts in the session's shell with its environment, and not with
 * what pi's own bash tool adds: pi's folder of programs on `PATH`,
 * the settings' shell and their command prefix. The mark is a line
 * in the quest's file, so where a fenced command can write that
 * file it can sign a check as its session's own. Its clock and its
 * session's end kill its process group, so what left the group runs
 * on outside a fence that ends it, and a pi killed outright ends
 * nothing. One that reads as heavy work waits its turn in the
 * machine's queue inside its clock. And one that can't be run reads
 * as not done, with nothing said of why.
 */

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { withSession } from "../../../lib/core/session/index.ts";
import { processGlobal } from "../../../lib/internal/process/process-global.ts";
import type { Sandbox } from "../../../lib/internal/sandbox/sandbox.ts";
import {
	FENCE_TEXT,
	RUN_FENCE_TEXT,
} from "../../../lib/internal/sandbox/sandbox-shell.ts";
import { sessionCommand } from "../../../lib/internal/shell/session-command.ts";
import { shellHere } from "../../../lib/internal/shell/shell-here.ts";
import {
	readSshGuard,
	SSH_GUARD_OFF,
	type SshGuard,
} from "../../../lib/internal/shell/ssh-guard.ts";
import {
	applyVerdicts,
	isKnowing,
	type Owner,
	type Verdict,
	verdictsFile,
	type WaitingItem,
	waitingOf,
	waitingOff,
} from "../../../lib/mesh/waiting.ts";
import type { Waiting } from "../wait.ts";
import { hearsItself } from "./own-signals.ts";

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

/**
 * What its own session judges, and the verdict it gives once it
 * passes: a check, or a signal with the machine its item names.
 */
interface OwnCheck {
	readonly id: string;
	readonly state: Verdict["state"];
	readonly check?: string;
	readonly signal?: string;
	readonly machine?: string;
}

/** Whether two of them ask the same thing of the same item. */
const same = (one: OwnCheck, other: OwnCheck) =>
	one.id === other.id &&
	one.state === other.state &&
	one.check === other.check &&
	one.signal === other.signal &&
	one.machine === other.machine;

/** The signal of `knowing` that its session hears itself, as one to judge. */
function heardItself(
	one: WaitingItem,
	state: Verdict["state"],
	knowing: unknown,
): OwnCheck[] {
	if (!isKnowing(knowing) || !("signal" in knowing)) return [];
	if (!hearsItself(knowing.signal)) return [];
	const machine = one.where?.machine;
	return [
		{
			id: one.id,
			state,
			signal: knowing.signal,
			...(machine ? { machine } : {}),
		},
	];
}

/**
 * The checks of `held` that `judge` judges itself, in the file's
 * order: those of the items it owns and wrote in the fence it has
 * now, all of them where no `daemon` judges, and only a fenced
 * owner's where one does, since the daemon refuses those. An item
 * not yet ready is asked whether it is done first, and whether it is
 * ready after; a ready check out of shape is none. Where the session
 * `hears` signals itself, those of every item it owns come first.
 */
export function ownChecks(
	held: readonly WaitingItem[],
	judge: Judge,
	daemon: boolean,
	hears = false,
): OwnCheck[] {
	const signals = held.flatMap((one): OwnCheck[] => {
		if (!hears || one.owner?.session !== judge.session) return [];
		return [
			...heardItself(one, "done", one.doneWhen),
			...(one.ready ? [] : heardItself(one, "ready", one.readyWhen)),
		];
	});
	const checks = held.flatMap((one): OwnCheck[] => {
		if (one.owner?.session !== judge.session) return [];
		// The daemon judges all but a fenced owner's, which it refuses.
		if (daemon && one.owner.sandbox !== "strict") return [];
		// The words of another session, or of another fence, are not its own.
		const { id, doneWhen, readyWhen, wrote } = one;
		if (wrote?.session !== judge.session) return [];
		if (wrote.fence !== (judge.fence ?? "")) return [];
		return [
			...("check" in doneWhen
				? [{ id, state: "done" as const, check: doneWhen.check }]
				: []),
			...(!one.ready && isKnowing(readyWhen) && "check" in readyWhen
				? [{ id, state: "ready" as const, check: readyWhen.check }]
				: []),
		];
	});
	return [...signals, ...checks];
}

/** A session's own checks, judged at its events and on its clock. */
export interface OwnJudging {
	/**
	 * Judge them now, as a session starts or a run of it ends, one at a
	 * time, and write what passed into its quest's file: whether that
	 * changed what waits. A look asked while one runs, by this load of
	 * the session or another, runs once that one has ended and answers
	 * then, the last asked standing for those asked before it. One
	 * whose quest was put down, or whose session ended, runs no further
	 * check and writes nothing.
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

/**
 * A look under way, and the one asked for while it runs: run once it
 * ends, or let go unrun when another is asked in its place.
 */
interface Looking {
	again?: (run: boolean) => void;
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
	// Ends the look this load has under way, as its session ends.
	let ending: AbortController | undefined;
	const keyOf = (owner: Owner) => `${waiting.folder}\n${owner.session}`;
	const look = async (runs: RunsCheck): Promise<boolean> => {
		const quest = waiting.quest();
		const owner = waiting.owner?.();
		if (!quest || !owner) return false;
		const under = looks().get(keyOf(owner));
		if (under) {
			return new Promise((answer) => {
				under.again?.(false);
				under.again = (run) =>
					run
						? void look(runs).then(answer, () => answer(false))
						: answer(false);
			});
		}
		const mine: Looking = {};
		looks().set(keyOf(owner), mine);
		const ended = new AbortController();
		ending = ended;
		const stands = () =>
			!ended.signal.aborted &&
			waiting.quest() === quest &&
			waiting.owner?.()?.session === owner.session;
		const judge = { ...owner, fence: waiting.fence?.() ?? "" };
		const hears = waiting.hears;
		try {
			const daemon = existsSync(verdictsFile(waiting.folder));
			// Off the thread: a host ticks this for every conversation.
			const held = await waitingOff(waiting.folder, quest);
			const passed: OwnCheck[] = [];
			for (const one of ownChecks(held, judge, daemon, hears !== undefined)) {
				if (!stands()) return false;
				// Found done, it needn't be found ready too.
				if (passed.some((found) => found.id === one.id)) continue;
				// One that can't be run isn't done, and the rest are still asked:
				// a runner may throw before it answers, as on a stale context.
				const ran = async () =>
					one.check !== undefined
						? runs(one.check, ended.signal)
						: (hears?.(
								{
									signal: one.signal ?? "",
									...(one.machine ? { machine: one.machine } : {}),
								},
								ended.signal,
							) ?? false);
				if (await ran().catch(() => false)) passed.push(one);
			}
			if (passed.length === 0 || !stands()) return false;
			const apply = () => {
				// Only an item that still asks what was run: one said again
				// while its check ran, or taken by another session, waits.
				const still = ownChecks(
					waitingOf(waiting.folder, quest),
					judge,
					daemon,
					hears !== undefined,
				);
				const found = new Map<string, Verdict>(
					passed
						.filter((one) => still.some((asked) => same(asked, one)))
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
			if (ending === ended) ending = undefined;
			mine.again?.(true);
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
			ending?.abort();
		},
	};
}

/**
 * The ssh guard as each read finds it, read after the one before: a
 * node that doesn't answer keeps the machines the last read named,
 * and a config that can't be read keeps the guard as it stood, off
 * before any was read, as the guard the session's commands run under
 * does.
 */
export function rememberedGuard(
	read: (before?: SshGuard) => Promise<SshGuard> = readSshGuard,
): () => Promise<SshGuard> {
	let last: SshGuard | undefined;
	return async () => {
		last = await read(last).catch(() => last ?? SSH_GUARD_OFF);
		return last;
	};
}

/**
 * What runs a check where `place`'s session's commands run: from its
 * conversation's environment with what is offered to its commands and
 * nothing asked on the person's screen, under `guard`, inside
 * `sandbox`, placed as its shell places a command, and killed with
 * its process group at its clock or as `ending` says its session
 * ended. It names its session as it goes, since on a host a clock's
 * tick names none. A fence that can't be laid, or a guard that
 * throws, runs nothing.
 */
export function sessionCheck(
	place: { readonly session: string; readonly cwd: string },
	sandbox: () => Sandbox,
	{
		guard,
		clockMs = CHECK_CLOCK_MS,
	}: { guard: () => Promise<SshGuard>; clockMs?: number },
): RunsCheck {
	const run = async (check: string, ending?: AbortSignal) => {
		const started = await sessionCommand(place, sandbox(), guard);
		if (!started) return false;
		return succeeds(started.text(check), started.env, {
			cwd: place.cwd,
			clockMs,
			ending,
		});
	};
	return (check, ending) =>
		withSession(place.session, () => run(check, ending));
}

/**
 * Whether `text` ends 0, run with exactly `env` in a group of its own,
 * nothing of it read, and that group killed at its clock or as
 * `ending` aborts. The shell is
 * the one the session's commands start in, found as they find it and
 * never by the `PATH` of `env`, which holds folders a fenced command
 * can write: this shell lays the fence. The text goes in a variable,
 * since a fence's can hold a token.
 */
function succeeds(
	text: string,
	env: NodeJS.ProcessEnv,
	{
		cwd,
		clockMs,
		ending,
	}: { cwd: string; clockMs: number; ending?: AbortSignal },
): Promise<boolean> {
	return new Promise((done) => {
		const { shell, args } = shellHere();
		const child = spawn(shell, [...args, RUN_FENCE_TEXT], {
			cwd,
			env: { ...env, [FENCE_TEXT]: text },
			detached: true,
			stdio: "ignore",
		});
		const kill = () => {
			try {
				if (child.pid) process.kill(-child.pid, "SIGKILL");
			} catch {
				// It ended as it was to be killed.
			}
		};
		const clock = setTimeout(kill, clockMs);
		clock.unref();
		ending?.addEventListener("abort", kill, { once: true });
		const ended = (passed: boolean) => {
			clearTimeout(clock);
			ending?.removeEventListener("abort", kill);
			done(passed);
		};
		child.once("error", () => ended(false));
		child.once("close", (code) => ended(code === 0));
	});
}
