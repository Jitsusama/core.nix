/**
 * What a node lists is taken as letting a post go only where its
 * listener stands apart from the reader's own account: a socket in a
 * folder the account can write is one any of its commands could
 * listen at in the node's place, so a `post` listed there is read as
 * nothing, while what holds a post back is read from either.
 */

import { mkdirSync, symlinkSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { arrangementAt, biddingAt } from "../../../lib/mesh/biddings.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";
const AT = "2026-12-15T18:00:00.000Z";

/** A bidding's record as a node lists it, saying `mode`. */
const bid = (mode: string) => ({
	key: `bidding:["${CHANGE}","person"]`,
	kind: "bidding",
	heard: Date.parse(AT),
	change: CHANGE,
	person: "person",
	mode,
	by: "press",
	surface: "launcher",
	at: AT,
});

/** An arrangement's record as a node lists it, saying `mode`. */
const arranged = (mode: string) => ({
	key: 'arrangement:["person","harbour.example","morgan","wren/oars"]',
	kind: "arrangement",
	heard: Date.parse(AT),
	person: "person",
	host: "harbour.example",
	author: "morgan",
	repository: "wren/oars",
	paths: [],
	mode,
	state: "stands",
	by: "press",
	surface: "launcher",
	at: AT,
});

const OF = {
	host: "harbour.example",
	author: "morgan",
	repository: "wren/oars",
};

/**
 * A node that lists `held` by kind, reached as a machine's own node is
 * at home: at a socket in a folder of the reader's own account.
 */
const listsAtHome = async (held: Record<string, object[]>) => {
	await node((asked) => {
		if (asked.ask === "hello") return ['{"id":1,"domain":"node"}'];
		return [JSON.stringify({ id: 2, records: held[String(asked.kind)] ?? [] })];
	});
	mkdirSync(`${dir}/home`);
	symlinkSync(`${dir}/worker.sock`, `${dir}/home/tern.sock`);
	return [`${dir}/home/tern.sock`];
};

describe("a node listening where the reader's own account could", () => {
	useStandInNode();

	it("is heard, and a post it lists of a change is read as nothing bid", async () => {
		const sockets = await listsAtHome({ bidding: [bid("post")] });

		expect(await biddingAt(sockets, CHANGE)).toEqual({
			heard: true,
			replaceable: true,
		});
	});

	it.each([["decline"], ["show"]])(
		"is read for a bidding that holds a post back: %s",
		async (mode) => {
			const sockets = await listsAtHome({ bidding: [bid(mode)] });

			expect(await biddingAt(sockets, CHANGE)).toMatchObject({
				heard: true,
				replaceable: true,
				bidding: { mode },
			});
		},
	);

	it("answers no arrangement that posts, and one that shows first", async () => {
		const posts = await listsAtHome({ arrangement: [arranged("post")] });

		expect(await arrangementAt(posts, OF)).toBeUndefined();
	});

	it("answers an arrangement that each review is shown first", async () => {
		const shows = await listsAtHome({ arrangement: [arranged("show")] });

		expect((await arrangementAt(shows, OF))?.mode).toBe("show");
	});
});
