/**
 * Where a hypha's session window goes: beside the window the session
 * itself last had, whatever a README or a presence says of a lead.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	handedPlaceFor,
	windowPlaceFor,
} from "../../../../extensions/quest-workflow/window-place.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { Presence } from "../../../../lib/mesh/presence.ts";

const LEAD = "QEST-20260101-LEADER";
const WORK = "QEST-20260101-WORKER";
const ALONE = "QEST-20260101-ALONEQ";

let root: string;

function quest(id: string, fields: Record<string, string | boolean>): void {
	const lines = Object.entries(fields).map(
		([key, value]) => `${key}: ${value}`,
	);
	mkdirSync(join(root, id), { recursive: true });
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\nkind: quest\nstatus: active\nrank: 1\npriority: active\nstarted: 2026-01-01\nupdated: 2026-01-01\n${lines.join("\n")}\n---\n\n# ${id}\n`,
	);
}

function presence(
	session: string,
	title: string,
	fields: Partial<Presence> = {},
): Presence {
	return {
		session,
		addresses: [],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-01-01T00:00:00Z",
		title,
		...fields,
	};
}

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "window-place-"));
	clearDiscoveryCache();
	// A mark left in a README, and presences that still say the role, as
	// an install from before 16 December wrote them.
	quest(LEAD, { orchestrator: true, short: "Lead" });
	quest(WORK, { parent: LEAD, short: "Work" });
	quest(ALONE, { short: "Alone" });
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	clearDiscoveryCache();
});

// What such a presence still says of the role. A presence has neither
// field now, so each is spread in as a file's untyped words.
const saysItLeads: object = { orchestrates: "LEADER" };
const saysItIsLed: object = { orchestratedBy: "LEADER" };

const lead = presence("s-lead", "π - Lead - core.nix", {
	addresses: ["LEADER"],
	...saysItLeads,
});
const worker = presence("s-work", "π - Work - old", {
	addresses: ["WORKER"],
	...saysItIsLed,
});

describe("a session's window", () => {
	it("goes beside its own last one, never beside a marked hypha's above it", () => {
		const { index } = discoverQuests(root);

		expect(
			windowPlaceFor(WORK, "/src/core.nix", index, [lead, worker], "s-work"),
		).toEqual({
			beside: ["π - Work - old"],
			title: "π - Work - core.nix",
		});
	});

	it("goes beside its own last one on a marked hypha too, and is first of nothing", () => {
		const { index } = discoverQuests(root);

		expect(
			windowPlaceFor(LEAD, "/src/core.nix", index, [lead, worker], "s-lead"),
		).toEqual({
			beside: ["π - Lead - core.nix"],
			title: "π - Lead - core.nix",
		});
	});

	it("names no window for a new session, which leaves it its asker's", () => {
		const { index } = discoverQuests(root);

		expect(windowPlaceFor(WORK, "/src/x", index, [lead, worker])).toEqual({
			beside: [],
			title: "π - Work - x",
		});
	});

	it("goes beside its newest window when it has had several", () => {
		const { index } = discoverQuests(root);
		const older = presence("s-alone", "π - Alone - old", {
			at: "2026-01-01T00:00:00Z",
		});
		const newer = presence("s-alone", "π - Alone - new", {
			at: "2026-01-02T00:00:00Z",
		});

		expect(
			windowPlaceFor(ALONE, "/src/x", index, [older, lead, newer], "s-alone"),
		).toEqual({
			beside: ["π - Alone - new", "π - Alone - old"],
			title: "π - Alone - x",
		});
	});
});

describe("the window of a session on a quest that keeps its documents home", () => {
	it("is placed by the quest's id, which is what its session is named", () => {
		const KEPT = "QEST-20260101-KEPTHM";
		quest(KEPT, { short: "Robin", documents: "home" });
		clearDiscoveryCache();
		const { index } = discoverQuests(root);

		expect(handedPlaceFor(KEPT, index).title).toBe(KEPT);
		expect(windowPlaceFor(KEPT, "/src/x", index, [], "s-kept").title).toBe(
			`π - ${KEPT} - x`,
		);
	});
});

describe("what the launcher is told to place a window by", () => {
	it("is its session's name alone: no lead above it and no workspace", () => {
		const { index } = discoverQuests(root);

		expect({
			worker: handedPlaceFor(WORK, index),
			lead: handedPlaceFor(LEAD, index),
			alone: handedPlaceFor(ALONE, index),
			unknown: handedPlaceFor("QEST-20260101-NOSUCH", index),
		}).toEqual({
			worker: { title: "Work" },
			lead: { title: "Lead" },
			alone: { title: "Alone" },
			unknown: {},
		});
	});
});
