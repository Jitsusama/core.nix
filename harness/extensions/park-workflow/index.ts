/**
 * Park Workflow: ends a session left idle, so it holds no memory while
 * it waits, for its holder to start it again when something needs it.
 *
 * Off unless the switch or `PI_PARK` turns it on, and only for a session
 * a holder keeps (`MYCELIUM_HELD`), since a parked pi with nobody to wake
 * it has simply ended. See lib/internal/session/park.ts for the contract
 * with the holder and the mesh.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { PERSON_TALKED, talkedAt } from "../../lib/internal/priority/typed.ts";
import { askHeldIn } from "../../lib/internal/reload/laid.ts";
import {
	clearAwake,
	takeBackRestartPark,
} from "../../lib/internal/session/park.ts";
import { hideResumeHint } from "../../lib/internal/session/parked-exit.ts";
import { personSpeaksNow } from "../../lib/internal/session/person-behind.ts";
import { learnRestartProgram } from "../../lib/internal/session/restart-program.ts";
import { agentsAt, nodeSocket } from "../../lib/mesh/node.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import { meansPresence } from "../../lib/ui/terminal-reports.ts";
import { type Freezes, freezeOrQuit } from "./freeze.ts";
import {
	judgedEntry,
	PERSON_SPOKE,
	SPOKE_LOGGED_EVERY_MS,
	spokeEntry,
} from "./spoke.ts";
import {
	heedTurnEnds,
	mayPark,
	noteNeverParks,
	type Watch,
	type WatchOptions,
	watch,
} from "./watch.ts";
import { wokeMessage } from "./woke.ts";

/** What a test stands in for of the machine a session parks on. */
export interface ParkSeams {
	/** What the watch is given in place of the machine's own. */
	readonly watch?: Pick<WatchOptions, "keepOwn" | "exitWith" | "startReads">;
	/** What a freeze is given in place of its node and its screen. */
	readonly freeze?: Pick<Freezes, "ask" | "laidElsewhere" | "redraw">;
}

export default function parkWorkflow(pi: ExtensionAPI, seams: ParkSeams = {}) {
	// Up as the pi a restart in place became: the park it said stands
	// through the execve, so a failed one still reads as a park. Taken
	// back as it loads, before any session_start, where one-writer's
	// hand-over may say a real one.
	takeBackRestartPark(process.env, process.pid);
	// What a holder starts it again with, asked of the node once, off the
	// load's path; until it answers, and if it never does, a restart
	// names plain pi.
	learnRestartProgram(() => agentsAt(nodeSocket())).catch(() => {
		// A node that can't be asked leaves restarts on plain pi, as before.
	});
	let watching: Watch | undefined;
	// A session that may never park, which said why, to clear as it ends.
	let neverParks: string | undefined;
	let unlisten: (() => void) | undefined;
	const stirred = () => watching?.stirred();
	// Its person wrote to it: said to the watch, and kept in its log for
	// the watch a reload or a wake starts.
	// Not every line is logged: one within five minutes of the last
	// logged tells a watch started from the log nearly the same.
	let loggedAt: number | undefined;
	// A line said before its watch is made, as the words that woke it
	// may be: kept for the watch its start makes.
	let early: number | undefined;
	let begun = false;
	const spoke = (at: number) => {
		if (!watching) {
			if (!begun) early = Math.max(early ?? at, at);
			return;
		}
		// Only in a background host: a host shows its extensions the log
		// plain pi does, but for what being a background host changes, and
		// the line itself, in the log, is what a start reads elsewhere.
		if (!watching.spoke(at)) return;
		if (loggedAt !== undefined && at - loggedAt < SPOKE_LOGGED_EVERY_MS) return;
		loggedAt = at;
		pi.appendEntry(PERSON_SPOKE, spokeEntry(at));
	};
	const unnote = () => {
		if (neverParks) clearAwake(neverParks);
		neverParks = undefined;
	};

	// Their words sent from the launcher arrive as the mesh's message,
	// not typed input, so the mesh says them on the bus, with when they
	// were written. Heard from the load on, as the others that hear them
	// are, since the mesh may say the words that woke it before this
	// extension's start has run. Taken off as the session ends, since a
	// host's bus outlives a reload, and put on again by a start after.
	const listenForTalk = () =>
		pi.events.on(PERSON_TALKED, (said) => {
			const at = talkedAt(said);
			if (at) spoke(at.getTime());
		});
	let unlistenTalk: (() => void) | undefined = listenForTalk();
	// What every start does, and a thaw after it: a session its node
	// froze at a park is the same process running again, so it takes up
	// by this very function, which finds the marker the park left
	// (freeze.ts). `thawed` only words what it says of the wake.
	const begin = (ctx: ExtensionContext, thawed = false) => {
		watching?.stop();
		unnote();
		// Where a worker machine's node began this session's hold, asked
		// once as it starts: its person's Park is weighed by it and is
		// answered at once, with no time to ask then.
		let heldIn: string | undefined;
		const may = mayPark(ctx);
		const socket = may ? workerSocket() : undefined;
		if (socket !== undefined) {
			void askHeldIn(socket).then((folder) => {
				heldIn = folder;
			});
		}
		watching = may
			? watch(ctx, pi.events, {
					heldIn: () => heldIn,
					judged: (at) => pi.appendEntry(PERSON_SPOKE, judgedEntry(at)),
					// Said in its window and kept in its log; what woke it starts
					// the turn, so this starts none.
					woke: (wake) =>
						pi.sendMessage(wokeMessage(wake, thawed), { triggerTurn: false }),
					// Said in its window while pi runs on, not under its screen.
					tell: (line) => ctx.ui.notify(line, "warning"),
					// Its node may stop it where it stands in place of the quit.
					freeze: (quit, undo) =>
						void freezeOrQuit({
							env: process.env,
							session: ctx.sessionManager.getSessionId(),
							ctx,
							bus: pi.events,
							quit,
							undo,
							begin: () => begin(ctx, true),
							log: (kind, data) => pi.appendEntry(kind, data),
							...seams.freeze,
						}),
					...seams.watch,
				})
			: undefined;
		if (!watching && noteNeverParks(ctx)) {
			neverParks = ctx.sessionManager.getSessionId();
		}
		// A key, a click or focus arriving says its person is at the window,
		// which a restart then leaves alone (UNWATCHED_MS).
		unlisten?.();
		unlisten = ctx.ui.onTerminalInput?.((data) => {
			if (meansPresence(data)) watching?.present();
			return undefined;
		});
		loggedAt = undefined;
		begun = true;
		unlistenTalk ??= listenForTalk();
		const before = early;
		early = undefined;
		if (before !== undefined && watching) spoke(before);
	};
	pi.on("session_start", async (_event, ctx) => begin(ctx));
	// Words given as a user's that no extension sent: typed in its
	// window, or said to its host from the launcher. The harness's own
	// carry a header and a peer's steer its frame, which are not the
	// person's, and neither are words pi's command line handed its
	// start, or its host's open, which whoever started it wrote: the
	// log read at the next start leaves the same words out (spoke.ts).
	pi.on("input", async (event, ctx) => {
		stirred();
		if (
			event.source !== "extension" &&
			personSpeaksNow(event.text, undefined, ctx)
		) {
			spoke(Date.now());
		}
		return undefined;
	});
	// Between turns, a run its draining or stale host holds may step off.
	// Only a turn whose tools ran, short of the run's end, asks again.
	heedTurnEnds(pi, () => watching);
	pi.on("agent_start", async () => stirred());
	pi.on("agent_end", async () => stirred());
	pi.on("ui_prompt_start", async () => watching?.prompting(true));
	pi.on("ui_prompt_end", async () => watching?.prompting(false));
	pi.on("session_shutdown", async (event) => {
		// A park its room's node marked the hold for must not outlive a quit.
		if (event.reason === "quit") await watching?.quitting();
		unlisten?.();
		unlisten = undefined;
		unlistenTalk?.();
		unlistenTalk = undefined;
		early = undefined;
		begun = false;
		// Its holder starts it again and says so; pi's hint would repeat it.
		if (watching?.endedItsProcess()) hideResumeHint();
		watching?.stop();
		watching = undefined;
		unnote();
	});
}
