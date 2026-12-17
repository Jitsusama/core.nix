// A vitest reporter for `pnpm test:host`, failing the run when any host case skipped or a process of the run's is left running, naming each and why, and naming each case asked twice.
/**
 * `pnpm test:host` is the host's one gate, and no CI runs it, so a case
 * that skipped there is a check nobody made. An ordinary run skips a host
 * case saying which build to point it at; under this reporter any skip,
 * for want of a pi, a hook the pi lacks or a flag, fails the run and is
 * listed with its note. On a Mac, a case whose meta names Linux as the
 * only platform it runs on (only-on.mts) is the one skip let by, listed as
 * such, so the Mac's run proves the rest. On Linux nothing is let by:
 * only a Linux run clears a merge, so every case must run there, and a
 * case marked as only a Mac's, or any other
 * platform's, is refused like any other skip (LINUX_ONLY_ON_A_MAC).
 *
 * A room's merge gate has `pnpm test:host` ask a failed case once more
 * in the same run (`PI_HOST_ASKS_TWICE`, vitest.config.ts). On 12
 * December 2026 one timing case of 248 failed off its head, and the
 * whole gate ran again to re-ask it: 25 minutes of the one seat that
 * gates merges, with three finished heads standing behind it. A case
 * that passes at its second asking fails no run, and is never hidden:
 * the reporter names each in one block, last, with how its first asking
 * failed, and the gate says that block in its own lines and keeps it
 * (scripts/gate-here.sh), so a case that needs asking twice often is
 * counted and mended. That line keeps 160 characters of the failure,
 * and vitest prints nothing of a failure a later asking passed: from
 * 16 to 17 December six gates asked a reload's case twice for a 90 s
 * wait that ran out, and none kept what the host had written, which
 * was the only thing that said why. So what each first asking failed
 * with is said whole too, in a block of its own before that one, which
 * the gate's run keeps as a file (scripts/hgate-run.sh).
 *
 * A run that leaves a process of its own running fails too, each named
 * (left-behind.ts): the cases passed on 17 December 2026 while a take-up
 * one of them started held a run machine up for an hour.
 */
import { relative } from "node:path";
import type { Reporter, TestModule } from "vitest/node";
import { letsBy, ONLY_ON_KEY } from "../../../../host/service/proof.ts";
import { SOCKET_ROOT } from "../../../setup/temp-root.ts";
import {
	leftAfter,
	type Running,
	runFolders,
	saidLeft,
} from "./left-behind.ts";

/** A case as the reporter reads it: its name, how it ended and its meta. */
interface Ended {
	readonly fullName: string;
	result(): {
		readonly state: string;
		readonly note?: string | undefined;
		/** What each failed asking threw, kept though a later one passed. */
		readonly errors?: readonly { readonly message?: string }[] | undefined;
	};
	meta(): { readonly [ONLY_ON_KEY]?: unknown };
	diagnostic(): { readonly flaky?: boolean } | undefined;
}

/** A test file as the reporter reads it. */
interface Ran {
	readonly moduleId: string;
	readonly children: { allTests(): Iterable<Ended> };
}

/** The cases that skipped, split by whether the run may let them by. */
export interface Skips {
	/** Each that skipped but as LINUX_ONLY_ON_A_MAC lets by, failing the run. */
	readonly refused: string[];
	/** Each only Linux runs, skipped on a Mac. */
	readonly elsewhere: string[];
}

/**
 * Each case that skipped, as a line naming its file (from `root`, when
 * given), its name and why, split by whether it is a case only Linux
 * runs while `platform` is a Mac's.
 */
export function skipsIn(
	modules: readonly Ran[],
	root = "",
	platform: string = process.platform,
): Skips {
	const refused: string[] = [];
	const elsewhere: string[] = [];
	for (const module of modules)
		for (const test of module.children.allTests()) {
			const result = test.result();
			if (result.state !== "skipped") continue;
			const line = `${root ? relative(root, module.moduleId) : module.moduleId}: ${test.fullName}: ${result.note ?? "skipped, saying nothing of why"}`;
			const only = test.meta()[ONLY_ON_KEY];
			if (letsBy(only, platform)) elsewhere.push(line);
			else refused.push(line);
		}
	return { refused, elsewhere };
}

/** How much of a first asking's failure a line keeps. */
const FIRST_KEPT = 160;

/**
 * Each case that was asked twice and passed the second time, as a line
 * naming its file (from `root`, when given), its name and the first
 * line of what its first asking failed with, where vitest kept it.
 */
export function twiceIn(modules: readonly Ran[], root = ""): string[] {
	const twice: string[] = [];
	for (const module of modules)
		for (const test of module.children.allTests())
			if (test.diagnostic()?.flaky === true)
				twice.push(
					`${root ? relative(root, module.moduleId) : module.moduleId}: ${test.fullName}${firstOf(test.result().errors)}`,
				);
	return twice;
}

/** How a case's first asking failed, as the end of its line, or nothing. */
function firstOf(
	errors: readonly { readonly message?: string }[] | undefined,
): string {
	const line = errors?.[0]?.message?.split("\n", 1)[0]?.trim() ?? "";
	if (line === "") return "";
	const kept =
		line.length > FIRST_KEPT ? `${line.slice(0, FIRST_KEPT)}...` : line;
	return ` (first: ${kept})`;
}

/** What one case asked twice failed with at its first asking, whole. */
export interface FirstWhole {
	/** The case, as its line in the block of names opens. */
	readonly named: string;
	/** What each error its first asking kept said, whole. */
	readonly failed: readonly string[];
}

/**
 * What each case asked twice failed with first, whole, where vitest
 * kept any of it, each named by its file (from `root`, when given)
 * and its name.
 */
export function firstWholeIn(modules: readonly Ran[], root = ""): FirstWhole[] {
	const whole: FirstWhole[] = [];
	for (const module of modules)
		for (const test of module.children.allTests()) {
			if (test.diagnostic()?.flaky !== true) continue;
			const failed = (test.result().errors ?? [])
				.map((error) => error.message?.trimEnd() ?? "")
				.filter((message) => message !== "");
			if (failed.length === 0) continue;
			const from = root ? relative(root, module.moduleId) : module.moduleId;
			whole.push({ named: `${from}: ${test.fullName}`, failed });
		}
	return whole;
}

/**
 * The block that says what each first asking failed with, `whole`.
 * Every line under its first is indented, a failure's own blank lines
 * too, so the block ends at the first line that is not: a room's gate
 * run cuts it out of the run's log by that (scripts/hgate-run.sh), so
 * the two change together.
 */
export function saidFirstWhole(whole: readonly FirstWhole[]): string {
	const cases = whole.map(({ named, failed }) =>
		[
			`  ${named}:`,
			...failed
				.join("\n")
				.split("\n")
				.map((line) => `    ${line}`),
		].join("\n"),
	);
	return `pnpm test:host kept what ${whole.length} first asking(s) failed with, whole:\n${cases.join("\n")}`;
}

/**
 * The block that names the cases asked `twice`. A room's gate finds it
 * in the run's log by its first line, whole (`gate_here_twice`,
 * scripts/gate-here.sh), so the two change together.
 */
export function saidTwice(twice: readonly string[]): string {
	return `pnpm test:host asked ${twice.length} case(s) twice, each passing the second time:\n${indented(twice)}`;
}

/**
 * Fails the run, listing them, when any case skipped but one only Linux
 * runs on a Mac, or when the run left a process of its own running.
 */
export default class EveryCaseRan implements Reporter {
	onTestRunEnd(modules: readonly TestModule[]): Promise<void> {
		return runEnded(modules, leftByThisRun);
	}
}

/**
 * Say what a run that ended with `modules` let by, and fail it, saying
 * why, for each case it refused and each process `left` says it left
 * running: the machine's own, unless a test says. A `left` that could
 * not look fails the run too, saying why, rather than pass as none.
 */
export async function runEnded(
	modules: readonly TestModule[],
	left: () => Promise<readonly Running[]>,
): Promise<void> {
	const { refused, elsewhere } = skipsIn(modules, process.cwd());
	const twice = twiceIn(modules, process.cwd());
	const whole = firstWholeIn(modules, process.cwd());
	// What passed, though not plainly: each a block of its own. The
	// names come after what failed whole, since the gate reads the last
	// block of names and shows the run's end.
	const letBy: string[] = [];
	if (whole.length > 0) letBy.push(saidFirstWhole(whole));
	if (twice.length > 0) letBy.push(saidTwice(twice));
	if (elsewhere.length > 0)
		letBy.push(
			`pnpm test:host let by ${elsewhere.length} only Linux runs:\n${indented(elsewhere)}`,
		);
	if (letBy.length > 0)
		// biome-ignore lint/suspicious/noConsole: the gate says what it let by, as vitest's own reporters do.
		console.info(letBy.join("\n"));
	if (refused.length > 0) {
		// biome-ignore lint/suspicious/noConsole: the gate says what it refused, as vitest's own reporters do.
		console.error(
			`pnpm test:host runs every host case; ${refused.length} skipped:\n${indented(refused)}`,
		);
		process.exitCode = 1;
	}
	let running: readonly Running[];
	try {
		running = await left();
	} catch (unread) {
		const why = unread instanceof Error ? unread.message : String(unread);
		// biome-ignore lint/suspicious/noConsole: the gate says what it could not check, as vitest's own reporters do.
		console.error(
			`pnpm test:host could not look for what it left running: ${why}`,
		);
		process.exitCode = 1;
		return;
	}
	if (running.length === 0) return;
	// biome-ignore lint/suspicious/noConsole: the gate says what the run left, as vitest's own reporters do.
	console.error(saidLeft(running));
	process.exitCode = 1;
}

/** What this run left running, by the folders its setup names here until its teardown. */
function leftByThisRun(): Promise<readonly Running[]> {
	return leftAfter(
		runFolders([process.env.TMPDIR, process.env[SOCKET_ROOT]]),
		process.pid,
	);
}

/** Lines as the reporter lists them, one a line, indented. */
function indented(lines: readonly string[]): string {
	return lines.map((line) => `  ${line}`).join("\n");
}
