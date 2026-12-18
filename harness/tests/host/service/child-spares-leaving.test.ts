/** A warm spare leaving untaken: how its host says why, counts it toward giving spares up, and replaces it. */
import { existsSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { spareMarks } from "../../../host/service/spare.ts";
import {
	keepingSpares,
	SETTLED_MS,
	SPARE_AFTER_MS,
	warmMark,
} from "./support/kept-spares.ts";
import {
	pause,
	reported,
	said,
	slotNamed,
	superviseAgain,
	superviseEachTest,
	supervisor,
	units,
} from "./support/supervised-children.ts";

superviseEachTest();

const MB = 1024 * 1024;

describe("a warm spare leaving untaken", () => {
	it("is let go and replaced", async () => {
		keepingSpares();
		let first = true;
		units.traitsOf = () => {
			const leaves = first;
			first = false;
			return { spareLeaves: leaves };
		};
		await supervisor.adopt();

		await vi.waitFor(() => expect(units.started).toHaveLength(2));
		const [left, next] = units.started;
		await vi.waitFor(() =>
			expect(
				existsSync(slotNamed(left ?? "").file),
				"the left spare's slot is gone",
			).toBe(false),
		);
		await vi.waitFor(() =>
			expect(
				existsSync(spareMarks(slotNamed(left ?? "").file).left),
				"the left spare's left mark is gone with its slot",
			).toBe(false),
		);
		expect(
			said.some((line) => line.includes("left untaken")),
			`a line says it left untaken: ${said.join(" | ")}`,
		).toBe(true);
		await vi.waitFor(() =>
			expect(
				existsSync(warmMark(next ?? "")),
				"the next spare's warm mark is there",
			).toBe(true),
		);
		expect(reported).toEqual([]);
	});

	it("is given up once three in a row leave soon after starting", async () => {
		keepingSpares();
		units.traitsOf = () => ({ spareLeaves: true });
		await supervisor.adopt();

		await vi.waitFor(() =>
			expect(
				said.some((line) => line.includes("keeps no warm spare")),
				`a line says it keeps no warm spare: ${said.join(" | ")}`,
			).toBe(true),
		);
		// A fixed wait: no fourth start is the claim, so no event marks its
		// end; past several spare checks, a spare still kept would have started.
		await pause(SETTLED_MS);
		expect(units.started).toHaveLength(3);
	});

	// On 18 December each spare warmed holding 211 MB and left at once for
	// its size, and three in a row gave spares up for good.
	it("is never given up for leaving for growing once warm", async () => {
		keepingSpares();
		units.traitsOf = () => ({ spareHolds: [211 * MB, 400 * MB] });
		await supervisor.adopt();

		await vi.waitFor(() => expect(units.started.length).toBeGreaterThan(4), {
			timeout: 10_000,
		});
		expect(said).toContainEqual(
			expect.stringMatching(
				/: a warm spare left untaken after \d+\.\d s, since it holds 400 MB, 189 MB past the 211 MB it held once warm/,
			),
		);
		expect(
			said.filter((line) => line.includes("keeps no warm spare")),
			"no line gives spares up",
		).toEqual([]);
		expect(reported).toEqual([]);
	});

	it("is said to have left warm, and why, where it warmed and left before its warm mark", async () => {
		superviseAgain({
			clocks: {
				spares: () => true,
				spareAfterMs: SPARE_AFTER_MS,
				spareCheckMs: 60_000,
				turnHeldWithinMs: 60_000,
			},
		});
		// Its install moves during its warm, so it leaves before its mark.
		units.next = { spareLeaves: true };
		await supervisor.adopt();
		await vi.waitFor(() => expect(units.started).toHaveLength(1));
		const spare = units.started[0] ?? "";

		await vi.waitFor(
			() =>
				expect(said).toContainEqual(
					expect.stringMatching(
						new RegExp(
							`^${spare}: a warm spare left untaken after \\d+\\.\\d s, since its install moved$`,
						),
					),
				),
			{ timeout: 10_000 },
		);
		expect(
			said.filter((line) => line.includes("before it warmed")),
			"no line says it never warmed",
		).toEqual([]);
	});
});
