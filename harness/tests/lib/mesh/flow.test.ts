/**
 * Realm flows: which realms the node lets this one send to, and a send
 * across through it.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { crossAt, flowsAt } from "../../../lib/mesh/flow.ts";
import { useAnsweringNode } from "./support/answering-node.ts";

/** A node at a socket in the test's folder, answering each line it reads. */
const { folder, serving } = useAnsweringNode("mesh-flow-", "personal.sock");

const crossing = {
	realm: "work",
	from: "C33R38",
	to: ["@4UHC5Q"],
	intent: "fyi",
	text: "the flow holds",
};

describe("asking the node which realms this one may send to", () => {
	it("names the realms its flows go to", async () => {
		const socket = await serving((line) =>
			line === '"Flows"'
				? JSON.stringify({ Ok: { Flows: { to: ["work", "lab"] } } })
				: undefined,
		);
		expect(await flowsAt(socket)).toEqual(["work", "lab"]);
	});

	it("takes a node that doesn't know flows, or no node, for none", async () => {
		const socket = await serving(() =>
			JSON.stringify({ Err: "not a request: unknown variant `Flows`" }),
		);
		expect(await flowsAt(socket)).toEqual([]);
		expect(await flowsAt(join(folder(), "nobody.sock"), 100)).toEqual([]);
		expect(await flowsAt(undefined)).toEqual([]);
	});
});

describe("sending across through the node", () => {
	it("says why when the node answers an error rather than a refusal", async () => {
		const socket = await serving(() =>
			JSON.stringify({ Err: "not a request: unknown field `realm`" }),
		);
		expect(await crossAt(socket, crossing)).toEqual({
			ok: false,
			code: "err",
			why: "not a request: unknown field `realm`",
		});
	});

	it("says so when no node answers, rather than taking it as sent", async () => {
		expect(await crossAt(join(folder(), "nobody.sock"), crossing, 100)).toEqual(
			{
				ok: false,
				code: "unanswered",
				why: "no mycelium node answered this realm's socket",
			},
		);
	});
});
