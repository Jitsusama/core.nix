/**
 * Which of the changes a quest proposed hold its conclude, as their
 * hosts are asked while it concludes: one read open since that ask,
 * or one nothing was read of since, and never one kept as open that
 * its host says merged or was closed.
 */

import { chmodSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type {
	HostAsks,
	HostedOf,
} from "../../../../lib/mesh/looks/own-asked.ts";
import {
	keepProposed,
	ownerFolder,
	saidElsewhereBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	dueToAsk,
	keepUnanswered,
	MOST_PULLS_ASKED,
	ownChanges,
} from "../../../../lib/mesh/looks/own-landed.ts";
import {
	askOpenLeft,
	MOST_OPEN_NAMED,
	type OpenLeft,
	openLeftHeldOn,
	openLeftSince,
} from "../../../../lib/mesh/looks/own-open.ts";
import { keepStanding } from "../../../support/kept-changes.ts";
import { type PullState, pullsHost } from "../support/pulls-host.ts";

const QUEST = "QEST-20261201-OPEN02";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;

/** A pull request's page in a made-up repository. */
const pull = (number: number) =>
	`https://github.com/acme/widgets/pull/${number}`;

/** A change on a made-up host that isn't GitHub. */
const elsewhere = (number: number) =>
	`https://changes.example/acme/widgets/${number}`;

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "own-open-asked-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** No other host claims a change. */
const nowhere: HostedOf = async () => undefined;

/** The hosts as a test has them: GitHub knowing `pulls`, another as `hosted`. */
function hosts(
	pulls: Readonly<Record<number, PullState>>,
	hosted: HostedOf = nowhere,
): HostAsks & { readonly asked: readonly string[] } {
	const github = pullsHost(pulls);
	return { gh: github.run, hosted, asked: github.asked };
}

/** No host can be reached. */
const down: HostAsks = {
	gh: async () => {
		throw new Error("gh: connection refused");
	},
	hosted: async () => {
		throw new Error("host: connection refused");
	},
};

/** Ask the hosts at noon, as a conclude does, and read what holds it. */
async function heldAfterAsking(asks: HostAsks): Promise<OpenLeft | undefined> {
	await askOpenLeft(dir, QUEST, asks, NOON);
	return openLeftSince(dir, QUEST, NOON);
}

/** The addresses of `changes`, in order. */
const urls = (changes: readonly { readonly url: string }[] | undefined) =>
	changes?.map((one) => one.url).sort();

describe("asking which of a quest's changes hold its conclude", () => {
	it("holds on none where the one kept as open has merged since", async () => {
		keepStanding(dir, QUEST, pull(1), {
			state: "open",
			readAt: NOON - 5 * MINUTE,
		});

		const left = await heldAfterAsking(hosts({ 1: "MERGED" }));

		expect(left).toEqual({ open: [], unanswered: [] });
		expect(ownChanges(dir, QUEST)[0]?.stands).toMatchObject({
			state: "merged",
			readAt: NOON,
		});
	});

	it("holds on one its host says is open, and on none closed", async () => {
		keepProposed(dir, QUEST, [pull(1), pull(2)]);

		const left = await heldAfterAsking(hosts({ 1: "OPEN", 2: "CLOSED" }));

		expect(urls(left?.open)).toEqual([pull(1)]);
		expect(left?.unanswered).toEqual([]);
	});

	it("holds on one GitHub gives no answer for, apart from the open", async () => {
		keepProposed(dir, QUEST, [pull(1), pull(2)]);

		const left = await heldAfterAsking(hosts({ 1: "OPEN" }));

		expect(urls(left?.open)).toEqual([pull(1)]);
		expect(urls(left?.unanswered)).toEqual([pull(2)]);
	});

	it("holds on one kept as open whose host can't be asked now, as unanswered", async () => {
		keepStanding(dir, QUEST, pull(1), {
			state: "open",
			readAt: NOON - 5 * MINUTE,
		});

		const left = await heldAfterAsking(down);

		expect(left?.open).toEqual([]);
		expect(urls(left?.unanswered)).toEqual([pull(1)]);
	});

	it("asks another host through what claims the change", async () => {
		keepProposed(dir, QUEST, [elsewhere(41), elsewhere(42), elsewhere(43)]);
		const hosted: HostedOf = async (url) => {
			if (url === elsewhere(41)) return { state: "merged", base: "main" };
			if (url === elsewhere(42)) return { state: "open", base: "main" };
			return undefined;
		};

		const left = await heldAfterAsking(hosts({}, hosted));

		expect(urls(left?.open)).toEqual([elsewhere(42)]);
		expect(urls(left?.unanswered)).toEqual([elsewhere(43)]);
	});

	it("asks of every one, however many, a query's worth at a time, each kept under its own change", async () => {
		const many = MOST_PULLS_ASKED + 2;
		const pulls: Record<number, PullState> = {};
		for (let number = 1; number <= many; number += 1) {
			keepProposed(dir, QUEST, [pull(number)]);
			pulls[number] = "MERGED";
		}
		pulls[3] = "OPEN";
		pulls[many] = "OPEN";
		const asks = hosts(pulls);

		const left = await heldAfterAsking(asks);

		expect(asks.asked.length, "two queries for two more than a query's").toBe(
			2,
		);
		expect(urls(left?.open)).toEqual([pull(3), pull(many)].sort());
		expect(left?.unanswered).toEqual([]);
	});

	it("asks of one the clock would leave waiting, and counts no try of the clock's where it gets no answer", async () => {
		keepProposed(dir, QUEST, [pull(1)]);
		const [kept] = ownChanges(dir, QUEST);
		if (kept === undefined) throw new Error("the change is not kept");
		// The clock's own ask went unanswered a minute ago: it waits five.
		keepUnanswered(kept, NOON - MINUTE, "gh: connection refused");
		expect(dueToAsk(ownChanges(dir, QUEST), NOON).pulls).toEqual([]);

		const left = await heldAfterAsking(down);

		expect(urls(left?.unanswered)).toEqual([pull(1)]);
		expect(ownChanges(dir, QUEST)[0]?.unanswered).toMatchObject({
			at: NOON,
			tries: 1,
		});
	});

	it("asks no host of a change kept as merged or closed, nor with none kept", async () => {
		keepStanding(dir, QUEST, pull(1), {
			state: "merged",
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			readAt: NOON - MINUTE,
		});
		keepStanding(dir, QUEST, pull(2), {
			state: "closed",
			readAt: NOON - MINUTE,
		});
		const asks = hosts({ 1: "OPEN", 2: "OPEN" });

		const left = await heldAfterAsking(asks);

		expect(left).toEqual({ open: [], unanswered: [] });
		expect(asks.asked).toEqual([]);
	});

	// A change is the quest's whichever machine its session proposed it on.
	it("asks of one only another machine said the quest proposed, and holds on it by name while its host says open", async () => {
		keepProposed(saidElsewhereBeside(dir), QUEST, [pull(1), pull(2)]);

		const left = await heldAfterAsking(hosts({ 1: "OPEN", 2: "MERGED" }));

		expect([urls(left?.open), urls(left?.unanswered)]).toEqual([[pull(1)], []]);
		expect(left && openLeftHeldOn(left)).toEqual([
			"1 open change it proposed (widgets#1)",
		]);
	});

	it("holds on one proposed after the hosts were asked, as unanswered", async () => {
		keepProposed(dir, QUEST, [pull(1)]);
		await askOpenLeft(dir, QUEST, hosts({ 1: "MERGED" }), NOON);
		keepProposed(dir, QUEST, [pull(2)]);

		const left = openLeftSince(dir, QUEST, NOON);

		expect(left?.open).toEqual([]);
		expect(urls(left?.unanswered)).toEqual([pull(2)]);
	});

	it("holds on every one that may be open, as unanswered, where nobody asked", () => {
		keepProposed(dir, QUEST, [pull(1)]);
		keepStanding(dir, QUEST, pull(2), { state: "open", readAt: NOON });

		const left = openLeftSince(dir, QUEST, undefined);

		expect(left?.open).toEqual([]);
		expect(urls(left?.unanswered)).toEqual([pull(1), pull(2)]);
	});

	// One who may read anything reads it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"answers nothing, and asks no host, where what the quest proposed can't be read",
		async () => {
			keepProposed(dir, QUEST, [pull(5)]);
			const folder = ownerFolder(dir, QUEST);
			const asks = hosts({ 5: "OPEN" });
			chmodSync(folder, 0o000);
			try {
				expect(await heldAfterAsking(asks)).toBeUndefined();
				expect(asks.asked).toEqual([]);
			} finally {
				chmodSync(folder, 0o700);
			}
		},
	);
});

describe("what holds a conclude, said of a quest's changes", () => {
	/** A kept change at `url`, as the phrases read one. */
	const kept = (url: string) => ({ url, file: `${url}.json` });

	it("says nothing where none holds it", () => {
		expect(openLeftHeldOn({ open: [], unanswered: [] })).toEqual([]);
	});

	it("names the open and the unanswered apart, each by its count", () => {
		expect(
			openLeftHeldOn({
				open: [kept(pull(12)), kept(pull(7))],
				unanswered: [kept(elsewhere(41))],
			}),
		).toEqual([
			"2 open changes it proposed (widgets#7, widgets#12)",
			`1 change it proposed whose host gave no answer (${elsewhere(41)})`,
		]);
	});

	it("names no more than a row holds, and counts the rest", () => {
		const open = Array.from({ length: MOST_OPEN_NAMED + 3 }, (_, at) =>
			kept(pull(at + 1)),
		);

		const [said = ""] = openLeftHeldOn({ open, unanswered: [] });

		expect(said).toContain(`widgets#${MOST_OPEN_NAMED} and 3 more)`);
		expect(said).not.toContain(`widgets#${MOST_OPEN_NAMED + 1},`);
	});
});
