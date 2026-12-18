/**
 * The whole of a session's hypha on its strip, driven through pi's
 * events: how far its landings came said beside the count, and what
 * its record holds open as a row of its own, in a window whose
 * session has said nothing.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { TUI } from "@earendil-works/pi-tui";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import standingWidget from "../../../extensions/standing-widget/index.ts";
import type { LandingPlaces } from "../../../extensions/standing-widget/reading.ts";
import { WHOLE_EVERY_MS } from "../../../extensions/standing-widget/whole.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import {
	seedDocument,
	seedQuest,
	useQuestsRoot,
} from "../../core/quest/support/quests.ts";
import { plainTheme } from "../../lib/ui/fake-theme.ts";

const QUEST = "QEST-20261217-STRIP4";
const PLAN = "PLAN-20261217-STRIP4";
const NOON = Date.parse("2026-12-18T12:00:00Z");
const HOUR = 60 * 60_000;
const TERN = "4".repeat(40);

const questState = useQuestsRoot();
let base: string;
let reading: LandingPlaces;

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "strip-whole-wiring-"));
	reading = {
		readings: join(base, "readings"),
		ownChanges: join(base, "own-changes"),
		waiting: join(base, "waiting"),
		trunkHeld: join(base, "trunk-held"),
		built: async () => [{ machine: "tern", commit: TERN, since: NOON }],
		gh: async () => "",
		questOf: async () => QUEST,
		questsOf: async () => questState().questsRoot,
	};
	vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
	vi.setSystemTime(NOON);
});
afterEach(() => {
	vi.useRealTimers();
	rmSync(base, { recursive: true, force: true });
});

/** Every read a start or a tick began has finished. */
async function settled(): Promise<void> {
	for (let turn = 0; turn < 4; turn += 1) {
		await new Promise((done) => setImmediate(done));
	}
}

/** A window on the session, whose strip is read at a hundred columns. */
function window() {
	type Handler = (event: unknown, ctx: unknown) => unknown;
	const handlers: [string, Handler][] = [];
	let strip: { render(width: number): string[] } | undefined;
	// Enough of pi's screen for a docked widget to be mounted and drawn.
	const screen = {
		children: [],
		terminal: { rows: 40, columns: 100 },
		requestRender() {},
		setFocus() {},
	} as unknown as TUI;
	standingWidget(
		{
			events: { emit: () => {}, on: () => () => {} },
			on: (event: string, handler: Handler) => handlers.push([event, handler]),
			registerTool: () => {},
			appendEntry: () => {},
		} as never,
		{ PI_PERSON_ZONE: "UTC" },
		{ ownChanges: reading.ownChanges, questOf: reading.questOf },
		reading,
	);
	const ctx = {
		hasUI: true,
		mode: "tui",
		isIdle: () => false,
		hasPendingMessages: () => false,
		sessionManager: { getBranch: () => [], getSessionId: () => "the-session" },
		ui: {
			theme: plainTheme(),
			getEditorText: () => "",
			onTerminalInput: () => () => {},
			setWidget: (_key: string, factory: unknown) => {
				const made = typeof factory === "function";
				strip = made ? factory(screen, plainTheme()) : undefined;
			},
		},
	};
	return {
		open: async () => {
			for (const [event, handler] of handlers) {
				if (event === "session_start")
					await handler({ reason: "startup" }, ctx);
			}
			await settled();
		},
		later: async (ms: number) => {
			vi.advanceTimersByTime(ms);
			await settled();
		},
		strip: () => strip?.render(100),
	};
}

/** The hypha's one change, on trunk since an hour before noon. */
function landed(): void {
	const url = "https://github.com/acme/widgets/pull/4";
	keepProposed(reading.ownChanges, QUEST, [url]);
	const [change] = ownChanges(reading.ownChanges, QUEST);
	if (change === undefined) throw new Error("the change was not kept");
	const mergedAt = NOON - HOUR;
	keepStands(change, {
		state: "merged",
		onTrunk: true,
		mergedAt,
		readAt: NOON,
	});
}

/** Tern's build holds the trunk as it was `ago` before noon. */
const ternHolds = (ago: number) =>
	keepOfCommit(
		reading.trunkHeld,
		TERN,
		"github.com/acme/widgets",
		NOON - ago,
		NOON,
	);

describe("the whole of a hypha on its session's strip", () => {
	it("says beside the count that a landing is not on his machines, then that it is", async () => {
		seedQuest(questState(), "Low Tide", { id: QUEST });
		landed();
		ternHolds(2 * HOUR);
		const session = window();

		await session.open();
		expect(session.strip()).toEqual([
			"✓ Landed      11:00  1 of 1 on main, last 11:00, 1 not on your machines yet",
		]);

		ternHolds(HOUR / 2);
		await session.later(WHOLE_EVERY_MS);
		expect(session.strip()).toEqual([
			"✓ Landed      11:00  1 of 1 on main, last 11:00, on your machines",
		]);
	});

	it("shows what the record holds open though the session said nothing and proposed none", async () => {
		const dir = seedQuest(questState(), "Low Tide", {
			id: QUEST,
			primaryPlanId: PLAN,
		});
		seedDocument(dir, { id: PLAN }, "\n- [ ] rake\n- [ ] sift\n");
		const session = window();

		await session.open();

		expect(session.strip()).toEqual(["○ Open          2 plan items"]);
	});
});
