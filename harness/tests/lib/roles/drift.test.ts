/**
 * A session's one move up at a compaction, as its log says it: which
 * sessions may be moved, what the move's entry says of where it went,
 * and how a named kind is said to whoever moves a session.
 */

import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	DRIFT_ENTRY,
	isKindNamed,
	KIND_NAMED,
	type KindNamed,
	MOVE_UP_ENV,
	modelsSetIn,
	movedTo,
	movesUpFrom,
	moveUpOff,
	ROLE_ENTRY,
	sayKindNamed,
} from "../../../lib/roles/index.ts";

const OPUS = { provider: "anthropic", id: "opus" };
const FABLE = { provider: "anthropic", id: "fable" };

/** The entry a start on `role` left, on the model `model` words. */
const started = (role: string, model?: string) => ({
	type: "custom",
	customType: ROLE_ENTRY,
	data: { role, ...(model === undefined ? {} : { model }), rank: 0 },
});

/** The session put on `provider`'s model `modelId`, as a branch keeps it. */
const changed = (provider: string, modelId: string) => ({
	type: "model_change",
	provider,
	modelId,
});

/** The entry a move up left. */
const moved = (
	data: object = { model: "anthropic/fable", effort: "high" },
) => ({
	type: "custom",
	customType: DRIFT_ENTRY,
	data,
});

describe("the row a session may be moved up from", () => {
	it("is the row its start put it on, while it is still on that start's model", () => {
		const branch = [started("find", "anthropic/opus:high")];

		expect(movesUpFrom(branch, OPUS), "the row").toBe("find");
	});

	it("is none for a session no start put on a role", () => {
		const branch = [{ type: "model_change", provider: "anthropic" }];

		expect(movesUpFrom(branch, OPUS), "the row").toBeUndefined();
		expect(movesUpFrom([], OPUS), "of an empty log").toBeUndefined();
	});

	it("is none for a session started on building, which has nowhere up to go", () => {
		const branch = [started("build", "anthropic/opus:high")];

		expect(movesUpFrom(branch, OPUS), "the row").toBeUndefined();
	});

	// The person's choice of a model stands: one put on another model
	// since its start, as by /model, is on no row's model any more.
	it("is none once the session is on another model than its start's", () => {
		const branch = [started("find", "anthropic/opus:high")];

		expect(movesUpFrom(branch, FABLE), "the row").toBeUndefined();
		expect(movesUpFrom(branch, undefined), "on no model").toBeUndefined();
	});

	// Away and back is still the person's choice: the log says a model
	// was chosen since the start, and the one it is on now is theirs.
	it("is none once the person chose another model since its start, though it is back on the start's", () => {
		const branch = [
			started("find", "anthropic/opus:high"),
			changed("anthropic", "fable"),
			changed("anthropic", "opus"),
		];

		expect(movesUpFrom(branch, OPUS), "the row").toBeUndefined();
	});

	// A session started again is put back on its start's model, through
	// the role it names, and both changes are the start's own.
	it("is still its row where its log only says it was put back on the start's model", () => {
		const branch = [
			changed("anthropic", "fable"),
			changed("anthropic", "opus"),
			started("find", "anthropic/opus:high"),
			changed("role", "find"),
			changed("anthropic", "opus"),
		];

		expect(movesUpFrom(branch, OPUS), "the row").toBe("find");
	});

	// The log says no word of who made a change: a move of the
	// harness's own that was put back reads as the person's choice.
	it("is none for a session moved onto building's model and put back, whoever did so", () => {
		const branch = [
			started("find", "anthropic/opus:high"),
			changed("anthropic", "fable"),
			changed("anthropic", "opus"),
		];

		expect(movesUpFrom(branch, OPUS), "the row").toBeUndefined();
		expect(modelsSetIn(branch), "the models it was put on").toEqual([
			FABLE,
			OPUS,
		]);
	});

	// A change to a role is what a restart on a role writes, so a
	// person's own pick of a role, and then of the start's model, is not
	// told from one.
	it("is still its row where the person went by a role back to the start's model", () => {
		const branch = [
			started("find", "anthropic/opus:high"),
			changed("role", "lead"),
			changed("anthropic", "opus"),
		];

		expect(movesUpFrom(branch, OPUS), "the row").toBe("find");
	});

	it("is none once the session has been moved, whatever it is on now", () => {
		const branch = [started("find", "anthropic/opus:high"), moved()];

		expect(movesUpFrom(branch, OPUS), "back on its start's").toBeUndefined();
		expect(movesUpFrom(branch, FABLE), "on the move's").toBeUndefined();
	});

	it("goes by the last entry of its start, which says where the start left it", () => {
		const branch = [
			started("find", "openai/astra:high"),
			started("find", "anthropic/opus:high"),
		];

		expect(movesUpFrom(branch, OPUS), "the row").toBe("find");
	});

	it("is none where the start's entry says no model, or a row there is none of", () => {
		expect(movesUpFrom([started("find")], OPUS), "no model said").toBe(
			undefined,
		);
		expect(
			movesUpFrom([started("ponder", "anthropic/opus")], OPUS),
			"an unknown row",
		).toBeUndefined();
	});
});

describe("whether a machine has turned the move up off", () => {
	const folder = mkdtempSync(join(tmpdir(), "move-up-"));
	const missing = join(folder, "none");
	/** A switch file that says `text`. */
	const switched = (text: string) => {
		const path = join(folder, "switch");
		writeFileSync(path, text);
		return path;
	};

	it("is on with no variable and no switch", () => {
		expect(moveUpOff({}, missing), "whether it is off").toBe(false);
	});

	it("is off where the session's environment says off", () => {
		expect(
			moveUpOff({ [MOVE_UP_ENV]: " off " }, missing),
			"whether it is off",
		).toBe(true);
	});

	it("is off where the machine's switch holds a line off, and on for any other", () => {
		expect(
			["off\n", "# why\n off \n", "on\n", "offline\n", ""].map((text) =>
				moveUpOff({}, switched(text)),
			),
			"whether each is off",
		).toEqual([true, true, false, false, false]);
	});

	it("is on for any other word in the environment", () => {
		expect(
			moveUpOff({ [MOVE_UP_ENV]: "on" }, missing),
			"whether it is off",
		).toBe(false);
	});
});

describe("what a move's entry says of where the session went", () => {
	it("says the model and the effort it was moved to", () => {
		expect(movedTo(moved()), "the move").toEqual({
			model: FABLE,
			level: "high",
		});
	});

	it("says the model alone where the effort is no level", () => {
		const entry = moved({ model: "anthropic/fable", effort: "hardest" });

		expect(movedTo(entry), "the move").toEqual({ model: FABLE });
	});

	it("says nothing of another entry, or one that names no model", () => {
		const others = [
			started("find", "anthropic/opus:high"),
			moved({ effort: "high" }),
			moved({ model: "fable" }),
			{ type: "custom", customType: DRIFT_ENTRY },
			{ type: "message" },
			"moved-on-drift",
		];

		expect(others.map(movedTo), "each reading").toEqual(
			others.map(() => undefined),
		);
	});
});

describe("a kind named as a session compacts", () => {
	const ctx = {} as never;

	/** A bus whose listeners are told what is said on it. */
	function bus(heard: (said: KindNamed) => void) {
		return {
			emit: (channel: string, said: unknown) => {
				if (channel === KIND_NAMED && isKindNamed(said)) heard(said);
			},
		};
	}

	it("is said with its role and the compaction that named it", async () => {
		const said: KindNamed[] = [];

		await sayKindNamed(
			bus((named) => said.push(named)),
			ctx,
			"study",
			"c1",
		);

		expect(
			said.map(({ kind, role, compaction }) => ({ kind, role, compaction })),
			"what was said",
		).toEqual([{ kind: "study", role: "build", compaction: "c1" }]);
	});

	it("waits for what each listener does of it", async () => {
		let done = false;
		const listening = bus((named) => {
			named.moves.push(
				new Promise<void>((resolve) =>
					setTimeout(() => {
						done = true;
						resolve();
					}, 5),
				),
			);
		});

		await sayKindNamed(listening, ctx, "build", "c1");

		expect(done, "the listener finished first").toBe(true);
	});

	it("tells a listener not done in time that its wait is over", async () => {
		let heard: KindNamed | undefined;
		const hanging = bus((named) => {
			heard = named;
			named.moves.push(new Promise(() => {}));
		});
		const quick = bus((named) => {
			heard = named;
			named.moves.push(Promise.resolve());
		});

		await sayKindNamed(quick, ctx, "build", "c1");
		const inTime = heard?.lapsed();
		await sayKindNamed(hanging, ctx, "build", "c1", 5);

		expect(inTime, "over for a listener done in time").toBe(false);
		expect(heard?.lapsed(), "over for one that hung").toBe(true);
	});

	it("goes on past a listener that fails, and past one not done in time", async () => {
		const failing = bus((named) => {
			named.moves.push(Promise.reject(new Error("no table")));
		});
		const hanging = bus((named) => {
			named.moves.push(new Promise(() => {}));
		});

		await sayKindNamed(failing, ctx, "build", "c1");
		await sayKindNamed(hanging, ctx, "build", "c1", 5);
	});

	it("knows what is said of a kind from anything else on the bus", () => {
		const said = {
			kind: "build",
			role: "build",
			compaction: "c1",
			moves: [],
			lapsed: () => false,
		};

		expect(
			[
				said,
				{ ...said, kind: "ponder" },
				{ ...said, moves: 1 },
				{ ...said, lapsed: false },
				null,
			].map(isKindNamed),
			"which are a named kind",
		).toEqual([true, false, false, false, false]);
	});
});
