/**
 * Line Needs Workflow: a line the person types that asks for something
 * beyond the mission of the session it was typed to goes to the mesh
 * as a need, in their words whole, sent by the harness.
 *
 * Each line a session reads as the person's is judged off the
 * session's own loop (`judge.ts`) against the session's mission
 * (`mission.ts`), and one that asks beyond is carried (`carry.ts`): its
 * need is built from the record, never written by a model, put through
 * the need's road, and the session is told where it went (`told.ts`).
 * Which sessions' lines may leave their machine is the machine's to
 * say (`settings.ts`), read afresh at each line, and on a machine a
 * person sits at only a session shown to be of its realm has its
 * lines read at all (`shown.ts`). A line that stays
 * with its session's quest, and a carried line that reaches a session
 * as a message or as the words it was started with, is kept whole in
 * that quest's own record (`held.ts`), as the mesh hands it and
 * whether or not a run reads it then. The machine's node is told of
 * each line pi's own terminal's input gave the session, and asked
 * whether it holds a line's mark before the line is judged or a
 * carried one kept (`marks.ts`), and a carried line typed on the
 * session's own machine is kept only where that node says its message
 * may leave (`let-by-node.ts`). What holds no word of a line, the
 * machine's count and the session's log, names it by its sum under a
 * key the machine keeps (`lib/internal/firings/line-ref.ts`). Nothing
 * here waits on a line's road: the session reads the line as it
 * always did. A subagent and a pi with no window and no host, as a
 * script's run is, are left alone: no person types to either.
 */

import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { runSideCompletion } from "../../lib/completion/index.ts";
import { hosted } from "../../lib/core/session/host.ts";
import { onRoom } from "../../lib/internal/away/room.ts";
import { firingsFolder, heldSince } from "../../lib/internal/firings/kept.ts";
import {
	LINE_LEAVES,
	LINE_NEED,
	sayLineCounted,
} from "../../lib/internal/firings/line-need.ts";
import {
	lineRef,
	lineRefKey,
	spareLineRefKey,
} from "../../lib/internal/firings/line-ref.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { sessionRealmName } from "../../lib/internal/machine/realm.ts";
import { questsDir, stateDir } from "../../lib/internal/paths.ts";
import { lineWords } from "../../lib/internal/session/said-behind.ts";
import { isSaidLine } from "../../lib/internal/session/said-line.ts";
import { sessionAddress } from "../../lib/mesh/address.ts";
import { isSubagent } from "../../lib/mesh/hand.ts";
import { onHanded } from "../../lib/mesh/handed.ts";
import { lineSha } from "../../lib/mesh/line-need.ts";
import { askMayLeaveAt } from "../../lib/mesh/may-leave.ts";
import { findNeedRoad } from "../../lib/mesh/need-road.ts";
import { nodeSocket } from "../../lib/mesh/node.ts";
import { NODE_FROM_BEFORE, type Vouch } from "../../lib/mesh/typed-mark.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import { carryLine, LINE_JUDGED, type Typed } from "./carry.ts";
import { type Carried, carriedIn, holdCarried, holdTyped } from "./held.ts";
import { keptUnasked, letByNode } from "./let-by-node.ts";
import { carriedVouch, nodeDoor, typedElsewhere, typedVouch } from "./marks.ts";
import { missionOf, questOf } from "./mission.ts";
import { carriesIn, settledLineNeeds } from "./settings.ts";
import { ownHere, type Shown, shownOf } from "./shown.ts";
import { LINE_TOLD, NODE_OLDER_TOLD, TOLD_NODE_OLDER } from "./told.ts";

/**
 * How many carried lines wait for their session to have a quest: a
 * cell started for a need reads the line before it has made one.
 */
const MOST_WAITING = 8;

/**
 * How many carried lines a load remembers it took, so one the mesh
 * says it handed and pi then tells of as a run reads it is taken once.
 */
const MOST_TAKEN = 64;

/**
 * How many lines the terminal gave are remembered until pi reads each
 * as a message: a line typed into a run waits there for the run.
 */
const MOST_UNREAD = 32;

/** How long a session's end waits on lines still on their road. */
const END_WAITS_MS = 10_000;

/** How far back the machine's count is read for a line sent already. */
const SENT_ONCE_MS = 24 * 60 * 60_000;

/** Whether the machine's count holds a need that went for `ref` lately. */
async function wentBefore(ref: string, now: number): Promise<boolean> {
	const rows = await heldSince(firingsFolder(), now - SENT_ONCE_MS);
	return rows.some(
		(row) => row.mechanism === LINE_NEED && row.fired > 0 && row.ref === ref,
	);
}

/**
 * The session a line was typed to, read from its context as the line
 * arrives, or nothing where its quest's record can't be read.
 */
function typedTo(
	ctx: ExtensionContext,
	env: NodeJS.ProcessEnv,
): Typed | undefined {
	const session = ctx.sessionManager.getSessionId();
	const loaded = questOf(session, join(stateDir("quest-workflow"), "sessions"));
	if (loaded === "unreadable") return undefined;
	const { quest } = loaded;
	return {
		session,
		address: sessionAddress(session),
		...(quest !== undefined && { quest }),
		machine: thisMachine(env),
		...(ctx.model !== undefined && {
			own: { provider: ctx.model.provider, id: ctx.model.id },
		}),
		available: ctx.modelRegistry.getAvailable(),
		registry: ctx.modelRegistry,
		branch: () => ctx.sessionManager.getBranch(),
		log: () => ctx.sessionManager.getEntries(),
	};
}

/**
 * Whether the session `typed` is shown to be of the realm named
 * `realm`, read from this machine as its line arrives: nothing on a
 * room, where no list asks it, and of a session that names no realm.
 */
async function shownHere(
	typed: Typed,
	realm: string | undefined,
	room: boolean,
): Promise<Shown | undefined> {
	if (room || realm === undefined) return undefined;
	const own = await ownHere(typed.session, typed.quest, {
		presences: join(stateDir("mesh-workflow"), "presence"),
		quests: questsDir(),
	});
	return shownOf(realm, own);
}

/** Wire the workflow; see the module comment. */
export default function lineNeedsWorkflow(pi: ExtensionAPI): void {
	const env = process.env;
	const bus = pi.events;
	if (isSubagent(env) || !bus) return;
	/** The lines still on their road, waited on as the session ends. */
	const going = new Set<Promise<void>>();
	/** Put `road` among those a session's end waits on, its throw dropped. */
	const under = (road: Promise<void>) => {
		const quiet = road.catch(() => {
			// A context the session replaced throws on use: the line stays
			// the session's alone, as every line did before this.
		});
		going.add(quiet);
		void quiet.finally(() => going.delete(quiet));
	};
	/**
	 * The sums of the lines pi's own terminal's input gave it, each until
	 * pi reads it as a message: nothing in a message says what gave it.
	 */
	const fromTerminal: string[] = [];
	/** Whether the terminal gave the line with the sum `sha`, asked once a line. */
	const terminalGave = (sha: string): boolean => {
		const at = fromTerminal.indexOf(sha);
		if (at >= 0) fromTerminal.splice(at, 1);
		return at >= 0;
	};
	/** Whether this load said the node is an older one, before its note is in the log. */
	let older = false;
	/**
	 * Say once in a session's life, in its window and its log, that the
	 * machine's node answers as one from before marks; answers `vouch`.
	 */
	const olderSaid = (vouch: Vouch, ctx: ExtensionContext): Vouch => {
		if (vouch.kind !== "unvouched" || vouch.why !== NODE_FROM_BEFORE) {
			return vouch;
		}
		const told = ctx.sessionManager
			.getEntries()
			.some(
				(entry) =>
					entry.type === "custom_message" &&
					entry.customType === NODE_OLDER_TOLD,
			);
		if (told || older) return vouch;
		older = true;
		pi.sendMessage(
			{ customType: NODE_OLDER_TOLD, content: TOLD_NODE_OLDER, display: true },
			{ triggerTurn: false },
		);
		return vouch;
	};
	/** The names of the lines on the need's road now. */
	const sending = new Set<string>();
	/** What this session names its lines under where the machine has no key. */
	const spare = spareLineRefKey();
	/** Whether a run is under way, which a note can be steered into. */
	let running = false;
	/** Whether the session is ending, when no note may start a turn. */
	let ending = false;

	/** Carried lines read before their session had a quest to keep them. */
	let waiting: Carried[] = [];
	const keeps = () => ({ root: questsDir(), machine: thisMachine(env) });
	/** The quest this session has loaded, where its record says one. */
	const questNow = (ctx: ExtensionContext) => {
		const loaded = questOf(
			ctx.sessionManager.getSessionId(),
			join(stateDir("quest-workflow"), "sessions"),
		);
		return loaded === "unreadable" ? undefined : loaded.quest;
	};
	/** Keep what waits, once the session has a quest. */
	const keepWaiting = (ctx: ExtensionContext) => {
		if (waiting.length === 0) return;
		const quest = questNow(ctx);
		if (quest === undefined) return;
		for (const carried of waiting) holdCarried(quest, carried, keeps());
		waiting = [];
	};

	/**
	 * Whether this machine's node lets the session keep `carried`, a line
	 * typed on this machine, counted by the line's keyed name where the
	 * node was asked.
	 */
	const nodeLets = async (carried: Carried, ctx: ExtensionContext) => {
		const session = ctx.sessionManager.getSessionId();
		if (keptUnasked(await settledLineNeeds(), onRoom(env))) {
			return { kept: true as const };
		}
		const socket = workerSocket(env) ?? nodeSocket(env);
		const lets = await letByNode(carried.message, {
			ask: (message) => askMayLeaveAt(socket, message),
			wait: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
		});
		const key = await lineRefKey(stateDir("line-needs-workflow"), spare);
		await sayLineCounted(bus, {
			at: new Date().toISOString(),
			mechanism: LINE_LEAVES,
			fired: lets.kept ? 1 : 0,
			session,
			ref: lineRef(key, carried.line.words),
			...(!lets.kept && { why: lets.why }),
		});
		return lets;
	};

	/** The sums of the carried lines this load took, the newest last. */
	const taken: string[] = [];
	/**
	 * Take a carried line this session is handed: its quest's to keep
	 * whole. One this very session sent comes back only as a peer's
	 * quoting of it, and one taken already is not taken again.
	 */
	const takeCarried = (carried: Carried, ctx: ExtensionContext) => {
		const { line } = carried;
		const own = "session" in line ? line.session : undefined;
		if (own === ctx.sessionManager.getSessionId()) return;
		if (taken.includes(line.sha)) return;
		if (taken.length >= MOST_TAKEN) taken.shift();
		taken.push(line.sha);
		const kept = (node?: Vouch) => {
			const held = { ...carried, ...(node !== undefined && { node }) };
			const quest = questNow(ctx);
			if (quest !== undefined) holdCarried(quest, held, keeps());
			else if (waiting.length < MOST_WAITING) waiting.push(held);
		};
		// A line said into the void was typed to no session, so no node
		// holds a mark of it and none is asked.
		if (!("session" in line)) {
			kept();
			return;
		}
		// A node asks no other machine, so a line typed on another is
		// kept at once: it crossed a link, which sends only what its node
		// marked to leave. One typed here crossed nothing, so it is kept
		// only once this machine's node has said its message may leave,
		// and then whether it holds the line's mark, off pi's own loop.
		const door = nodeDoor(env, bus, () => undefined);
		const elsewhere = typedElsewhere(line, door.machine);
		if (elsewhere !== undefined) {
			kept(elsewhere);
			return;
		}
		under(
			(async () => {
				const lets = await nodeLets(carried, ctx);
				if (lets.kept) {
					kept(olderSaid(await carriedVouch(line, door), ctx));
					return;
				}
				// A node that said nothing may yet judge the message: the
				// line is forgotten here, so its next reading asks again.
				const at = lets.again ? taken.indexOf(line.sha) : -1;
				if (at >= 0) taken.splice(at, 1);
			})(),
		);
	};

	/** The session's context, as the last event that gave one had it. */
	let here: ExtensionContext | undefined;
	/** What the mesh handed before any event gave the session's context. */
	const early: Carried[] = [];
	/** Note the session's context, and take what waited for one. */
	const at = (ctx: ExtensionContext) => {
		here = ctx;
		for (const carried of early.splice(0)) takeCarried(carried, ctx);
	};
	pi.on("session_start", async (_event, ctx) => at(ctx));
	// pi tells an extension of a message only where a run reads it, and
	// a need may be put in with no turn, as where a pause holds it:
	// what the mesh says it hands is read here, each message whole,
	// though the model is shown one line of it.
	onHanded(bus, (messages) => {
		for (const message of messages) {
			const carried = carriedIn({
				role: "custom",
				content: message.text,
				details: { messages: [message] },
			});
			if (carried === undefined) continue;
			try {
				if (here !== undefined) {
					takeCarried(carried, here);
					continue;
				}
			} catch {
				// A stale context: pi replaced the session, and the next
				// event's context takes the line.
				here = undefined;
			}
			if (early.length < MOST_WAITING) early.push(carried);
		}
	});

	// What pi's own terminal gave it is told from the rest here alone: a
	// script's prompt over RPC, a host's and an extension's each say so.
	pi.on("input", async (event) => {
		if (event.source !== "interactive") return;
		if (fromTerminal.length >= MOST_UNREAD) fromTerminal.shift();
		fromTerminal.push(lineSha(event.text));
	});

	pi.on("agent_start", async (_event, ctx) => {
		running = true;
		at(ctx);
	});
	pi.on("agent_settled", async (_event, ctx) => {
		running = false;
		at(ctx);
		keepWaiting(ctx);
	});

	// A carried line a run reads, handed by the mesh or as the words the
	// session was started with, which the mesh says of to nobody.
	pi.on("message_start", async (event, ctx) => {
		at(ctx);
		keepWaiting(ctx);
		const carried = carriedIn(event.message);
		if (carried !== undefined) takeCarried(carried, ctx);
	});

	pi.on("message_start", async (event, ctx) => {
		// A print-mode run's prompt, from a file or a pipe, is a script's.
		if (!ctx.hasUI && !hosted()) return;
		const words = lineWords(event.message);
		if (words === undefined || !isSaidLine(words)) return;
		const terminal = terminalGave(lineSha(words));
		const road = (async () => {
			// Read at each line, so a realm taken off the list, or the whole
			// thing switched off, holds from the next line typed.
			const settings = await settledLineNeeds();
			const key = await lineRefKey(stateDir("line-needs-workflow"), spare);
			// A quest's record that won't read may be one kept home.
			const typed = typedTo(ctx, env);
			if (typed === undefined) return;
			const counts: Promise<void>[] = [];
			const door = nodeDoor(env, bus, (row) => {
				counts.push(sayLineCounted(bus, row));
			});
			const read = { words, at: event.message.timestamp, terminal };
			const realm = sessionRealmName(env);
			const room = onRoom(env);
			// Read at each line too: a hypha comes to name its realm, and a
			// presence says its starter's word, while the session lives.
			const shown = await shownHere(typed, realm, room);
			await carryLine(read, typed, {
				carries: carriesIn(settings, realm, room, shown),
				...("settings" in settings && { settings: settings.settings }),
				mission: () =>
					missionOf(
						typed.quest,
						questsDir(),
						ctx.sessionManager.getSessionName() ?? `a session in ${ctx.cwd}`,
					),
				complete: runSideCompletion,
				road: () => findNeedRoad(bus),
				keyed: (line) => lineRef(key, line),
				sending,
				wentBefore: (ref) => wentBefore(ref, Date.now()),
				count: (row) => {
					counts.push(sayLineCounted(bus, row));
				},
				keep: (entry) => pi.appendEntry(LINE_JUDGED, entry),
				vouched: async (line) =>
					olderSaid(
						await typedVouch({ session: typed.session, ...line }, door),
						ctx,
					),
				hold: (line, came) => {
					if (typed.quest === undefined) return;
					holdTyped(
						typed.quest,
						{
							...line,
							address: typed.address,
							session: typed.session,
							machine: typed.machine,
						},
						came,
						keeps(),
					);
				},
				tell: (content, act) =>
					pi.sendMessage(
						{ customType: LINE_TOLD, content, display: true },
						// Steered into a run under way. At rest, only a line the
						// session must act on starts a turn; while pi compacts or
						// the session ends, nothing does, and the note is kept
						// for the next turn to read.
						{
							deliverAs: "steer",
							triggerTurn: !ending && (ctx.isIdle() ? act : running),
						},
					),
				now: Date.now,
			});
			// The road ends once its counts are written, so a session's
			// end, which waits on the road, loses none of them.
			await Promise.all(counts);
		})();
		under(road);
	});

	pi.on("session_shutdown", async (_event, ctx) => {
		ending = true;
		at(ctx);
		keepWaiting(ctx);
		// A reload waits too: what a road reaches is dead once it ends,
		// so a line still out then would leave no count and no note.
		if (going.size === 0) return;
		let timer: NodeJS.Timeout | undefined;
		await Promise.race([
			Promise.all(going),
			new Promise<void>((resolve) => {
				timer = setTimeout(resolve, END_WAITS_MS);
			}),
		]);
		clearTimeout(timer);
	});
}
