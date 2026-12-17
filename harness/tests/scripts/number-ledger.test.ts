/**
 * The one change of the ledger's shape as it is run with no session: by
 * hand, under the cap it is told on what the drives may write. A ledger
 * in a folder it is given is numbered with its sums read before and
 * after, the run says how to put it back, and that command does.
 */

import {
	existsSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	statSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	NUMBERED_NAME,
	numberHere,
	settleNumbered,
} from "../../extensions/spend-workflow/number.ts";
import { type Db, openDb } from "../../lib/core/internal/sqlite/db.ts";
import { openTurnStore } from "../../lib/core/observability/ledger/index.ts";
import { numberLedger } from "../../lib/core/observability/ledger/number.ts";
import {
	endsWith,
	numberAgreeing,
	numberArguments,
} from "../../scripts/number-ledger.ts";
import {
	callAged,
	readRows,
	turnAged,
} from "../core/observability/ledger/aged.ts";

let dir: string;

/** A cap no run here comes near, on drives that write nothing else. */
const UNDER_CAP = { capBytes: 1024 ** 3, drivesWrote: () => 0 };

beforeEach(async () => {
	dir = mkdtempSync(join(tmpdir(), "number-ledger-"));
	const store = await openTurnStore(join(dir, "ledger.db"));
	await store.recordTurns([turnAged("t1", 2, 1), turnAged("t2", 1, 2)]);
	await store.recordCalls([callAged("c1", 1)]);
	await store.close();
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** The shape the ledger says it stands in. */
const shape = async (): Promise<number | undefined> =>
	(
		await readRows<{ user_version: number }>(
			join(dir, "ledger.db"),
			"PRAGMA user_version",
		)
	)[0]?.user_version;

const record = () => JSON.parse(readFileSync(join(dir, NUMBERED_NAME), "utf8"));

describe("numbering the ledger with no session", () => {
	it("is refused where it is told no cap", async () => {
		expect(await numberHere({}, dir)).toEqual({
			kind: "refused",
			why: "A change of shape is told before it runs how many bytes the drives may write, and this one was not.",
		});
		expect(await shape()).toBe(0);
	});

	it("numbers under the cap it is told, its sums as they were, and says how to put it back", async () => {
		const agreeing = await numberAgreeing({ ...UNDER_CAP, agree: true }, dir);

		expect(agreeing.apart).toEqual([]);
		expect(agreeing.putBack).toBe(
			`node scripts/number-ledger.ts --back --cap BYTES --dir ${dir}`,
		);
		expect(await shape()).toBe(1);
		expect(record()).toMatchObject({
			shape: 1,
			back: false,
			whole: true,
			rows: { turns: 2, tool_calls: 1, inner_calls: 0, dropped_calls: 0 },
			drives: { cap: 1024 ** 3, wrote: 0 },
		});
	});

	it("puts a numbered ledger back by the command it said", async () => {
		await numberHere(UNDER_CAP, dir);

		const back = await numberAgreeing(
			{ ...UNDER_CAP, agree: true, back: true },
			dir,
		);

		expect(back.apart).toEqual([]);
		expect(back.putBack).toBeUndefined();
		expect(await shape()).toBe(0);
		expect(record()).toMatchObject({ shape: 0, back: true, whole: true });
	});

	it("ends past its cap with the ledger as it was, and says so in its record", async () => {
		let wrote = 0;

		const settled = await numberHere(
			{
				capBytes: 10,
				drivesWrote: () => {
					wrote += 100;
					return wrote;
				},
			},
			dir,
		);

		expect(settled).toMatchObject({
			kind: "ran",
			record: { shape: 0, whole: false },
		});
		expect(record().paused).toMatch(/past the cap of 10\.$/);
		expect(await shape()).toBe(0);
	});

	it("reads what a run by hand is asked, the way back among it", () => {
		expect(numberArguments(["--cap", "5", "--back", "--dir", "/d"])).toEqual({
			minutes: 20,
			capBytes: 5,
			dir: "/d",
			back: true,
		});
		expect(numberArguments(["--cap", "5"])).toEqual({
			minutes: 20,
			capBytes: 5,
		});
		expect(numberArguments(["--forward"])).toEqual({ stray: "--forward" });
		expect(numberArguments(["--night"])).toEqual({ stray: "--night" });
		expect(numberArguments(["--night", "--cap", "5"])).toEqual({
			stray: "--night",
		});
	});

	it("takes no cap and no minutes that bound nothing", () => {
		expect(numberArguments(["--cap", "Infinity"])).toEqual({ stray: "--cap" });
		expect(numberArguments(["--cap", "5", "--minutes", "1e999"])).toEqual({
			stray: "--minutes",
		});
	});

	it("makes no ledger in a folder that holds none, asked for its sums", async () => {
		rmSync(join(dir, "ledger.db"));

		const agreeing = await numberAgreeing({ ...UNDER_CAP, agree: true }, dir);

		expect(agreeing).toEqual({ settled: { kind: "none" } });
		expect(existsSync(join(dir, "ledger.db")), "no ledger is made").toBe(false);
	});

	it("asks room for the first shape's size on the way back, three times what it asks to number", async () => {
		await numberHere(UNDER_CAP, dir);
		const needs = async (back: boolean): Promise<number> => {
			const settled = await settleNumbered(
				dir,
				{ ...UNDER_CAP, room: () => 0 },
				back,
			);
			const why = settled.kind === "refused" ? settled.why : "";
			return Number(why.match(/needs (\d+) bytes free/)?.[1]);
		};
		const spare = 256 * 1024 ** 2;

		expect((await needs(true)) - spare).toBe(
			3 * ((await needs(false)) - spare),
		);
		expect(await shape()).toBe(1);
	});

	it("ends 3 where the ledger was not changed, a sum apart or not, and 1 where a changed ledger's sum is", () => {
		const held = { settled: { kind: "held" } } as const;
		const whole = {
			settled: { kind: "ran", record: { whole: true } },
		} as unknown as Parameters<typeof endsWith>[0];

		expect(endsWith({ ...held, apart: ["whole"] })).toBe(3);
		expect(endsWith(held)).toBe(3);
		expect(endsWith({ ...whole, apart: ["whole"] })).toBe(1);
		expect(endsWith({ ...whole, apart: [] })).toBe(0);
	});
});

describe("folding the new file's log into the ledger", () => {
	/** How long a step and an ask of the fold wait here, and how often it is asked. */
	const SOON = { waitsMs: 50, folds: 2 };
	const ledger = (): string => join(dir, "ledger.db");
	const logBytes = (): number => statSync(`${ledger()}-wal`).size;
	let other: Db | undefined;

	/** A session that began a read of the ledger and has not ended it. */
	const reading = async (): Promise<Db> => {
		other = await openDb(ledger());
		await other.exec("BEGIN");
		await other.all("SELECT count(*) FROM turns");
		return other;
	};

	/** Number the ledger under a cap it comes nowhere near, waiting as little as {@link SOON} says. */
	const numbered = (more: Parameters<typeof settleNumbered>[1] = {}) =>
		settleNumbered(dir, { ...UNDER_CAP, ...SOON, ...more });

	afterEach(async () => {
		await other?.close().catch(() => undefined);
		other = undefined;
	});

	it("says how often it asked the fold where nothing held the log", async () => {
		await numbered();

		expect(record()).toMatchObject({ shape: 1, whole: true, folds: 1 });
		expect(record()).not.toHaveProperty("unfolded");
		expect(record()).not.toHaveProperty("puttingIn");
	});

	it("ends 5 and not whole where a reader held the log through every ask, and keeps no figure of the put-in", async () => {
		await reading();

		const settled = await numbered();

		expect(record()).toMatchObject({ shape: 1, whole: false, folds: 2 });
		expect(record().unfolded).toBe(
			"The new file is in the ledger's place, and its log was not folded in: a reader held it through 2 asks. A later run folds it first, under its own cap, where no session's close has by then.",
		);
		expect(record()).not.toHaveProperty("putIn");
		expect(readdirSync(dir)).not.toContain("ledger-put-in.json");
		expect(endsWith({ settled })).toBe(5);
	});

	it("folds the log a run left before it does anything else, and says so", async () => {
		const reader = await reading();
		await numbered();
		await reader.exec("COMMIT");
		const left = logBytes();
		// Under a cap the fold would pass, nothing so much as opens the
		// ledger: an open commits, and a commit can fold the log itself.
		const capped = await numbered({ logBytes: 0, capBytes: 1 });
		const after = logBytes();

		await numbered({ logBytes: 0 });

		expect(capped.kind).toBe("refused");
		expect(after).toBe(left);

		expect(left).toBeGreaterThan(0);
		expect(record()).toMatchObject({
			whole: false,
			foldedFirst: { folds: 1 },
			paused:
				"The ledger already keeps its sessions as numbers, so it is left as it was.",
		});
		expect(record().foldedFirst.wal).toBeGreaterThanOrEqual(left);
		expect(logBytes()).toBeLessThan(left);
	});

	it("is refused where the log a run left is still held, or folding it would pass the cap", async () => {
		await reading();
		await numbered();
		const left = logBytes();

		const whys = [
			await numbered({ logBytes: 0 }),
			await numbered({ logBytes: 0, capBytes: 1 }),
		].map((refused) => ("why" in refused ? refused.why : refused.kind));

		expect(whys).toEqual([
			expect.stringMatching(
				/^The ledger's log holds \d+ bytes a run left unfolded, and a reader held it through 2 asks more\.$/,
			),
			expect.stringMatching(
				/^Folding in the \d+ bytes of log a run left would take the drives past the cap of 1\.$/,
			),
		]);
		expect(logBytes()).toBeGreaterThanOrEqual(left);
	});

	it("says the new file was being put in where the run died there", async () => {
		other = await openDb(ledger());
		const writer = other;

		await expect(
			numbered({
				held: async (when) => {
					if (when === "before") await writer.exec("BEGIN IMMEDIATE");
				},
			}),
		).rejects.toThrow();

		expect(record()).toMatchObject({
			puttingIn: { file: expect.any(Number) },
			failed: { ledger: "not known: the new file was being put in" },
		});
		await writer.exec("ROLLBACK");
		expect(await shape()).toBe(0);
	});

	it("leaves the ledger as it was where the last ask, with the ledger held, gives a reason", async () => {
		const numbered = await numberLedger(ledger(), {
			last: () => "The keepers' lease was lost to another pass.",
		});

		expect(numbered).toEqual({
			shape: 0,
			paused: "The keepers' lease was lost to another pass.",
		});
		expect(await shape()).toBe(0);
	});
});
