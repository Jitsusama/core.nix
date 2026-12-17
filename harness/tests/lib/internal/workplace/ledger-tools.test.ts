/**
 * The tools a machine's place of work adds that the ledger knows by
 * name are told by its config, since the package holds no such name: a
 * relay, which runs another tool by name, and a retrieval tool. A
 * machine told none has none, and one whose list can't be read has
 * none either, so the ledger counts as it does where nothing is told.
 */

import { describe, expect, it } from "vitest";
import {
	relayedTool,
	settledRelayTools,
	settledRetrievalTools,
	toldLedgerTools,
} from "../../../../lib/internal/workplace/ledger-tools.ts";
import { ledgerScope } from "../../../../lib/ledger/index.ts";

const RELAY = { tool: "relay_run", by: ["tool_name", "name"] };

/** A config whose `workplace` section holds `keys`. */
const holding = (keys: Record<string, unknown>) => ({
	ok: true as const,
	path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
	config: { version: 1, sections: { workplace: keys } },
});

const relaysOf = (keys: Record<string, unknown>) =>
	settledRelayTools(holding(keys));

const retrievalsOf = (keys: Record<string, unknown>) =>
	settledRetrievalTools(holding(keys));

/** The retrieval tools of the scope a machine adding `more` reports in. */
const scoped = (more?: readonly string[]) => ledgerScope(more).retrieval ?? [];

describe("the relays a machine's config names", () => {
	it("are the rows it names, each a tool and the arguments it is told by", () => {
		expect(relaysOf({ relayTools: [RELAY] })).toEqual({ value: [RELAY] });
		expect(relaysOf({ relayTools: [] })).toEqual({ value: [] });
	});

	it("are none where the config names none", () => {
		expect(relaysOf({})).toEqual({});
		expect(relaysOf({ retrievalTools: ["page_read"] })).toEqual({});
	});

	it("are unread where a row isn't a tool's name and one to four arguments' names", () => {
		for (const relayTools of [
			"relay_run",
			[["relay_run"]],
			[{ tool: "relay_run" }],
			[{ tool: "relay_run", by: [] }],
			[{ tool: "relay_run", by: ["a", "b", "c", "d", "e"] }],
			[{ tool: "relay_run", by: ["name", "name"] }],
			[{ tool: "Relay Run", by: ["name"] }],
			[{ tool: "relay_run", by: ["tool name"] }],
			[{ tool: "relay_run", by: ["name"], reads: true }],
			[RELAY, { ...RELAY }],
			Array.from({ length: 9 }, (_, at) => ({
				tool: `relay_${at}`,
				by: ["n"],
			})),
		]) {
			expect(relaysOf({ relayTools }), JSON.stringify(relayTools)).toEqual({
				unread: "shape",
			});
		}
	});

	it("are unread where the key is spelt another way", () => {
		for (const key of ["relayTool", "RelayTools", "relay_tools"]) {
			expect(relaysOf({ [key]: [RELAY] }), key).toEqual({ unread: "shape" });
		}
	});
});

describe("the tool a relay's call ran", () => {
	it("is the first argument the relay is told by that the call gives", () => {
		const args = { name: "second", tool_name: "first", arguments: {} };

		expect(relayedTool([RELAY], "relay_run", args)).toBe("first");
		expect(relayedTool([RELAY], "relay_run", { name: "second" })).toBe(
			"second",
		);
	});

	it("is none for a tool that isn't a relay, or a call that names none", () => {
		expect(relayedTool([RELAY], "page_read", { name: "x" })).toBeUndefined();
		expect(relayedTool([], "relay_run", { name: "x" })).toBeUndefined();
		expect(relayedTool([RELAY], "relay_run", { tool: "x" })).toBeUndefined();
		expect(relayedTool([RELAY], "relay_run", { name: "" })).toBeUndefined();
		expect(relayedTool([RELAY], "relay_run", { name: 7 })).toBeUndefined();
		expect(relayedTool([RELAY], "relay_run", "name")).toBeUndefined();
	});
});

describe("the retrieval tools a machine's config adds", () => {
	it("are the names it lists, added to the package's own in the scope", () => {
		const told = retrievalsOf({ retrievalTools: ["page_read", "read"] });

		expect(told).toEqual({ value: ["page_read", "read"] });
		expect(scoped(told.value)).toContain("page_read");
		expect(
			scoped(told.value).filter((tool) => tool === "read"),
			"a name the package holds already is in the scope once",
		).toHaveLength(1);
	});

	it("are none where the config names none, and the scope is the package's own", () => {
		expect(retrievalsOf({})).toEqual({});
		expect(scoped()).toEqual(scoped([]));
		expect(scoped()).toContain("read");
	});

	it("are unread where the list isn't tools' names, no two alike", () => {
		for (const retrievalTools of [
			"page_read",
			["Page Read"],
			["page_read", "page_read"],
			[{ tool: "page_read" }],
			Array.from({ length: 65 }, (_, at) => `tool_${at}`),
		]) {
			expect(
				retrievalsOf({ retrievalTools }),
				JSON.stringify(retrievalTools).slice(0, 60),
			).toEqual({ unread: "shape" });
		}
	});

	it("are unread where the key is spelt another way", () => {
		for (const key of ["retrievalTool", "retrieval_tools"]) {
			expect(retrievalsOf({ [key]: ["page_read"] }), key).toEqual({
				unread: "shape",
			});
		}
	});
});

describe("what a machine tells the ledger", () => {
	it("is each list its config names, read from the config it is handed", () => {
		const told = toldLedgerTools(() =>
			holding({ relayTools: [RELAY], retrievalTools: ["page_read"] }),
		);
		expect(told).toEqual({ relays: [RELAY], retrievals: ["page_read"] });
	});

	it("is nothing of a list that can't be read, and the other all the same", () => {
		const told = toldLedgerTools(() =>
			holding({ relayTools: "relay_run", retrievalTools: ["page_read"] }),
		);
		expect(told).toEqual({ relays: [], retrievals: ["page_read"] });
	});

	it("is nothing where the config didn't load", () => {
		const told = toldLedgerTools(() => ({
			ok: false,
			path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
			error: "It isn't JSON.",
		}));
		expect(told).toEqual({ relays: [], retrievals: [] });
	});
});
