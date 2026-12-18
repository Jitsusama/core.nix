/**
 * The mesh: the pi sessions on one machine as peers, coordinating in
 * shared groups without interrupting each other.
 *
 * Sessions working beside each other need to say things like "hold
 * heavy builds for twenty minutes" without typing into each other's
 * terminals, where a message lands in whatever the person is typing and
 * can answer a question left open on screen. So every peer sends
 * through a shared transport (lib/mesh/transport.ts), watches it, and
 * hands the model what reaches it.
 *
 * Into the conversation, not as a prompt. A message is something a peer
 * takes under advisement, so it never keeps a finished run going: pi
 * holds it while the agent works and appends it once the current step's
 * tool results are in, and appends it with no turn at all when the
 * session is idle. Delivered as a prompt instead, it stopped every
 * session it reached: an idle one started a turn about it, a busy one
 * picked it up as a new task at the moment it would have finished, and
 * each answered messages that needed no answer. The exceptions are what
 * an idle peer has to do something about: a question it is the one to
 * answer starts a turn at once, and a finding sent to it, or a question to a group
 * about its work, starts a turn once the mesh settles (see acts.ts).
 *
 * At the attention it bears, never none (lib/mesh/attention.ts), held
 * to what the peer can afford (lib/mesh/damping.ts). What concerns this
 * peer or the whole machine is noted in full. Another peer's own
 * business is a glance: shown on screen at once, and handed to the
 * model as one line with its next turn, whether that is the end of the
 * current step or the start of the next run.
 *
 * Every message goes to a group (lib/mesh/group.ts), never to a peer
 * alone, so what is said stays in a potentially shared space.
 */

import { join } from "node:path";
import { fileURLToPath } from "node:url";
import {
	type ExtensionAPI,
	getAgentDir,
	ProjectTrustStore,
} from "@earendil-works/pi-coding-agent";
import { hosted, sessionEnv } from "../../lib/core/session/index.ts";
import { declareGuards, GUARDS } from "../../lib/internal/guardian/guards.ts";
import { meshRefusal, sessionRealm } from "../../lib/internal/machine/realm.ts";
import { questsDir, stateDir } from "../../lib/internal/paths.ts";
import { doingFolder } from "../../lib/internal/quest/sessions/doing.ts";
import { questWorkspacesRoot } from "../../lib/internal/quest/workspace/workspace-root.ts";
import { carriedTrust } from "../../lib/internal/session/carried-trust.ts";
import { onTurnEnd } from "../../lib/internal/session/turn-end.ts";
import { treeRecordDir } from "../../lib/internal/work-records.ts";
import { nodeClaims } from "../../lib/mesh/gone-elsewhere.ts";
import { isSubagent } from "../../lib/mesh/hand.ts";
import {
	REALM_BEARING,
	realmBearingPlaces,
	realmBearingReader,
} from "../../lib/mesh/realm-bearing.ts";
import { steerRoot } from "../../lib/mesh/steer-root.ts";
import { waitingFolder } from "../../lib/mesh/waiting.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import { registerStandingContext } from "../../lib/prompt/standing.ts";
import {
	SUBAGENT_READY,
	SUBAGENT_REGISTER_DEFAULT_EXTENSION,
} from "../../lib/subagent/events.ts";
import { dropEmptyMessages } from "../../lib/ui/no-empty-messages.ts";
import { SETTLING, type Settling } from "./acts.ts";
import { advisory, MESH_ADVISORY, personsPath } from "./delivery.ts";
import { holdSessionLog } from "./held-log.ts";
import { hearAgainSaid } from "./peer/again.ts";
import { onBus } from "./peer/bus.ts";
import { registerCommands } from "./peer/commands.ts";
import { onFreeze } from "./peer/frozen.ts";
import { createHanding } from "./peer/handing.ts";
import { createHearing } from "./peer/hearing.ts";
import { watchHeavyWork } from "./peer/heavy.ts";
import { registerLocal } from "./peer/local.ts";
import { LOOK_AGAIN_MS, type MeshPaths, WAIT_CHECK_MS } from "./peer/mesh.ts";
import { boundNeedCells } from "./peer/need-cell.ts";
import { createHeads, HEADS_STAND } from "./peer/overlap/heads.ts";
import {
	createNeighbours,
	NEIGHBOURS_STAND,
} from "./peer/overlap/neighbours.ts";
import { createOverlaps, OVERLAP_STANDS } from "./peer/overlap/overlaps.ts";
import { onRuns } from "./peer/runs.ts";
import { announceSensing } from "./peer/sensing.ts";
import { nodeAt, onSessionStart } from "./peer/start.ts";
import { createState } from "./peer/state.ts";
import { createSteerer } from "./peer/steerer.ts";
import { createWaits } from "./peer/waits.ts";

export {
	isEphemeral,
	LEFT_MS,
	LOOK_AGAIN_MS,
	MESH_CLASSIFIER_ENV,
	MESH_ENV,
	type MeshPaths,
	WAIT_CHECK_MS,
} from "./peer/mesh.ts";

/**
 * The machine's mesh and the quest records it reads: the steer inboxes
 * where the machine's node names them, as a room's does, else our own.
 */
export function machinePaths(env: NodeJS.ProcessEnv = process.env): MeshPaths {
	return {
		mesh: stateDir("mesh-workflow"),
		steer: steerRoot(env),
		waiting: waitingFolder(),
		looks: stateDir("looks"),
		claims: nodeClaims(env),
		sessions: join(stateDir("quest-workflow"), "sessions"),
		quests: questsDir(),
		above: questWorkspacesRoot(),
		doing: doingFolder(),
		trees: treeRecordDir(),
	};
}

/** The extension every subagent loads, as its parent's hands. */
export const HAND_EXTENSION = fileURLToPath(
	new URL("./hand.ts", import.meta.url),
);

/**
 * Have every subagent this pi starts load its hands, isolated ones
 * included. The fleet keeps the list, and either may load first: one
 * that loads after this hears the registration, and one that loaded
 * before it says it is ready.
 */
export function registerHands(events: ExtensionAPI["events"] | undefined) {
	if (!events) return;
	events.emit(SUBAGENT_REGISTER_DEFAULT_EXTENSION, HAND_EXTENSION);
	events.on(SUBAGENT_READY, (api) => {
		const register = (api as { registerDefaultExtension?: unknown } | null)
			?.registerDefaultExtension;
		if (typeof register === "function") register(HAND_EXTENSION);
	});
}

/** The extension, on the mesh at these paths. */
export function meshWorkflow(
	paths: MeshPaths = machinePaths(),
	env: NodeJS.ProcessEnv = hosted() ? sessionEnv().snapshot() : process.env,
	settling: Settling = SETTLING,
	waitCheckMs: number = WAIT_CHECK_MS,
	lookAgainMs: number = LOOK_AGAIN_MS,
) {
	return (pi: ExtensionAPI) => {
		// A conversation its host let go with its folder untrusted stays so
		// in the plain pi that takes it up, for that pi alone (carried-trust.ts).
		pi.on("project_trust", async (event) =>
			carriedTrust(event.cwd, {
				saved: (cwd) => new ProjectTrustStore(getAgentDir()).get(cwd),
			}) === "no"
				? { trusted: "no" as const, remember: false }
				: { trusted: "undecided" as const },
		);
		// Not a peer: a subagent is its parent's hands (see hand.ts).
		if (isSubagent(env)) return;
		// A delivery /mesh quiet hides draws nothing, and so takes no row.
		dropEmptyMessages();
		// A realm name no folder may carry would put this peer where no
		// node and no other session looks: say so, and stay off the mesh.
		const refused = meshRefusal(sessionRealm(env));
		if (refused !== undefined) {
			pi.on("session_start", (_event, ctx) => {
				if (ctx.hasUI) ctx.ui.notify(refused, "warning");
			});
			return;
		}
		registerHands(pi.events);
		holdSessionLog(pi);
		declareGuards(GUARDS.meshEndHold, GUARDS.needCellSpend);
		// A cell a need started is held to its spend bound (peer/need-cell.ts).
		boundNeedCells(pi);
		const m = createState(pi, paths, env, settling, waitCheckMs, lookAgainMs);
		// What to do with a delivery, said once rather than after each, and
		// only to a peer: a session off the mesh gets no deliveries (round
		// 000015 on #2668, C).
		registerStandingContext(pi, MESH_ADVISORY, () =>
			m.peer === undefined
				? null
				: advisory(personsPath(m.peer), workerSocket(env) !== undefined),
		);
		// The person's standing words to every session of the realm, from
		// the one document its node keeps, whatever hypha a session extends
		// or none (lib/mesh/realm-bearing.ts).
		registerStandingContext(
			pi,
			REALM_BEARING,
			realmBearingReader(realmBearingPlaces(env)),
		);
		// Who else is on this session's quest, read before each run and
		// ahead of the note that says it: pi runs a run's handlers in the
		// order they were made, each to its end.
		const overlaps = createOverlaps(m);
		pi.on("before_agent_start", () => overlaps.refresh());
		registerStandingContext(pi, OVERLAP_STANDS, () => overlaps.said());
		// Where this session's unmerged head clashes with another cell's,
		// asked beside a run and as one ends, and said at the next prompt.
		const heads = createHeads(m);
		pi.on("before_agent_start", () => heads.look());
		m.atRunEnd.push(() => heads.look());
		registerStandingContext(pi, HEADS_STAND, () => heads.said());
		// A new hypha's session is told once of the live cells whose
		// work reads closest to its own, before it builds.
		const neighbours = createNeighbours(m);
		pi.on("before_agent_start", () => neighbours.refresh());
		registerStandingContext(pi, NEIGHBOURS_STAND, () => neighbours.said());
		const handing = createHanding(m);
		const waits = createWaits(m);
		m.atRunEnd.push(() => void waits.judgeOwn());
		const hearing = createHearing(m, handing);
		const steerer = createSteerer(m);
		// A steer's words that asked no turn are said heard by the turn
		// that read them (peer/no-turn.ts).
		onTurnEnd(pi, steerer.wordsHeard);
		registerCommands(m, handing);
		const heavy = watchHeavyWork(m);
		const sensing = announceSensing(m);
		onSessionStart(m, {
			...waits,
			...handing,
			...steerer,
			...hearing,
			...heavy,
			...sensing,
		});
		// A park its room's node freezes it at, lived through, until the
		// peer's shutdown stops the hearing (peer/frozen.ts).
		const unfreeze = onFreeze(m, nodeAt(env));
		onRuns(m, { ...handing, ...hearing, ...heavy, ...sensing, unfreeze });
		onBus(m, handing);
		// What its seat's follower answers an ask from outside to begin
		// again goes to the cell that asked.
		hearAgainSaid(m);
		registerLocal(m, { ...waits, ...hearing });
	};
}

export default meshWorkflow();
