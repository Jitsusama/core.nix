/**
 * A session a window views, for the tests of a carry its node chose:
 * started idle on a hypha, with a screen that keeps what it is told,
 * an inbox its steers are written into, and a host whose one word is
 * whether a window views this conversation. The same session with no
 * host over it, which no window views, is {@link seated}.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { type Host, installHost } from "../../../../lib/core/session/host.ts";
import { refusedFileOf } from "../../../../lib/internal/carry/ordered.ts";
import { closeLanded } from "../../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../../lib/internal/machine/machine.ts";
import { sessionRegistryDir } from "../../../../lib/internal/quest/sessions/loaded.ts";
import { questWorkspacesRoot } from "../../../../lib/internal/quest/workspace/workspace-root.ts";
import { letIn } from "../../../../lib/internal/session/turned-away.ts";
import { inboxOf } from "../../../../lib/mesh/steer.ts";
import { fixture, session, startSession } from "./mesh.ts";

/** How often a session {@link seated} looks at its inboxes again. */
export const LOOK_MS = 200;

const loaded = () => join(sessionRegistryDir(), `${session}.json`);

let unhosted: () => void = () => undefined;

/** Why the session refused its carry off `quest`, once it has; nothing before. */
export function refusedFor(quest: string): string | undefined {
	const handover = join(
		questWorkspacesRoot(),
		quest,
		"handover",
		thisMachine(),
	);
	const file = refusedFileOf(handover, session);
	if (!existsSync(file)) return undefined;
	return JSON.parse(readFileSync(file, "utf8")).why;
}

/** Takes away what a session {@link seated} on `quest` left, viewed or not. */
export function viewedGone(quest: string): void {
	unhosted();
	unhosted = () => undefined;
	closeLanded(session);
	letIn(session);
	rmSync(loaded(), { force: true });
	rmSync(join(questWorkspacesRoot(), quest), { recursive: true, force: true });
}

/**
 * The session started idle with `quest` loaded and no host over it,
 * its `inbox` and what steers `said` into it, to skiff unless it says
 * otherwise. `queued` says whether a message is queued for it, at
 * each asking.
 */
export async function seated(
	quest: string,
	queued: () => boolean = () => false,
) {
	mkdirSync(sessionRegistryDir(), { recursive: true });
	writeFileSync(
		loaded(),
		JSON.stringify({
			sessionId: session,
			instanceId: "i-1",
			cwd: fixture.root,
			quest,
			openedAt: "2026-12-11T07:00:00.000Z",
		}),
	);
	const steer = join(fixture.root, "steer");
	fixture.paths = { ...fixture.paths, steer };
	const told: string[] = [];
	// Every other call a screen takes is answered with nothing.
	const ui = new Proxy(
		{},
		{
			get: (_, key) =>
				key === "notify" ? (text: string) => told.push(text) : () => undefined,
		},
	);
	const { fire, emit, on, entries } = await startSession(
		{},
		{
			hasUI: true,
			ui,
			isIdle: () => true,
			hasPendingMessages: queued,
			abort: () => undefined,
			shutdown: () => {},
		},
		undefined,
		undefined,
		undefined,
		undefined,
		LOOK_MS,
	);
	const inbox = inboxOf(steer, "7M6JKG");
	mkdirSync(inbox, { recursive: true });
	let nth = 0;
	const steered = (said: object) => {
		nth += 1;
		const name = join(inbox, `${Date.now()}-0a${nth}b.json`);
		writeFileSync(`${name}.tmp`, JSON.stringify({ to: "skiff", ...said }));
		renameSync(`${name}.tmp`, name);
	};
	return { told, steered, inbox, fire, emit, on, entries };
}

/**
 * The session {@link seated} on `quest`, then a host that says a
 * window views this conversation until a test closes `window`.
 */
export async function viewedAndSeated(quest: string) {
	const one = await seated(quest);
	const window = { open: true };
	// Installed once the session stands, as it reads its host at each
	// look: one there as it starts would be asked for its sessions too.
	unhosted = installHost({
		owner: { pid: process.pid, startedAt: Date.now() },
		// Of this conversation alone, so the id its state hands is held.
		viewed: (id: string) => window.open && id === session,
	} as unknown as Host);
	return { ...one, window };
}
