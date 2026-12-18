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
 * start or since, is theirs, which is read again just before pi is
 * asked, since the table and the credentials are waited on first. A
 * kind that is not building, a row that names nothing this machine
 * can ask or names what the session runs on already, a machine whose
 * own rows can't be read, a compaction that went on before the move
 * could be made, and a move pi refuses or fails all leave the session
 * as it was, with nothing written: the next compaction asks again. A
 * move the log would not keep, or one pi fails part way, is put back,
 * and a session put back is left there for good, its log no longer
 * telling it from one the person put on a model. pi's own move can't
 * be called back once asked, so one still being made as the compaction
 * goes on lands when pi answers, unless the person has put the session
 * on a model meanwhile, which it is then put back on. Where the
 * session has a window and a reason to hear, it is told why it stays,
 * never in an error's own words, which may be a credential tool's.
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
	modelsSetIn,
	movesUpFrom,
	ROLE_PROVIDER,
	type RolesTable,
	type SettledRoles,
	MOVED_UP_TO as UP,
	type WorkRole,
	wasMovedUp,
} from "../../lib/roles/index.ts";
import {
	isThinkingLevel,
	type ThinkingLevel,
} from "../../lib/thinking/index.ts";

/** How a notice of a move undone ends, the session back where it was. */
const BACK = "so it is back on what it ran on.";

/** How it ends where pi would not put the session back. */
const NOT_BACK = "and pi would not put it back on what it ran on.";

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
	/** Tell a session with a screen `why` it is left where it is. */
	const stays = (ctx: ExtensionContext, why: string) => {
		if (!ctx.hasUI) return;
		ctx.ui.notify(
			`This session's work has turned to building, and it is not moved onto what ${ROLE_PROVIDER}/${UP} runs on here: ${why}`,
			"warning",
		);
	};

	const moveUp = async (named: KindNamed) => {
		try {
			await attempt(named);
		} catch {
			// The table or the credentials could not be read: nothing was
			// asked of pi, and the next compaction asks again.
			stays(named.ctx, "what that is could not be worked out.");
		}
	};

	const attempt = async ({
		kind,
		role,
		compaction,
		ctx,
		lapsed,
	}: KindNamed) => {
		if (role !== UP) return;
		/** The row the session may be moved up from, as it stands now. */
		const row = () => movesUpFrom(ctx.sessionManager.getBranch(), ctx.model);
		if (row() === undefined) return;
		const { table, warning } = await deps.settled();
		// The shipped row is not what building runs on here, and a move is
		// for good: the next compaction asks again once the rows are read.
		if (warning !== undefined) {
			stays(
				ctx,
				`this machine's own rows are not read, so what that is is not known (${warning}).`,
			);
			return;
		}
		// Among the row's own candidates alone: the machine's default is
		// no model of building, and the session is left where it is.
		const runs = await deps.chosen(UP, table, ctx, false);
		if (runs.rank < 0 || runs.model === undefined) return;
		const { provider, id } = runs.model;
		const model = ctx.modelRegistry.find(provider, id);
		if (model === undefined) return;
		// Read again, the table and the credentials having been waited on:
		// the person may have put it on a model since, which is theirs.
		const on = ctx.model;
		const from = row();
		if (from === undefined || on === undefined) return;
		if (on.provider === provider && on.id === id) return;
		if (lapsed()) {
			stays(
				ctx,
				"its compaction went on before the move could be made, and the next one asks again.",
			);
			return;
		}
		const to = `${provider}/${id}`;
		// Read before the move: pi's sets its settings' default over it.
		const was = pi.getThinkingLevel();
		/** Whether the session is on the model of building. */
		const there = () => ctx.model?.provider === provider && ctx.model.id === id;
		const set = modelsSetIn(ctx.sessionManager.getBranch()).length;
		try {
			if (!(await pi.setModel(model))) {
				stays(ctx, `pi would not move it onto ${to}.`);
				return;
			}
		} catch {
			// pi puts a session on the model before it writes the change to
			// its log, so a move that throws may have been made all the same.
			if (!there()) {
				stays(ctx, `pi's move onto ${to} failed.`);
				return;
			}
			const back = await putBack(on, was);
			stays(ctx, `pi's move onto ${to} failed, ${back ? BACK : NOT_BACK}`);
			return;
		}
		// pi was waited on, perhaps past the compaction's own wait: another
		// compaction's move may have landed first, which is the one kept.
		const branch = ctx.sessionManager.getBranch();
		if (wasMovedUp(branch)) return;
		// And the person may have put it on a model meanwhile, which is
		// theirs: every change but this move's own is one.
		const theirs = modelsSetIn(branch)
			.slice(set)
			.filter((one) => one.provider !== provider || one.id !== id)
			.at(-1);
		if (theirs !== undefined) {
			const chosen = `${theirs.provider}/${theirs.id}`;
			// At the level pi gives that model, as their own choice of it did.
			const back = !there() || (await putOn(theirs, ctx));
			stays(
				ctx,
				`it was put on ${chosen} while pi was making the move, ${back ? "so it is back on that." : "and pi would not put it back on that."}`,
			);
			return;
		}
		let moved: MovedOnDrift;
		try {
			// The start's own effort is its caller's, as at the start, and
			// the row's stands where the start named none.
			pi.setThinkingLevel(levelAsked(deps.argv()) ?? runs.level ?? was);
			// The level the session is at, which pi holds to what the model has.
			const effort = pi.getThinkingLevel();
			moved = {
				from,
				to: UP,
				kind,
				model: to,
				effort: isThinkingLevel(effort) ? effort : was,
				compaction,
			};
			pi.appendEntry(DRIFT_ENTRY, moved);
		} catch {
			// A move the log does not keep is one no start, no later
			// compaction and no ledger knows of, so it is undone.
			const back = await putBack(on, was);
			stays(
				ctx,
				`the move onto ${to} could not be kept in its log, ${back ? BACK : NOT_BACK}`,
			);
			return;
		}
		if (!ctx.hasUI) return;
		ctx.ui.notify(
			`This session was started for ${ROLE_PROVIDER}/${from} and its work has turned to building, so it now runs on ${moved.model} at ${moved.effort}, which ${ROLE_PROVIDER}/${UP} runs on here. It is moved once, and stays there.`,
			"info",
		);
	};

	/** Put the session back on `on` at `level`. Answers whether it is there. */
	const putBack = async (
		on: NonNullable<ExtensionContext["model"]>,
		level: ReturnType<ExtensionAPI["getThinkingLevel"]>,
	) => {
		try {
			if (!(await pi.setModel(on))) return false;
			pi.setThinkingLevel(level);
			return true;
		} catch {
			// pi holds no credentials for it any more, or its runtime has
			// ended: the session stays where the move left it, which is said.
			return false;
		}
	};

	/**
	 * Put the session on the model the person chose, `named`, at the
	 * level pi gives it. Answers whether it is there.
	 */
	const putOn = async (
		named: { readonly provider: string; readonly id: string },
		ctx: ExtensionContext,
	) => {
		const model = ctx.modelRegistry.find(named.provider, named.id);
		if (model === undefined) return false;
		try {
			return await pi.setModel(model);
		} catch {
			return false;
		}
	};

	// A pi with no bus says no kind, and none is heard.
	const unlisten = pi.events?.on(KIND_NAMED, (heard) => {
		if (isKindNamed(heard)) heard.moves.push(moveUp(heard));
	});
	// pi's bus outlives a reload, and the runtime that comes next
	// listens for itself: left on, this one would move the session too.
	if (unlisten !== undefined) pi.on("session_shutdown", () => unlisten());
}
