/**
 * A hypha's line above the editor says what its cell is for, as the
 * hypha's record states it, so nobody at the window has to ask: after
 * its title where the line has room, and on a row of its own under it
 * in a window too narrow for that.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { visibleWidth } from "@earendil-works/pi-tui";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { renderWidget } from "../../../../extensions/quest-workflow/render.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { updateScoreboard } from "../../../../extensions/quest-workflow/wiring/scoreboard.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, fakeCtx, succeeded } from "../_helpers.ts";

const PURPOSE = "Keep the gates green and land what passes them";
const UNTIL = "the gate runs with nobody watching it";

const theme = { fg: (_token: string, text: string) => text } as never;

/** What a session hands pi to draw above its editor. */
type Drawn =
	| string[]
	| ((tui: unknown, theme: unknown) => { render(width: number): string[] })
	| undefined;

describe("the line of a hypha whose mission is stated", () => {
	const input = {
		questId: "QEST-20261012-DGXMKM",
		questTitle: "The Next Evolution",
		purpose: PURPOSE,
		documentKind: "plan" as const,
		documentStage: "build" as const,
		documentTitle: "Quiet Footer",
		done: 1,
		total: 5,
		currentItem: "wire the widget",
	};

	/** The line at `width`, without the id that ends it. */
	function at(width: number, given = input): string {
		const [line] = renderWidget(given, theme, width);
		expect(visibleWidth(line ?? "")).toBeLessThanOrEqual(width - 1);
		expect(line).toMatch(/ QEST-20261012-DGXMKM$/);
		return (line ?? "").replace(/ +QEST-20261012-DGXMKM$/, "");
	}

	it("says what the cell is for after its title, where all of it fits", () => {
		expect(at(200)).toBe(
			`The Next Evolution \u00b7 ${PURPOSE} \u00b7 Building Plan: Quiet Footer \u00b7 2/5 \u2192 wire the widget`,
		);
	});

	it("gives up the next item and the document before the purpose", () => {
		expect(at(130)).toBe(
			`The Next Evolution \u00b7 ${PURPOSE} \u00b7 Building Plan: Quiet Footer \u00b7 2/5`,
		);
		expect(at(100)).toBe(`The Next Evolution \u00b7 ${PURPOSE} \u00b7 2/5`);
	});

	it("then cuts the purpose at a whole word, the title whole", () => {
		expect(at(80)).toBe(
			"The Next Evolution \u00b7 Keep the gates green and\u2026 \u00b7 2/5",
		);
	});

	it("then says it on a row of its own under the line, which reads as with no mission", () => {
		const { purpose: _none, ...without } = input;

		expect(at(72)).toBe(at(72, without as typeof input));
		expect(renderWidget(input, theme, 72)[1]).toBe(PURPOSE);
		expect(at(30)).toBe("2/5");
		expect(renderWidget(input, theme, 30)[1]).toBe(
			"Keep the gates green and\u2026",
		);
	});

	it("starts that row under the title, past the hypha's marks, and inside the window", () => {
		const long = {
			...input,
			questKind: "quest" as const,
			questStatus: "active" as const,
			purpose: `${PURPOSE} and say each red gate raw to whoever wrote it`,
		};

		const [line, under] = renderWidget(long, theme, 60);

		expect(line).toMatch(/^\S \S The Next Evolution/);
		expect(under).toBe(
			"    Keep the gates green and land what passes them and say\u2026",
		);
		expect(visibleWidth(under ?? "")).toBeLessThanOrEqual(59);
	});

	it("draws one row where the line says the purpose, or the window is too narrow for a row of it", () => {
		expect(renderWidget(input, theme, 200)).toHaveLength(1);
		expect(renderWidget(input, theme, 80)).toHaveLength(1);
		expect(renderWidget(input, theme, 24)).toHaveLength(1);
	});

	it("is the line as it was, where the hypha states no mission", () => {
		const { purpose: _none, ...without } = input;
		expect(at(200, without as typeof input)).toBe(
			"The Next Evolution \u00b7 Building Plan: Quiet Footer \u00b7 2/5 \u2192 wire the widget",
		);
		expect(renderWidget(without as typeof input, theme, 60)).toHaveLength(1);
	});
});

describe("what the line reads of a loaded hypha", () => {
	let tmpRoot: string;
	const envGuard = createEnvGuard();

	beforeEach(() => {
		envGuard.enter();
		tmpRoot = mkdtempSync(join(tmpdir(), "mission-line-"));
	});
	afterEach(() => {
		rmSync(tmpRoot, { recursive: true, force: true });
		envGuard.leave();
	});

	/** A session with a hypha loaded, and the line its window draws. */
	async function loadedHypha() {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, fakePi(), fakeCtx(tmpRoot), params);
		succeeded(await run({ action: "create", title: "Gate Hypha" }));
		const line = (): string => {
			const held: { drawn?: Drawn } = {};
			const ui = {
				theme,
				setStatus: () => {},
				setWidget: (_key: string, value: Drawn) => {
					held.drawn = value;
				},
			};
			updateScoreboard(state, { ui } as never);
			const { drawn } = held;
			if (typeof drawn !== "function") throw new Error("no line was drawn");
			return drawn(null, theme).render(200)[0] ?? "";
		};
		return { state, run, line };
	}

	it("holds no purpose until the hypha states one, then the one stated", async () => {
		const { run, line } = await loadedHypha();
		expect(line()).not.toContain(PURPOSE);

		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));

		expect(line()).toContain(`Gate Hypha \u00b7 ${PURPOSE}`);
	});

	it("follows a mission stated anew by its starter", async () => {
		const { state, run, line } = await loadedHypha();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		expect(line()).toContain(PURPOSE);
		const starter = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const anew = "Keep the gates green and say each red raw";

		succeeded(
			await handle(starter, fakePi(), fakeCtx(tmpRoot, "sess-2"), {
				action: "mission",
				id: state.questId ?? "",
				note: anew,
				until: UNTIL,
			}),
		);

		expect(line()).toContain(anew);
		expect(line()).not.toContain(PURPOSE);
	});

	it("draws the line without one where the record can't be read", async () => {
		const { state, run, line } = await loadedHypha();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		writeFileSync(join(state.questDir ?? "", "README.md"), "no hypha's record");

		expect(line()).toContain("Gate Hypha");
		expect(line()).not.toContain(PURPOSE);
	});
});
