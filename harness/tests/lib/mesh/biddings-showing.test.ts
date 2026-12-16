/**
 * The showing a bid names: on a row's choice, on the bidding a node
 * keeps, and asked of a node from before it knew the word.
 */

import { describe, expect, it } from "vitest";
import {
	biddingAt,
	biddingFrom,
	biddingUnread,
	choiceBidFrom,
} from "../../../lib/mesh/biddings.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";
const AT = "2026-12-15T18:00:00.000Z";
const SHOWING = "5".repeat(64);

/** A bidding's record as a node lists it, `over` laid on one that reads. */
const bid = (over: object = {}) => ({
	key: `bidding:["${CHANGE}","person"]`,
	kind: "bidding",
	change: CHANGE,
	person: "person",
	mode: "post",
	by: "press",
	surface: "launcher",
	at: AT,
	...over,
});

const listing = (...records: object[]) => JSON.stringify({ id: 2, records });

describe("the showing a row's choice bids with", () => {
	it("is read with the change and the mode, whole", () => {
		const said = { change: CHANGE, mode: "post", showing: SHOWING };

		expect(choiceBidFrom(said)).toEqual(said);
	});

	it.each([
		["shorter than a mark", "5".repeat(63)],
		["longer than a mark", "5".repeat(65)],
		["in capitals", "A".repeat(64)],
		["of letters past hex", "g".repeat(64)],
		["no text", 5],
		["said as nothing", undefined],
	])("leaves the choice no bid where it is %s", (_what, showing) => {
		expect(choiceBidFrom({ change: CHANGE, mode: "post", showing })).toBe(
			undefined,
		);
	});
});

describe("the showing a kept bidding names", () => {
	it("is read with the bidding where its record says one", () => {
		expect(biddingFrom(listing(bid({ showing: SHOWING })), CHANGE)).toEqual(
			expect.objectContaining({ mode: "post", showing: SHOWING }),
		);
	});

	it("is none where the record says none, as one from before the word", () => {
		expect(biddingFrom(listing(bid()), CHANGE)).not.toHaveProperty("showing");
	});

	it("leaves the change's biddings unread where it is no mark, which may hold a post back", () => {
		const torn = listing(bid({ showing: "not a mark" }));

		expect(biddingFrom(torn, CHANGE)).toBeUndefined();
		expect(
			biddingUnread(torn, CHANGE),
			"a record whose mark can't be read is one that doesn't read whole",
		).toBe(true);
	});
});

describe("asking a node for what the person bid, the showing with it", () => {
	useStandInNode();

	it("asks for the showing, and reads it where the node keeps one", async () => {
		const asked: unknown[] = [];
		await node((ask) => {
			if (ask.ask === "hello") return ['{"id":1,"domain":"node"}'];
			asked.push(ask.fields);
			return [listing(bid({ showing: SHOWING }))];
		});

		expect(await biddingAt([`${dir}/worker.sock`], CHANGE)).toMatchObject({
			heard: true,
			bidding: { showing: SHOWING },
		});
		expect(asked).toEqual([
			["change", "person", "mode", "by", "surface", "at", "showing"],
		]);
	});

	it("asks a node that refuses the word once more without it, and hears what it keeps", async () => {
		const asked: unknown[] = [];
		await node((ask) => {
			if (ask.ask === "hello") return ['{"id":1,"domain":"node"}'];
			asked.push(ask.fields);
			return Array.isArray(ask.fields) && ask.fields.includes("showing")
				? ['{"id":2,"error":{"code":"unknown-field","message":"showing"}}']
				: [listing(bid())];
		});

		expect(await biddingAt([`${dir}/worker.sock`], CHANGE)).toMatchObject({
			heard: true,
			bidding: { mode: "post" },
		});
		expect(asked).toHaveLength(2);
	});
});
