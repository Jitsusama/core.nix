/**
 * What the kind of work a start names chooses for it: the role the
 * kind folds to (lib/roles/kinds.ts), named as the model its session
 * runs on, and only where the machine it lands on takes one.
 *
 * A role named as a model, `role/find`, is resolved by the harness of
 * the machine a session starts on. A pi whose harness is from before
 * roles knows no such model and ends at once, so a start that named
 * one there would begin nothing where the same start naming none
 * began. Every machine takes up a new harness in its own time, and
 * one a person works at may be held back for days. So a role goes
 * only where the landing machine's own sessions say a start there
 * takes one (presence-code.ts), and the start names no model anywhere
 * else, as every start did before a kind was said.
 *
 * What a machine's next start loads is read from the session there
 * whose code was loaded last, among those that run what their machine
 * starts a session on: a living one, and not one that says it waits
 * on its install or cannot follow it, since such a session may run a
 * tree of its own that no start there loads. A machine laid a new
 * harness that no session has loaded yet reads as the old one, and a
 * machine whose sessions this one knows only by a stub reads as
 * saying nothing: both name no model, which begins as before.
 */

import { join } from "node:path";
import { thisMachine } from "../internal/machine/machine.ts";
import { stateDir } from "../internal/paths.ts";
import {
	isWorkKind,
	ROLE_PROVIDER,
	roleOfKind,
	WORK_KINDS,
	type WorkKind,
} from "../roles/index.ts";
import { createPresences, type Presence } from "./presence.ts";
import { TAKES_ROLE } from "./presence-code.ts";
import type { SproutAnswer } from "./sprout.ts";

/**
 * Why a start begins nothing for the `kind` it was asked with, where
 * that is no kind of work or none was said: the kinds there are, and
 * the ask that works.
 */
export function kindRefused(kind: unknown, tool: string): string | undefined {
	if (isWorkKind(kind)) return undefined;
	const said =
		kind === undefined ? "names no kind of work" : "names a kind that is none";
	return `this call ${said}, and the kind chooses what the new session runs on. Call ${tool} again as it was, with kind set to one of ${WORK_KINDS.join(", ")}.`;
}

/** What of a presence says which machine it is on and what a start there takes. */
export type StartSaid = Pick<
	Presence,
	"state" | "code" | "machine" | "relayedFrom"
>;

/**
 * Whether a session started on `machine` now takes a role as its
 * model, as `presences` say it: the word of the session there whose
 * code was loaded last, among those running what the machine starts a
 * session on. A session with no machine named runs on `here`.
 */
export function startsTakeRole(
	presences: readonly StartSaid[],
	machine: string,
	here: string,
): boolean {
	let newest: { loaded: number; takes: boolean } | undefined;
	for (const presence of presences) {
		const code = presence.code;
		if (presence.state === "parked" || code === undefined) continue;
		if ((presence.relayedFrom ?? presence.machine ?? here) !== machine) {
			continue;
		}
		if (code.follow === "waiting" || code.follow === "cannot") continue;
		const loaded = Date.parse(code.loaded ?? code.since);
		if (!Number.isFinite(loaded)) continue;
		if (newest !== undefined && newest.loaded >= loaded) continue;
		newest = { loaded, takes: code.takes?.includes(TAKES_ROLE) === true };
	}
	return newest?.takes === true;
}

/** Whether a session started on a machine now takes a role as its model. */
export type TakesRole = (machine: string) => Promise<boolean>;

/**
 * {@link startsTakeRole} asked of the presences this machine holds.
 * Presences that can't be read say nothing, so no role is named.
 */
export const takesRoleHere: TakesRole = async (machine) => {
	const presences = await createPresences(
		join(stateDir("mesh-workflow"), "presence"),
	)
		.listed()
		.catch(() => []);
	return startsTakeRole(presences, machine, thisMachine());
};

/** How a mycelium from before a sprout named a model says it takes none. */
const NO_MODEL_TAKEN = /unexpected argument '--model/u;

/**
 * Whether `answer` is this machine's mycelium taking no model on a
 * sprout, which its parser says before it asks any node, so nothing
 * began and the same start naming none begins no second.
 */
export function tookNoModel(answer: SproutAnswer): boolean {
	return !(answer.ok || answer.mayLand) && NO_MODEL_TAKEN.test(answer.reason);
}

/** What a kind chose for a start. */
interface KindChose {
	/** The model the start names: the kind's role, where its machine takes one. */
	readonly model?: string;
	/** What the start's answer says of it. */
	readonly said: string;
}

/** Where a start lands, as far as its asker knows before it asks. */
interface Landing {
	/**
	 * The machine it starts on, where that is known: the one it names,
	 * or its asker's own where nothing else places it. Unknown where
	 * its node places it.
	 */
	readonly machine?: string;
	/** The asker's own machine, for telling it from one named. */
	readonly here: string;
}

/** `kind` as the model a start names: its role, as `role/find`. */
export function modelOfKind(kind: WorkKind): string {
	return `${ROLE_PROVIDER}/${roleOfKind(kind)}`;
}

/**
 * What `kind` chooses for a start that lands as `landing` says: its
 * role named as the model, where `takes` says a start on that machine
 * takes one, and otherwise no model, with why in the words its answer
 * says.
 */
export async function kindChose(
	kind: WorkKind,
	landing: Landing,
	takes: TakesRole | undefined,
): Promise<KindChose> {
	const model = modelOfKind(kind);
	const { machine } = landing;
	if (machine === undefined) {
		return {
			said: `Its kind, ${kind}, chose no model: its node places it, and nothing here says what the machine it lands on takes, so it runs on what that machine starts a session on. Name a machine to have the kind choose.`,
		};
	}
	const on = machine === landing.here ? "this machine" : machine;
	if (takes === undefined || !(await takes(machine))) {
		return {
			said: `Its kind, ${kind}, chose no model: no session on ${on} says a start there takes a kind yet, and a pi from before one ends at once on ${model}, so it runs on what ${on} starts a session on.`,
		};
	}
	return {
		model,
		said: `Its kind, ${kind}, went as ${model}: it runs on what the table of ${on} names for that kind of work.`,
	};
}
