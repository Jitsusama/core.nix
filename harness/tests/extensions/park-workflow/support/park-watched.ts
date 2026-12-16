/**
 * What the cases of parking's watch share: a session it can park, idle
 * with nothing typed, and that session's one kitty window where its
 * person can see it, as its holder's record says it and as a desktop
 * shows it on the workspace in sight.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Parkable } from "../../../../extensions/park-workflow/watch.ts";
import type { Run } from "../../../../lib/internal/session/park-desktop.ts";

/** A session parking can watch: `session`, idle, its log in `folder`. */
export function idleSession(session: string, folder: string): Parkable {
	const kept = {
		getSessionId: () => session,
		getSessionFile: () => join(folder, "session.jsonl"),
	};
	return {
		hasUI: true,
		cwd: "/src/agentic-harness.pi",
		isIdle: () => true,
		hasPendingMessages: () => false,
		shutdown: () => {},
		ui: { getEditorText: () => "" },
		sessionManager: kept as unknown as Parkable["sessionManager"],
	};
}

/** The name the window goes by on its desktop. */
const APP = "pi-session.1";

/** Says in `folder`'s record of its holder that `pid` holds window 33 at `socket`. */
export function holdsAWindow(
	folder: string,
	pid: number,
	socket: string,
): void {
	const window = { terminal: "kitty", id: "33", within: socket, app_id: APP };
	writeFileSync(
		join(folder, "held.json"),
		JSON.stringify({ pid, windows: [window] }),
	);
}

/**
 * A niri desktop's answers with that window on the workspace in sight,
 * unfocused, each call it is asked put in `calls`.
 */
export function windowInSight(socket: string, calls: string[] = []): Run {
	return (program, args) => {
		const call = [program, ...args].join(" ");
		calls.push(call);
		if (call === "niri msg --json windows") {
			return JSON.stringify([
				{ id: 7, app_id: APP, workspace_id: 1, is_focused: false },
			]);
		}
		if (call === "niri msg --json focused-window") return "null";
		if (call === "niri msg --json workspaces") {
			return JSON.stringify([
				{ id: 1, is_active: true, is_focused: true, output: "eDP-1" },
			]);
		}
		if (program === "qs") return "kept";
		if (call.startsWith(`kitten @ --to ${socket} ls --match id:`)) {
			return JSON.stringify([
				{ wm_class: APP, tabs: [{ windows: [{ id: 33 }] }] },
			]);
		}
		return "";
	};
}
