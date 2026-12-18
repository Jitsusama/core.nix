/**
 * What the destructive history guard makes of a command under the
 * policy it ships with, and a shell to run the outcome in, for the
 * tests that run a rewritten command in a real repository.
 */

import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { expect } from "vitest";
import historyGuardianExtension from "../../../extensions/history-guardian/index.ts";
import {
	destructiveHistoryGuardian,
	type HistoryFindings,
} from "../../../extensions/history-guardian/review.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { withoutGitSettings } from "../../support/git-fixture.ts";

const execFileAsync = promisify(execFile);

type Ctx = Parameters<typeof destructiveHistoryGuardian.review>[1];

/** What a guard answers a tool call it hears: its refusal, or nothing. */
export type Heard = (
	event: unknown,
	ctx: unknown,
) => Promise<{ block?: boolean; reason?: string } | undefined>;

/** The history guards as the extension registers them, each as it hears a tool call. */
export function shippedGuards(): Heard[] {
	const heard: Heard[] = [];
	historyGuardianExtension({
		on: (name: string, handler: Heard) => {
			if (name === "tool_call") heard.push(handler);
		},
	} as never);
	return heard;
}

/** A screen that fails the test where anything is put on it. */
const noPanel = new Proxy(
	{},
	{
		get(_, name) {
			throw new Error(`the person was asked, through ui.${String(name)}`);
		},
	},
);

/**
 * How a session's bash call of `command` in `cwd` fares with the
 * history guards as they ship, the person at the screen: what it is
 * refused with, if it is, and the line as it would then run.
 */
export async function sentIn(
	command: string,
	cwd: string,
): Promise<{ refusal?: string; ran: string }> {
	const input = { command };
	const event = { type: "tool_call", toolName: "bash", input };
	for (const guard of shippedGuards()) {
		const answer = await guard(
			{ ...event, toolCallId: "sent" },
			{ hasUI: true, cwd, ui: noPanel },
		);
		if (answer?.block) return { refusal: answer.reason ?? "", ran: "" };
	}
	return { ran: input.command };
}

/** What `command` is refused with in `cwd`, or nothing where it runs as written. */
export async function refusedIn(
	command: string,
	cwd: string,
): Promise<string | undefined> {
	const { refusal, ran } = await sentIn(command, cwd);
	if (refusal !== undefined) return refusal;
	expect(ran, "the line is left as written").toBe(command);
	return undefined;
}

/** Every report a guard makes from here on, in the order they come. */
export function reportsFromHere(): GuardReport[] {
	const made: GuardReport[] = [];
	setGuardReportSink((report) => made.push(report));
	return made;
}

/** A session with nobody at it. */
export const headless = { hasUI: false } as unknown as Ctx;

/** What the guard finds in `command`, failing where it finds nothing. */
export function parsed(command: string): HistoryFindings {
	const found = destructiveHistoryGuardian.parse(command);
	if (!found) throw new Error(`nothing found in ${command}`);
	return found;
}

/** What the guard makes of `command` as it is shipped, failing where it refuses. */
export async function rewritten(command: string): Promise<string> {
	const result = await destructiveHistoryGuardian.review(
		parsed(command),
		headless,
		"redirect",
	);
	if (!result || !("rewrite" in result)) {
		throw new Error(`no rewrite of ${command}: ${JSON.stringify(result)}`);
	}
	return result.rewrite;
}

/** What the guard refuses `command` with, failing where it lets it run. */
export async function refused(command: string): Promise<string> {
	const result = await destructiveHistoryGuardian.review(
		parsed(command),
		headless,
		"redirect",
	);
	if (!result || !("block" in result)) {
		throw new Error(`no refusal of ${command}: ${JSON.stringify(result)}`);
	}
	return result.reason;
}

/** How a shell command ended, and everything it said. */
export interface Ran {
	readonly code: number;
	readonly out: string;
}

/** Run a shell command in `cwd` as bash would, with none of the person's git settings. */
export async function runIn(cwd: string, command: string): Promise<Ran> {
	const env = {
		...withoutGitSettings(process.env),
		GIT_CONFIG_GLOBAL: "/dev/null",
		GIT_CONFIG_NOSYSTEM: "1",
	};
	try {
		const { stdout, stderr } = await execFileAsync("bash", ["-c", command], {
			cwd,
			env,
		});
		return { code: 0, out: stdout + stderr };
	} catch (error) {
		const failed = error as { code?: number; stdout?: string; stderr?: string };
		return {
			code: typeof failed.code === "number" ? failed.code : 1,
			out: `${failed.stdout ?? ""}${failed.stderr ?? ""}`,
		};
	}
}
