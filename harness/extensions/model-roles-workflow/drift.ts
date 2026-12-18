/**
 * The one move up: a session started on a role, whose compaction's
 * summary names its work as building, put onto what building runs on
 * here.
 *
 * The summary names the kind and the compaction's end says it
 * (extensions/compaction-workflow/kind.ts, over the session's bus);
 * this hears it and moves the session, once the summary is applied
 * and before its next request, which is when a move costs least: the
 * context is at its smallest, and the new model writes it to its
 * cache once.
 *
 * Only up, only once, and only a session still on what its start put
 * it on (lib/roles/drift.ts): one the person put on a model, at its
 * start or since, is theirs. A kind that is not building, a row that
 * names nothing this machine can ask or names what the session runs
 * on already, and a move pi refuses or fails all leave the session
 * as it was, with nothing written: the next compaction asks again.
 * The log keeps the move in an entry of its own, which a start reads
 * for the model to put the session back on (started.ts) and the
 * spend ledger for the role its work is booked to from then.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	DRIFT_ENTRY,
	isKindNamed,
	KIND_NAMED,
	type KindNamed,
	levelAsked,
	type MovedOnDrift,
	movesUpFrom,
	ROLE_PROVIDER,
	type RolesTable,
	type SettledRoles,
	type WorkRole,
} from "../../lib/roles/index.ts";
import {
	isThinkingLevel,
	type ThinkingLevel,
} from "../../lib/thinking/index.ts";

/** The role a session is moved up to. */
const UP: WorkRole = "build";

/** What the move reads of its surroundings. */
export interface DriftDeps {
	/** This machine's table. */
	readonly settled: () => Promise<SettledRoles>;
	/** The words this pi was started with. */
	readonly argv: () => readonly string[];
	/**
	 * What `role` runs on in the session of `ctx` by `table`, among its
	 * own candidates alone where `falls` is false.
	 */
	readonly chosen: (
		role: WorkRole,
		table: RolesTable,
		ctx: ExtensionContext,
		falls: boolean,
	) => Promise<{
		readonly model?: { readonly provider: string; readonly id: string };
		readonly level?: ThinkingLevel;
		readonly rank: number;
	}>;
}

/**
 * Hear the kind each compaction's summary names, and move the session
 * up where it names building.
 */
export function registerMoveUp(pi: ExtensionAPI, deps: DriftDeps): void {
	const moveUp = async ({ kind, role, compaction, ctx }: KindNamed) => {
		if (role !== UP) return;
		const on = ctx.model;
		const from = movesUpFrom(ctx.sessionManager.getBranch(), on);
		if (from === undefined) return;
		const { table } = await deps.settled();
		// Among the row's own candidates alone: the machine's default is
		// no model of building, and the session is left where it is.
		const runs = await deps.chosen(UP, table, ctx, false);
		if (runs.rank < 0 || runs.model === undefined) return;
		const { provider, id } = runs.model;
		if (on?.provider === provider && on.id === id) return;
		const model = ctx.modelRegistry.find(provider, id);
		if (model === undefined) return;
		// Read before the move: pi's sets its settings' default over it.
		const was = pi.getThinkingLevel();
		if (!(await pi.setModel(model))) return;
		// The start's own effort is its caller's, as at the start, and the
		// row's stands where the start named none.
		pi.setThinkingLevel(levelAsked(deps.argv()) ?? runs.level ?? was);
		// The level the session is at, which pi holds to what the model has.
		const effort = pi.getThinkingLevel();
		const moved: MovedOnDrift = {
			from,
			to: UP,
			kind,
			model: `${provider}/${id}`,
			effort: isThinkingLevel(effort) ? effort : was,
			compaction,
		};
		pi.appendEntry(DRIFT_ENTRY, moved);
		if (!ctx.hasUI) return;
		ctx.ui.notify(
			`This session was started for ${ROLE_PROVIDER}/${from} and its work has turned to building, so it now runs on ${moved.model} at ${moved.effort}, which ${ROLE_PROVIDER}/${UP} runs on here. It is moved once, and stays there.`,
			"info",
		);
	};
	// A pi with no bus says no kind, and none is heard.
	pi.events?.on(KIND_NAMED, (said) => {
		if (isKindNamed(said)) said.moves.push(moveUp(said));
	});
}
