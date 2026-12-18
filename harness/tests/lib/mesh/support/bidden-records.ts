/**
 * What a node lists of the person's say on a post, for the tests of
 * its readers: one bidding on a change and one arrangement with its
 * author, each as a record that reads whole, and a stand-in node
 * that lists them.
 */

import { node } from "../../../support/worker-node.ts";

/** A node that speaks the daemon interface and lists `held` by kind. */
export const lists = (held: Record<string, object[]>) =>
	node((asked) => {
		if (asked.ask === "hello") return ['{"id":1,"domain":"node"}'];
		const records = held[String(asked.kind)];
		return records === undefined
			? ['{"id":2,"error":{"code":"unknown-kind","message":"none such"}}']
			: [JSON.stringify({ id: 2, records })];
	});

/** The change the records speak of, spelled as its page is. */
export const CHANGE = "https://harbour.example/wren/oars/pull/12";

/** When the person said each. */
export const AT = "2026-12-15T18:00:00.000Z";

/** A bidding's record as a node lists it, `over` laid on one that reads. */
export const bid = (over: object = {}) => ({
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
export const arranged = (over: object = {}) => ({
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

/** Whose change it is, as a reader asks after the arrangement. */
export const OF = {
	host: "harbour.example",
	author: "morgan",
	repository: "wren/oars",
};
