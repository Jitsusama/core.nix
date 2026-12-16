/**
 * What the person bid of a post on a change, and what they arranged
 * with an author, as a reader takes them from a node's `bidding` and
 * `arrangement` kinds: matched by their fields, read past what it
 * doesn't know, and none where a record doesn't read whole or no node
 * lists the kind.
 */

import { describe, expect, it } from "vitest";
import {
	arrangementAt,
	arrangementFrom,
	biddingAt,
	biddingFrom,
	biddingSockets,
	biddingUnread,
	choiceBidFrom,
} from "../../../lib/mesh/biddings.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";
const AT = "2026-12-15T18:00:00.000Z";

/** A bidding's record as a node lists it, `over` laid on one that reads. */
const bid = (over: object = {}) => ({
	key: `bidding:["${CHANGE}","person"]`,
	kind: "bidding",
	heard: Date.parse(AT),
	change: CHANGE,
	person: "person",
	mode: "post",
	by: "press",
	surface: "launcher",
	at: AT,
	...over,
});

/** An arrangement's record as a node lists it, `over` laid on one that reads. */
const arranged = (over: object = {}) => ({
	key: 'arrangement:["person","harbour.example","morgan","wren/oars"]',
	kind: "arrangement",
	heard: Date.parse(AT),
	person: "person",
	host: "harbour.example",
	author: "morgan",
	repository: "wren/oars",
	paths: [],
	mode: "post",
	state: "stands",
	by: "press",
	surface: "launcher",
	at: AT,
	...over,
});

const listing = (...records: object[]) => JSON.stringify({ id: 2, records });

const OF = {
	host: "harbour.example",
	author: "morgan",
	repository: "wren/oars",
};

describe("a bidding read from a node's list", () => {
	it("is the one whose change is spelled letter for letter as asked", () => {
		expect(biddingFrom(listing(bid()), CHANGE)).toEqual({
			change: CHANGE,
			mode: "post",
			by: "press",
			surface: "launcher",
			at: Date.parse(AT),
		});
		expect(biddingFrom(listing(bid()), `${CHANGE}/`)).toBeUndefined();
		expect(biddingFrom(listing(bid()), CHANGE.toUpperCase())).toBeUndefined();
	});

	it("is read past a field the reader doesn't know, as one a link brought has", () => {
		expect(biddingFrom(listing(bid({ from: "kestrel" })), CHANGE)?.mode).toBe(
			"post",
		);
	});

	it.each([
		["another person's", { person: "morgan" }],
		["of a mode the reader doesn't know", { mode: "approve" }],
		["with no surface", { surface: "" }],
		["with no word of what made it", { by: undefined }],
		["dated by no instant", { at: "yesterday" }],
		["dated by a number", { at: 1 }],
		["dated by a time with no zone", { at: "2026-12-15T18:00:00" }],
		["dated by a bare year", { at: "2026" }],
	])("is none where the record is %s", (_what, over) => {
		expect(biddingFrom(listing(bid(over)), CHANGE)).toBeUndefined();
	});

	it("is not read where a record for the change doesn't read whole, which may hold a post back", () => {
		const torn = bid({ mode: "decline", at: "2026-12-15T19:00:00" });

		expect(
			biddingUnread(listing(bid(), torn), CHANGE),
			"a torn record for the change leaves its biddings unread",
		).toBe(true);
		expect(
			biddingUnread(listing(bid()), CHANGE),
			"records that all read whole are read",
		).toBe(false);
		expect(
			biddingUnread(listing(bid(), { ...torn, change: "another" }), CHANGE),
			"a torn record for another change holds nothing back here",
		).toBe(false);
	});

	it("is none where the answer lists nothing, or is no list", () => {
		expect(biddingFrom(listing(), CHANGE)).toBeUndefined();
		expect(biddingFrom('{"id":2,"error":{}}', CHANGE)).toBeUndefined();
		expect(biddingFrom("not json", CHANGE)).toBeUndefined();
	});

	it("is the later of two for one change, and of two at one instant the one that holds more back", () => {
		const later = bid({ mode: "decline", at: "2026-12-15T19:00:00.000Z" });
		expect(biddingFrom(listing(later, bid()), CHANGE)?.mode).toBe("decline");
		expect(biddingFrom(listing(bid(), later), CHANGE)?.mode).toBe("decline");
		const shown = bid({ mode: "show" });
		expect(biddingFrom(listing(bid(), shown), CHANGE)?.mode).toBe("show");
		expect(biddingFrom(listing(shown, bid()), CHANGE)?.mode).toBe("show");
	});
});

describe("an arrangement read from a node's list", () => {
	it("is the one for the author and repository, its names in any case", () => {
		const read = arrangementFrom(listing(arranged({ paths: ["charts"] })), {
			host: "Harbour.Example",
			author: "Morgan",
			repository: "Wren/Oars",
		});

		expect(read).toEqual({
			host: "harbour.example",
			author: "morgan",
			repository: "wren/oars",
			paths: ["charts"],
			mode: "post",
			by: "press",
			surface: "launcher",
			at: Date.parse(AT),
		});
	});

	it.each([
		["another author's", { author: "robin" }],
		["for another repository", { repository: "wren/sails" }],
		["on another host", { host: "quay.example" }],
		["another person's", { person: "morgan" }],
		["ended", { state: "ended" }],
		["in a state the reader doesn't know", { state: "paused" }],
		["of a mode the reader doesn't know", { mode: "decline" }],
		["narrowed to what is no list", { paths: "charts" }],
		["narrowed to a path that is no name", { paths: ["charts", 3] }],
		["dated by no instant", { at: null }],
	])("is none where the record is %s", (_what, over) => {
		expect(arrangementFrom(listing(arranged(over)), OF)).toBeUndefined();
	});

	it("is none once a later one for the same author and repository ended it", () => {
		const ended = arranged({ state: "ended", at: "2026-12-15T19:00:00.000Z" });

		expect(arrangementFrom(listing(arranged(), ended), OF)).toBeUndefined();
		expect(arrangementFrom(listing(ended, arranged()), OF)).toBeUndefined();
	});

	it("stands again where it was arranged after the one that ended", () => {
		const ended = arranged({ state: "ended", at: "2026-12-15T17:00:00.000Z" });

		expect(arrangementFrom(listing(ended, arranged()), OF)?.mode).toBe("post");
	});

	it("is none where one ended it at the same instant, in either order", () => {
		const ended = arranged({ state: "ended" });

		expect(arrangementFrom(listing(arranged(), ended), OF)).toBeUndefined();
		expect(arrangementFrom(listing(ended, arranged()), OF)).toBeUndefined();
	});

	it("is none where a record for the same author and repository doesn't read whole, which may be its ending", () => {
		const torn = arranged({ state: "ended", at: "tomorrow" });

		expect(arrangementFrom(listing(arranged(), torn), OF)).toBeUndefined();
		expect(
			arrangementFrom(listing(arranged(), { ...torn, author: "robin" }), OF)
				?.mode,
		).toBe("post");
	});
});

describe("the bid a row's choice carries", () => {
	it("is read whole: a change a node would keep and a mode a press may bid", () => {
		expect(choiceBidFrom({ change: CHANGE, mode: "post" })).toEqual({
			change: CHANGE,
			mode: "post",
		});
		expect(choiceBidFrom({ change: "wren/oars#12", mode: "decline" })).toEqual({
			change: "wren/oars#12",
			mode: "decline",
		});
	});

	it.each([
		["of a mode no press bids", { change: CHANGE, mode: "show" }],
		["with no change", { change: "", mode: "post" }],
		["whose change is no text", { change: 12, mode: "post" }],
		["whose change ends in a blank", { change: `${CHANGE} `, mode: "post" }],
		[
			"whose change is longer than a node keeps",
			{ change: "c".repeat(301), mode: "post" },
		],
		["with a field beside the two", { change: CHANGE, mode: "post", by: "x" }],
		["that is no object", "post"],
	])("is none where it is one %s", (_what, said) => {
		expect(choiceBidFrom(said)).toBeUndefined();
	});
});

/** A node that speaks the daemon interface and lists `held` by kind. */
const lists = (held: Record<string, object[]>) =>
	node((asked) => {
		if (asked.ask === "hello") return ['{"id":1,"domain":"node"}'];
		const records = held[String(asked.kind)];
		return records === undefined
			? ['{"id":2,"error":{"code":"unknown-kind","message":"none such"}}']
			: [JSON.stringify({ id: 2, records })];
	});

describe("asking a machine's node what the person bid", () => {
	useStandInNode();

	it("answers the bidding and the arrangement its node lists", async () => {
		const heard = await lists({ bidding: [bid()], arrangement: [arranged()] });
		const sockets = [`${dir}/worker.sock`];

		expect(await biddingAt(sockets, CHANGE)).toMatchObject({
			heard: true,
			bidding: { mode: "post" },
		});
		expect((await arrangementAt(sockets, OF))?.mode).toBe("post");
		expect(heard.connections.map((on) => on.said[1])).toEqual([
			expect.objectContaining({ ask: "list", kind: "bidding" }),
			expect.objectContaining({ ask: "list", kind: "arrangement" }),
		]);
	});

	it("hears no bidding where the node knows no such kind, and answers no arrangement", async () => {
		await lists({});
		const sockets = [`${dir}/worker.sock`];

		expect(await biddingAt(sockets, CHANGE)).toEqual({ heard: false });
		expect(await arrangementAt(sockets, OF)).toBeUndefined();
	});

	it("hears that they bid nothing on the change where the node lists none for it", async () => {
		await lists({ bidding: [bid({ change: "another" })] });

		expect(await biddingAt([`${dir}/worker.sock`], CHANGE)).toEqual({
			heard: true,
		});
	});

	it("hears no bidding where the node's record for the change doesn't read whole", async () => {
		await lists({ bidding: [bid(), bid({ mode: "decline", at: "later" })] });

		expect(await biddingAt([`${dir}/worker.sock`], CHANGE)).toEqual({
			heard: false,
		});
	});

	it("hears no bidding from a node that answers the greeting and never the list", async () => {
		await node((asked) =>
			asked.ask === "hello" ? ['{"id":1,"domain":"node"}'] : [],
		);

		expect(await biddingAt([`${dir}/worker.sock`], CHANGE, 200)).toEqual({
			heard: false,
		});
	});

	it("asks the next socket where the first serves nothing, and none where there is none", async () => {
		await lists({ bidding: [bid({ mode: "show" })] });
		const sockets = [`${dir}/nobody.sock`, `${dir}/worker.sock`];

		expect(await biddingAt(sockets, CHANGE)).toMatchObject({
			bidding: { mode: "show" },
		});
		expect(await biddingAt([], CHANGE)).toEqual({ heard: false });
	});

	it("asks a worker machine's socket alone for a session whose commands are fenced", () => {
		const env = {
			[WORKER_SOCKET_VARIABLE]: "/run/mycelium/tern-worker.sock",
			MYCELIUM_REALM: "tern",
			XDG_RUNTIME_DIR: "/run/user/7",
		};

		expect(biddingSockets(true, env)).toEqual([
			"/run/mycelium/tern-worker.sock",
		]);
		expect(biddingSockets(true, {})).toEqual([]);
	});

	it("asks the machine's node's own socket after it for one that runs unfenced", () => {
		const sockets = biddingSockets(false, {
			[WORKER_SOCKET_VARIABLE]: "/run/mycelium/tern-worker.sock",
			MYCELIUM_REALM: "tern",
			XDG_RUNTIME_DIR: "/run/user/7",
		});

		expect(sockets).toEqual([
			"/run/mycelium/tern-worker.sock",
			"/run/user/7/mycelium/tern.sock",
		]);
		expect(biddingSockets(false, {})).toEqual([]);
	});
});
