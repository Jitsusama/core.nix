/**
 * Reload workflow extension: the agent reloads its own session, onto
 * the tree under test when it wants to, and carries on once the reload
 * lands.
 *
 * The `reload` tool asks; when the run ends, `/harness reload` does it:
 * it points pi's entry for this package at the tree for as long as the
 * reload reads the settings, then puts the entry back. A tree is loaded
 * in a pi of its own first, and one that does not load is refused
 * before anything is touched. Every reload ends with the model told
 * which code now runs; a reload the agent asked for comes back as a
 * turn through the job host, so the work goes on, away mode included.
 *
 * While the session runs code other than the install, the footer shows
 * `⇄`, and `/harness` says what runs.
 *
 * A session that runs the install follows it (follow.ts): when it
 * moves, the session reloads itself once nothing would be lost, and
 * says what came in, so nobody has to tell it to. A host's
 * conversations each follow it too, reloading through the host. A
 * room's seat, whose settings name no install, follows the harness its
 * node lays instead, by having its node start it again (room.ts).
 *
 * Work left for a replaced session never ends the process: a rejection
 * nothing watched that is pi's stale-context error is dropped and
 * logged (lib/internal/reload/stale-rejections.ts). In a host the
 * process is the host's, so the host installs that net and no
 * conversation adds a process listener of its own.
 */

import { homedir } from "node:os";
import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { Type } from "@sinclair/typebox";
import { hosted } from "../../lib/core/session/index.ts";
import { whileCurrent } from "../../lib/internal/errors/stale.ts";
import { askedSandbox } from "../../lib/internal/fence/fence-stage.ts";
import {
	faultsInto,
	holdRunningInstall,
	sayHeldOnce,
} from "../../lib/internal/install/held.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { versionLaid } from "../../lib/internal/reload/first-back.ts";
import { askHeldIn, TAKES_TREE } from "../../lib/internal/reload/laid.ts";
import { launcherSays } from "../../lib/internal/reload/launcher-says.ts";
import {
	describeLoaded,
	type Loaded,
} from "../../lib/internal/reload/loaded.ts";
import { noteReload, noteRun } from "../../lib/internal/reload/rest.ts";
import { piPackageSettings } from "../../lib/internal/reload/settings.ts";
import { reloadSlot } from "../../lib/internal/reload/slot.ts";
import { spareStaleRejections } from "../../lib/internal/reload/stale-rejections.ts";
import { withdrawStartAgain } from "../../lib/internal/reload/start-again.ts";
import { SANDBOX_NAMES } from "../../lib/internal/sandbox/sandbox.ts";
import { sessionLeft } from "../../lib/internal/session/left.ts";
import { hideResumeHint } from "../../lib/internal/session/parked-exit.ts";
import {
	isStillMoment,
	STILL_MOMENT,
	STILL_RETURNED,
} from "../../lib/internal/session/still.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import { meansPresence } from "../../lib/ui/terminal-reports.ts";
import { asText, drawInto, renderToolCall } from "../../lib/ui/tool-call.ts";
import { firstText } from "../../lib/ui/tool-result.ts";
import { sayCameUp } from "./came-up.ts";
import {
	type Follower,
	follow,
	stopFollowing,
	WAITING_ENTRY,
} from "./follow.ts";
import {
	hostReloads,
	requestHostedReload,
	settleHostedReload,
} from "./hosted.ts";
import { LAID_ELSEWHERE, laidSaid } from "./kept-said.ts";
import {
	PACKAGE_NAME,
	PACKAGE_ROOT,
	startRuntime,
	tellPiPackages,
	whatRuns,
} from "./lifecycle.ts";
import { keepMcpServersAcrossReloads } from "./mcp.ts";
import { followLaid, type RoomFollower, stopFollowingLaid } from "./room.ts";
import { installedRoots } from "./roots.ts";
import { reloadRules, settingsNameAPackage } from "./rules.ts";
import { sayNotLanded, speaksThrough } from "./says-first.ts";
import { sayStopped } from "./stopped-said.ts";
import {
	COMMAND,
	callOff,
	fencedReloadRefusal,
	HOSTED_RELOAD,
	INSTALLED,
	namesNoTree,
	performReload,
	RELOAD_ARG,
	RELOAD_CALLED_OFF,
	RESTART_ARG,
	type ReloadRun,
	requestReload,
	restartByHand,
	takeForDispatch,
	takeStill,
	treeToLoad,
} from "./transitions.ts";
import { askOnto, sayStartedOnto, startInPlaceOfReload } from "./tree-start.ts";

/**
 * The entry a reload leaves when pi said the session was still while a
 * run was under way, and the reload waited for the run instead.
 */
const OVERRULED_ENTRY = "reload-waited-for-run";

/**
 * The entry a reload leaves as it takes a compaction's still moment,
 * so a session found stopped after a compaction says in its log what
 * holds its run.
 */
const TOOK_STILL_ENTRY = "reload-took-still";

/** Whether a settled run was stopped by the person. */
function settledAborted(event: unknown): boolean {
	return (
		typeof event === "object" &&
		event !== null &&
		"aborted" in event &&
		event.aborted === true
	);
}

export default function reloadWorkflow(pi: ExtensionAPI) {
	if (!hosted())
		spareStaleRejections(
			join(stateDir("reload-workflow"), "stale-rejections.jsonl"),
		);
	keepMcpServersAcrossReloads(pi);
	// The store paths this pi runs from stay rooted while it runs, so a
	// switch's collection can't take them (lib/internal/install/held.ts).
	const held = holdRunningInstall(
		join(stateDir("reload-workflow"), "held-installs"),
	);
	const settings = piPackageSettings();
	let running: Loaded = { root: PACKAGE_ROOT };
	let follower: Follower | undefined;
	// A room's seat follows the harness its node lays, too (room.ts).
	let laid: RoomFollower | undefined;
	// Counted as each session starts and ends, so a start that waited
	// while its session ended, or another began, knows it was replaced.
	let starts = 0;
	// Whether a run has started since the last one settled, from the run's
	// own events, so a reload has more than pi's idle flag to go by (see
	// untilStill).
	let underWay = false;
	const started = () => {
		underWay = true;
	};
	// Prompts open for the person, which a room's seat never quits under.
	let prompts = 0;
	pi.on("ui_prompt_start", () => {
		prompts += 1;
	});
	pi.on("ui_prompt_end", () => {
		prompts = Math.max(0, prompts - 1);
	});
	// When its person was last at this pi's window is heard from its
	// terminal for as long as this runtime listens, and kept in the
	// reload's slot: a room's seat never quits under them (room.ts), and
	// the runtime a reload starts has heard no key.
	let unhearPresent: (() => void) | undefined;
	// A run made is noted with the session, for a session at rest: one
	// that has made none since it last reloaded leaves a lay an hour
	// (lib/internal/reload/rest.ts).
	pi.on("agent_start", (_event, ctx) => {
		started();
		noteRun(ctx);
	});
	pi.on("turn_start", started);
	pi.on("tool_execution_start", started);
	// It never starts a turn: the agent reads it with its next.
	const toAgent = (text: string) =>
		pi.sendMessage({
			customType: RELOAD_CALLED_OFF,
			content: text,
			display: false,
		});
	const run: ReloadRun = {
		underWay: () => underWay,
		overruled: (times: number) =>
			pi.appendEntry(OVERRULED_ENTRY, { times, at: new Date().toISOString() }),
		toAgent,
		// Beside the follower's own reasons, in the entry it writes them to.
		tookBack: (reason: string, data: Record<string, unknown>) => {
			try {
				pi.appendEntry(WAITING_ENTRY, {
					reason,
					...data,
					at: new Date().toISOString(),
				});
			} catch {
				// A stale runtime has no log to write to.
			}
		},
		returned: (session: string) =>
			whileCurrent(() => pi.events.emit(STILL_RETURNED, { session }))(),
	};

	// A reload whose command waits for the session to be still takes the
	// moment a compaction makes at its own end: a session nobody is at
	// has no other (transitions.ts, takeStill). A hosted conversation
	// listens for none: its host reloads it, and a moment said outside
	// the conversation has no slot to read.
	const unlistenStill = hosted()
		? () => {}
		: pi.events.on(STILL_MOMENT, (data) => {
				if (!(isStillMoment(data) && takeStill(data))) return;
				try {
					pi.appendEntry(TOOK_STILL_ENTRY, {
						session: data.session,
						at: new Date().toISOString(),
					});
				} catch {
					// A stale runtime has no log to write to.
				}
			});

	// A closed conversation's slots go with it, so its follower stops
	// first; the host runs on, and a watch left behind would too.
	pi.on("session_shutdown", (_event, ctx) => {
		// pi's bus outlives a reload, and the runtime that comes next
		// listens for itself. First, so a stop that throws leaves none.
		unlistenStill();
		starts += 1;
		// A plain pi's follower outlives its runtime, until the next one's
		// takes its place; what it answers a carry's ask with doesn't, so
		// no ask reaches it through a pi that takes no prompt any more.
		if (hosted()) stopFollowing(ctx);
		else withdrawStartAgain(ctx);
		stopFollowingLaid(ctx);
		unhearPresent?.();
		unhearPresent = undefined;
		// Its hold starts it again and says so; pi's hint would repeat it.
		if (laid?.leaving()) hideResumeHint();
		laid = undefined;
	});

	pi.on("session_start", async (event, ctx) => {
		// A reload in place is noted with the session, whoever asked: its
		// rest counts runs from it (lib/internal/reload/rest.ts).
		if (event.reason === "reload") noteReload(ctx);
		tellPiPackages(settings);
		void sayHeldOnce(held, ctx, {
			fault: faultsInto(
				join(stateDir("reload-workflow"), "held-note-faults.jsonl"),
			),
		});
		// A session this process rolled away from, started again, follows
		// nothing: on 3 November one ran code older than the install, so it
		// saw a move every 30 seconds and reloaded the live session each
		// time, and its start stopped the live session's own follower.
		const id = ctx.sessionManager?.getSessionId?.();
		if (id !== undefined && sessionLeft(id)) return;
		starts += 1;
		const mine = starts;
		// Said by the pi its session asked its node for, and by no other;
		// before any wait, so the mark stands whatever the start then says
		// or runs, and a session long down is told so ahead of what reached
		// it meanwhile, which other extensions hand it as git answers.
		sayCameUp(pi, ctx, running.root);
		// A reload says that it goes through the runtime that is live as
		// it does (says-first.ts).
		speaksThrough(pi, ctx, () => versionLaid(installedRoots(settings)));
		// A room's seat asks its node where its hold was begun while git
		// says what runs, so its follower knows from its first look.
		const socket = hosted() ? undefined : workerSocket();
		const asksHeldIn = socket === undefined ? undefined : askHeldIn(socket);
		await startRuntime(pi, ctx, event.reason, settings, (loaded) => {
			running = loaded;
		});
		// Git takes seconds to say what runs, and a runtime replaced
		// meanwhile follows nothing: entering the follower now would stop
		// the live runtime's and take its place.
		if (mine !== starts) return;
		// A reload that never landed is said by the first start to find
		// its record, once git has said what this one runs.
		sayNotLanded(pi, ctx, () => describeLoaded(PACKAGE_NAME, running));
		// A start its session asked for, on a tree or back on the harness
		// laid, is answered by the pi that start made.
		sayStartedOnto(pi, ctx, running);
		// And what a start asked from outside stopped to go, where it did.
		sayStopped(pi, ctx);
		const following = await follow(pi, ctx, settings, () => running);
		const heldIn = await asksHeldIn;
		if (mine !== starts) return;
		follower = following;
		unhearPresent?.();
		unhearPresent = ctx.ui.onTerminalInput?.((data) => {
			if (meansPresence(data)) reloadSlot().presentAt = Date.now();
			return undefined;
		});
		laid = followLaid(pi, ctx, () => running, {
			heldIn,
			underWay: () => underWay,
			prompting: () => prompts > 0,
			presentAt: () => reloadSlot().presentAt,
			// Read with the session's next turn. Asked to start no turn, pi
			// appends it at once where no run is under way and once the
			// turn under way has its results where one is: handed over
			// bare it would steer that run, and wait as a message the seat
			// then reads as one more thing that keeps it.
			tell: (text, details) =>
				pi.sendMessage(
					{
						customType: LAID_ELSEWHERE,
						content: text,
						display: false,
						details,
					},
					{ triggerTurn: false },
				),
		});
	});

	// The run that asked has ended: hand the request to the command,
	// through pi's prompt path, which is what gives it `reload()`.
	pi.on("agent_settled", async (event, ctx: ExtensionContext) => {
		underWay = false;
		// A hosted conversation's request waits in its own slot, for its host;
		// with none, the install may have moved during the run.
		if (hosted()) {
			if (!settleHostedReload(ctx, settledAborted(event), toAgent)) {
				follower?.consider(true);
			}
			return;
		}
		// The session's own reload waits for a settle, whoever stopped the
		// run, and for anything else it is waiting on.
		if (reloadSlot().request === undefined) {
			// A start the run asked for goes with a run its person stopped.
			if (settledAborted(event) && laid?.drop()) {
				ctx.ui.notify("Start called off: you stopped the run.", "info");
			}
			follower?.consider(true);
			laid?.consider(true);
			return;
		}
		if (settledAborted(event)) {
			if (callOff()) {
				ctx.ui.notify("Reload called off: you stopped the run.", "info");
			}
			return;
		}
		if (takeForDispatch() === undefined) return;
		pi.sendUserMessage(`/${COMMAND} ${RELOAD_ARG}`, {
			expandPromptTemplates: true,
		});
	});

	pi.registerCommand(COMMAND, {
		description:
			"Say which harness code this session runs. `/harness reload` reloads onto it again, so a tree stays a tree; `/harness restart` starts the session again in place now, to take a new install.",
		handler: async (args, ctx) => {
			if (args.trim() === RELOAD_ARG) {
				await performReload(ctx, running, settings, run);
				return;
			}
			if (args.trim() === RESTART_ARG) {
				const { restarting, said } = restartByHand(
					pi.events,
					ctx.sessionManager.getSessionId(),
					ctx.sessionManager.getSessionFile(),
				);
				ctx.ui.notify(said, restarting ? "info" : "warning");
				return;
			}
			running = await whatRuns(settings);
			ctx.ui.notify(describeLoaded(PACKAGE_NAME, running), "info");
		},
	});

	pi.registerTool({
		name: "reload",
		// Wanted only in a session changing this harness: loaded on demand.
		// Its first rule opens with "When", so the on-demand list keeps it.
		exposure: "deferred",
		label: "Reload",
		description:
			"Reload this session's extensions, onto a worktree of this harness or back onto its install, once the current run ends. A tree is loaded in a pi of its own first and refused if it does not load. When the reload lands, a message says which code runs, and the run carries on.",
		promptSnippet:
			"Reload the session onto a harness worktree, or its install, and carry on.",
		// By whether this pi's settings name an install to swap a tree for:
		// where they name none, the rules say what tries a tree instead.
		promptGuidelines: reloadRules(
			settingsNameAPackage(),
			INSTALLED,
			workerSocket() !== undefined && launcherSays(TAKES_TREE),
		),
		parameters: Type.Object({
			reason: Type.String({
				description:
					"Why, in a few words, said back when the reload lands, e.g. 'try the new footer mark'.",
			}),
			onto: Type.Optional(
				Type.String({
					description: `A worktree of this harness to load in place of its install, or "${INSTALLED}" for the install. Left out, the session reloads whatever it runs now.`,
				}),
			),
		}),
		async execute(_toolCallId, params, _signal, onUpdate, ctx) {
			// A host refuses every tree itself, so the fence's refusal is for a
			// session of its own.
			if (hosted()) {
				if (!hostReloads()) throw new Error(HOSTED_RELOAD);
				const text = requestHostedReload(ctx, params.reason, params.onto);
				return { content: [{ type: "text", text }], details: { tree: null } };
			}
			// On a room a reload reads the same folder again, and only a
			// start made again takes the harness its node laid: the seat's
			// follower makes that start, so an ask to take up the newest
			// harness is answered from where it stands and reloads nothing.
			// An empty word and "null" name no tree either, as the reload
			// itself reads them; the install asked for by name is the way
			// through, for a seat that needs its settings read again.
			const stands = namesNoTree(params.onto) ? laid?.atRunsEnd() : undefined;
			if (stands !== undefined) {
				return {
					content: [{ type: "text", text: laidSaid(stands) }],
					details: { tree: null },
				};
			}
			running = await whatRuns(settings);
			const tree = treeToLoad(params.onto, running, ctx.cwd, homedir());
			const fenced = fencedReloadRefusal(
				tree,
				askedSandbox(process.env, SANDBOX_NAMES).name,
			);
			if (fenced !== undefined) throw new Error(fenced);
			const progress = (said: string) =>
				onUpdate?.({ content: [{ type: "text", text: said }], details: {} });
			// On a room no settings entry is there to swap a tree in for:
			// where its launcher takes a tree on a start, the seat is started
			// again on it, and back on the harness laid the same way.
			const start =
				laid === undefined
					? undefined
					: startInPlaceOfReload(params, tree, settings);
			const text =
				laid === undefined || start === undefined
					? await requestReload(params.reason, tree, settings, progress)
					: await askOnto(laid, start, progress);
			return {
				content: [{ type: "text", text }],
				details: { tree: tree ?? null },
			};
		},
		renderCall(args, theme, context) {
			const onto = typeof args.onto === "string" ? args.onto : undefined;
			return renderToolCall(
				{ tool: "reload", subject: onto },
				theme,
				asText(context?.lastComponent),
			);
		},
		renderResult(result, _options, theme, context) {
			return drawInto(
				context?.lastComponent,
				theme.fg("muted", firstText(result).split(". ")[0] ?? ""),
			);
		},
	});
}
