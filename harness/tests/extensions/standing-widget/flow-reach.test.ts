/**
 * What a session's flow reading counts open of its hypha's landings:
 * a change merged and on no machine of the person's is open, as the
 * seal counts it, where the builds the realm's machines run are held
 * against; where they aren't, the reading is said all the same and
 * counts none.
 */

import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type FlowPlaces,
	flowAtRest,
} from "../../../extensions/standing-widget/flow.ts";
import {
	isOwnFlowAsk,
	OWN_FLOW_ASK,
} from "../../../lib/internal/session/own-flow-ask.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import type { ReachKept } from "../../../lib/mesh/own-record.ts";
import { seedQuest, useQuestsRoot } from "../../core/quest/support/quests.ts";

const SESSION = "the-session";
const QUEST = "QEST-20261215-ABC123";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const HOUR = 60 * 60_000;
const WIDGETS = "github.com/acme/widgets";
const KESTREL = "1".repeat(40);

const questState = useQuestsRoot();
let base: string;
let places: FlowPlaces;

const bus = {
	emit(channel: string, data: unknown) {
		if (channel !== OWN_FLOW_ASK || !isOwnFlowAsk(data)) return;
		Object.assign(data, { cell: "SKIFF1", web: ["HARBOR"] });
	},
};

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "flow-reach-"));
	places = {
		flow: join(base, "fallow"),
		readings: join(base, "readings"),
		ownChanges: join(base, "own-changes"),
		waiting: join(base, "waiting"),
		questOf: async () => QUEST,
		questsOf: async () => questState().questsRoot,
	};
});
afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** The hypha, with one change merged to trunk an hour before noon. */
function landedAnHourAgo(): void {
	seedQuest(questState(), "Calm Water", { id: QUEST });
	const url = "https://github.com/acme/widgets/pull/1";
	keepProposed(places.ownChanges, QUEST, [url]);
	const change = ownChanges(places.ownChanges, QUEST).find(
		(one) => one.url === url,
	);
	if (change === undefined) throw new Error(`${url} is not kept`);
	keepStands(change, {
		state: "merged",
		onTrunk: true,
		base: "main",
		mergedAt: NOON - HOUR,
		readAt: NOON,
	});
}

/** Kestrel's build, which holds the trunk as it was two hours before noon. */
function kestrelBuiltBefore(): ReachKept {
	const trunkHeld = join(base, "trunk-held");
	keepOfCommit(trunkHeld, KESTREL, WIDGETS, NOON - 2 * HOUR, NOON);
	return {
		trunkHeld,
		built: [{ machine: "kestrel", commit: KESTREL, since: NOON }],
	};
}

/** The session's reading, quiet for 26 hours at noon. */
const look = () =>
	flowAtRest(places, bus, {
		session: SESSION,
		entries: [
			{
				type: "message",
				timestamp: new Date(NOON - 26 * HOUR).toISOString(),
				message: {
					role: "assistant",
					content: [{ type: "text", text: "done" }],
				},
			},
		],
		waitingOn: false,
		now: NOON,
	});

/** How many things each line of the machine's fallow record counts open. */
function openRecorded(): unknown[] {
	return readdirSync(places.flow)
		.filter((name) => name.endsWith(".jsonl"))
		.flatMap((file) =>
			readFileSync(join(places.flow, file), "utf8")
				.split("\n")
				.filter((line) => line !== "")
				.map((line) => JSON.parse(line).open),
		);
}

describe("what a flow reading counts open of its hypha's landings", () => {
	it("counts a change merged and on no machine held against, as the seal does", async () => {
		landedAnHourAgo();
		const reach = kestrelBuiltBefore();
		places = { ...places, reach: async () => reach };

		const told = await look();

		expect(told?.said).toContain("Things its hypha's record holds open: 1.");
		expect(openRecorded()).toEqual([1]);
	});

	it("is said all the same, counting none, where no machine's build is held against", async () => {
		landedAnHourAgo();
		kestrelBuiltBefore();
		const said: (string | undefined)[] = [];

		for (const reach of [
			undefined,
			async () => undefined,
			async () => {
				throw new Error("no socket");
			},
		]) {
			rmSync(places.flow, { recursive: true, force: true });
			places = { ...places, ...(reach ? { reach } : {}) };
			said.push((await look())?.said);
		}

		expect(
			said.map((one) =>
				one?.includes("Things its hypha's record holds open: 0."),
			),
		).toEqual([true, true, true]);
	});
});
