/**
 * The process that owns a session holds its log open, read-only, for as
 * long as it owns it: a lone pi for its one session, a host for each it
 * hosts, since this runs inside each. Mycelium then believes a
 * presence's claim to a session only where its owner holds that log,
 * read from `/proc/<pid>/fd` (5HJZ8Z [9a66b4c0], 15 November). Nothing
 * else in a pi names its session: no variable at its start, nothing on
 * its command line, and pi opens its log only to write.
 *
 * It proves habit, not identity: any process of the person's could open
 * the log, so it tells a confused helper from the owner, and the node
 * binds a session to its first proved owner for the rest. Node opens
 * every file close-on-exec, so a command the session starts never
 * inherits it.
 *
 * pi writes a new session's log only once it has something to keep, so
 * the log is taken up at the start and again at each run's end until it
 * is there. A fork, a resume or a new session names another log, which
 * is held in place of the old.
 *
 * A reload ends this extension's instance and starts the next inside
 * the one living process, seconds apart, and so does a switch onto the
 * log the session is already on. The log stays held between the two,
 * kept by the process rather than by the instance that ends, and the
 * instance that starts takes it up: a node that looked in between
 * could prove no owner, dropped the session's senses and refused a
 * carry's proof of it (12 December 2026, six seconds at one reload).
 *
 * A kept log waits `RELOAD_AT_MOST` and is then let go by a timer of
 * its own, whoever is or isn't looking, so a reload that never came
 * back leaves no owner standing. It is taken only while it is still
 * the file at its path: one moved aside or written over meanwhile is
 * let go and the path opened anew.
 */

import { closeSync, fstatSync, openSync, statSync } from "node:fs";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { processGlobal } from "../../lib/internal/process/process-global.ts";

/** The log held, and its descriptor. */
interface Held {
	readonly path: string;
	readonly fd: number;
}

/** A log the process keeps, and the timer that lets it go. */
interface Kept {
	readonly fd: number;
	readonly letGo: ReturnType<typeof setTimeout>;
}

/** How long a kept log waits for the instance that takes it up, in ms. */
const RELOAD_AT_MOST = 120_000;

/** The logs this process keeps between two instances, by path. */
const keptLogs = () =>
	processGlobal(
		"agentic-harness.mesh.logs-kept-through-a-reload",
		() => new Map<string, Kept>(),
	);

/** Close `fd`, which may be closed already: nothing is held either way. */
function close(fd: number): void {
	try {
		closeSync(fd);
	} catch {
		// Already closed.
	}
}

/** The descriptor kept on `path`, out of the process's keeping. */
function takeKept(path: string): number | undefined {
	const kept = keptLogs().get(path);
	if (kept === undefined) return undefined;
	keptLogs().delete(path);
	clearTimeout(kept.letGo);
	return kept.fd;
}

/** Have the process keep `held` until an instance takes it, or its time is up. */
function keep(held: Held): void {
	const before = takeKept(held.path);
	if (before !== undefined) close(before);
	// Cleared when the log is taken, so it runs only on one still kept.
	const letGo = setTimeout(() => {
		keptLogs().delete(held.path);
		close(held.fd);
	}, RELOAD_AT_MOST);
	// A process ending waits on no kept log.
	letGo.unref();
	keptLogs().set(held.path, { fd: held.fd, letGo });
}

/** Whether `fd` is still the file at `path`. */
function names(fd: number, path: string): boolean {
	try {
		const open = fstatSync(fd);
		const there = statSync(path);
		return open.ino === there.ino && open.dev === there.dev;
	} catch {
		return false;
	}
}

/** The kept descriptor on `path` while it is still that file, else a new one. */
function taken(path: string): number {
	const kept = takeKept(path);
	if (kept === undefined) return openSync(path, "r");
	if (names(kept, path)) return kept;
	close(kept);
	return openSync(path, "r");
}

/** Hold this pi's session log open while it owns it. */
export function holdSessionLog(pi: Pick<ExtensionAPI, "on">): void {
	let held: Held | undefined;
	const letGo = () => {
		if (held === undefined) return;
		close(held.fd);
		held = undefined;
	};
	const follow = (ctx: Pick<ExtensionContext, "sessionManager">) => {
		const path = ctx.sessionManager.getSessionFile();
		if (held?.path === path) return;
		letGo();
		if (path === undefined) return;
		try {
			held = { path, fd: taken(path) };
		} catch {
			// Not written yet: taken up at the next run's end.
		}
	};
	pi.on("session_start", (_event, ctx) => follow(ctx));
	pi.on("agent_end", (_event, ctx) => follow(ctx));
	pi.on("session_shutdown", (event, ctx) => {
		const path = held?.path ?? ctx.sessionManager.getSessionFile();
		// The next instance starts in this process, on this log.
		const startsAgain =
			event.reason === "reload" || event.targetSessionFile === path;
		if (held !== undefined && startsAgain) {
			keep(held);
			held = undefined;
			return;
		}
		letGo();
		if (startsAgain || path === undefined) return;
		// Kept by a reload that never started again: the session is over.
		const left = takeKept(path);
		if (left !== undefined) close(left);
	});
}
