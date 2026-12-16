/**
 * Ending plain pi's process for its holder: starting it again in place on
 * a log, exiting with the code that says it parked, and making sure the
 * holder wakes it into the same session.
 */

import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { replaceInPlace } from "../../lib/internal/process/replace-in-place.ts";
import {
	holderCommand,
	holderRecord,
	PARK_SAID_ENV,
	restartCommand,
} from "../../lib/internal/session/park.ts";
import {
	logWritten,
	restartRefused,
} from "../../lib/internal/session/restart-checks.ts";

/** What a window shows as its session starts again on a fresh log. */
export const RESTART_LINE =
	"Starting again on its fresh log, to give back what the old one held.";

/** The variables a spawn handed this pi for its first start alone. */
const FIRST_START_ONLY = [
	"PI_SESSION_FILE",
	"PI_SESSION_ID",
	"QUEST_WORKFLOW_AUTOLOAD_ID",
	"QUEST_WORKFLOW_FIRST_WORDS",
];

/**
 * Once pi exits, replace this process with a fresh pi on `sessionFile`,
 * in place: the same pid, terminal and holder, so the holder never sees
 * an exit and says nothing of a park. One that can't be replaced runs
 * `fallback`, which has its holder start it again instead.
 */
export function restartWith(sessionFile: string, fallback: () => void): void {
	process.once("exit", () => {
		process.stdout.write(`\r\n${RESTART_LINE}\r\n`);
		const env = restartEnvironment(process.env, process.pid);
		const [script = ""] = process.argv.slice(1);
		// Node calls execve experimental and would print so in the window.
		process.removeAllListeners("warning");
		replaceInPlace(
			process.execve?.bind(process),
			[
				process.execPath,
				...process.execArgv,
				script,
				...restartCommand(sessionFile, process.argv.slice(2)).slice(1),
			],
			env,
		);
		// Not replaced: its holder starts it again instead.
		fallback();
	});
}

/**
 * The variables the pi a restart in place of process `pid` becomes
 * runs with: `env` without those a spawn gave its first start alone,
 * and naming `pid` as the process that said its park, for that pi to
 * take back as it loads.
 */
export function restartEnvironment(
	env: NodeJS.ProcessEnv,
	pid: number,
): NodeJS.ProcessEnv {
	const next: NodeJS.ProcessEnv = { ...env, [PARK_SAID_ENV]: String(pid) };
	for (const name of FIRST_START_ONLY) delete next[name];
	return next;
}

/**
 * The app id of the window niri has focused, or null when niri can't be
 * asked, as off Linux or outside niri.
 */
export function niriFocused(): string | null {
	try {
		const out = execFileSync("niri", ["msg", "--json", "focused-window"], {
			encoding: "utf8",
			timeout: 2_000,
			stdio: ["ignore", "pipe", "ignore"],
		});
		const window: unknown = JSON.parse(out);
		if (window === null) return "";
		if (typeof window !== "object" || !("app_id" in window)) return null;
		return typeof window.app_id === "string" ? window.app_id : "";
	} catch {
		// No niri to ask, or one that didn't answer: focus can't be told.
		return null;
	}
}

/** The app ids of the windows a holder's record says show this session. */
export function shownIn(wake: string): string[] | undefined {
	const record = holderRecord(wake);
	// A record missing or half written can't say where it shows.
	if (!record) return undefined;
	const windows = "windows" in record ? record.windows : [];
	if (!Array.isArray(windows)) return undefined;
	return windows.map((window: unknown) =>
		typeof window === "object" &&
		window !== null &&
		"app_id" in window &&
		typeof window.app_id === "string"
			? window.app_id
			: "",
	);
}

/**
 * Make sure its holder wakes this session into itself: by naming the
 * command that opens its log, or, for a holder that takes none, by the
 * command it runs already opening it. Answers why not otherwise.
 */
export function restartNamed(
	again: string,
	args: readonly string[],
	session: string,
	sessionFile: string,
	env: NodeJS.ProcessEnv,
): string | undefined {
	const unwritten = logWritten(sessionFile);
	if (unwritten !== undefined) return unwritten;
	const refused = restartRefused(again, args, session, sessionFile);
	if (refused !== undefined || again === "") return refused;
	try {
		writeFileSync(again, JSON.stringify(holderCommand(sessionFile, args, env)));
		return undefined;
	} catch {
		return "its holder couldn't be told how to start it again";
	}
}
