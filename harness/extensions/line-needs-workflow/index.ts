/**
 * Line Needs Workflow: a line the person types that asks for something
 * beyond the mission of the session it was typed to goes to the mesh
 * as a need, in their words whole, sent by the harness.
 *
 * Each line a session reads as the person's is judged off the
 * session's own loop (`judge.ts`) against the session's mission
 * (`mission.ts`), and one that asks beyond is carried (`carry.ts`): its
 * need is built from the record, never written by a model, put through
 * the mesh's door, and the session is told where it went (`told.ts`).
 * Which sessions' lines may leave their machine is the machine's to
 * say (`settings.ts`). Nothing here waits on a line's road: the session
 * reads the line as it always did, and a subagent, which no person
 * types to, is left alone.
 */

import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { runSideCompletion } from "../../lib/completion/index.ts";
import { onRoom } from "../../lib/internal/away/room.ts";
import { sayLineCounted } from "../../lib/internal/firings/line-need.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { sessionRealmName } from "../../lib/internal/machine/realm.ts";
import { questsDir, stateDir } from "../../lib/internal/paths.ts";
import { lineWords } from "../../lib/internal/session/said-behind.ts";
import { isSaidLine } from "../../lib/internal/session/said-line.ts";
import { loadedQuest, sessionAddress } from "../../lib/mesh/address.ts";
import { isSubagent } from "../../lib/mesh/hand.ts";
import { findNeedDoor } from "../../lib/mesh/need-door.ts";
import { carryLine, LINE_JUDGED, type Typed } from "./carry.ts";
import { missionOf } from "./mission.ts";
import { carriesIn, settledLineNeeds } from "./settings.ts";
import { LINE_TOLD } from "./told.ts";

/** How long a session's end waits on lines still on their road. */
const END_WAITS_MS = 10_000;

/** The session a line was typed to, read from its context as the line arrives. */
function typedTo(ctx: ExtensionContext, env: NodeJS.ProcessEnv): Typed {
	const session = ctx.sessionManager.getSessionId();
	const quest = loadedQuest(
		session,
		join(stateDir("quest-workflow"), "sessions"),
	);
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
	};
}

/** Wire the workflow; see the module comment. */
export default function lineNeedsWorkflow(pi: ExtensionAPI): void {
	const env = process.env;
	const bus = pi.events;
	if (isSubagent(env) || !bus) return;
	const settled = settledLineNeeds();
	/** The lines still on their road, waited on as the session ends. */
	const going = new Set<Promise<void>>();

	pi.on("message_start", async (event, ctx) => {
		const words = lineWords(event.message);
		if (words === undefined || !isSaidLine(words)) return;
		const road = (async () => {
			const settings = await settled;
			const typed = typedTo(ctx, env);
			await carryLine({ words, at: event.message.timestamp }, typed, {
				carries: carriesIn(settings, sessionRealmName(env), onRoom(env)),
				...("settings" in settings && { settings: settings.settings }),
				mission: () =>
					missionOf(
						typed.quest,
						questsDir(),
						ctx.sessionManager.getSessionName() ?? `a session in ${ctx.cwd}`,
					),
				complete: runSideCompletion,
				door: () => findNeedDoor(bus),
				count: (row) => sayLineCounted(bus, row),
				keep: (entry) => pi.appendEntry(LINE_JUDGED, entry),
				tell: (content, act) =>
					pi.sendMessage(
						{ customType: LINE_TOLD, content, display: true },
						// Steered into the run that reads the line; at rest, only a
						// line the session must act on starts a turn.
						{ deliverAs: "steer", triggerTurn: act || !ctx.isIdle() },
					),
				now: Date.now,
			});
		})().catch(() => {
			// A context the session replaced throws on use: the line stays
			// the session's alone, as every line did before this.
		});
		going.add(road);
		void road.finally(() => going.delete(road));
	});

	pi.on("session_shutdown", async (event) => {
		// A reload leaves each road running, and it lands all the same.
		if (event.reason === "reload" || going.size === 0) return;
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
