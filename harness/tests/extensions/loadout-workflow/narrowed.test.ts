/**
 * A search that names a tool loads that tool alone.
 *
 * 16 December, 61 sessions of one cloud room: 326 tools were loaded by
 * a search whose words named a tool, 106 of them the tool named. The
 * other 220 came with it, as `subagent` and `spend` came with "jobs list
 * background commands stop", and 199 of them were never called.
 */

import { describe, expect, it } from "vitest";
import type { LoadableTool } from "../../../extensions/loadout-workflow/loadable.ts";
import {
	narrowed,
	narrowedSaid,
} from "../../../extensions/loadout-workflow/narrowed.ts";

const deferred = (name: string, description: string): LoadableTool => ({
	name,
	description,
	exposure: "deferred",
});

const JOBS = deferred("jobs", "List this session's background work.\nMore.");
const SPEND = deferred("spend", "Report what pi has spent.");
const FLEET = deferred("subagent", "Read one thing several ways.");
const ASK = deferred("review_ask", "Put a change to other models.");
const PUT = deferred("ask", "Ask the user one or more questions.");
const TOOLS = [JOBS, SPEND, FLEET, ASK, PUT];

describe("what a search that names a tool comes to", () => {
	it("keeps the tool it named and leaves what came with it", () => {
		const search = narrowed(
			"jobs list background commands stop",
			["jobs", "subagent", "spend"],
			TOOLS,
			new Set(["bash", "jobs", "subagent", "spend"]),
		);

		expect(search).toEqual({
			loaded: [JOBS],
			held: [],
			left: ["subagent", "spend"],
		});
	});

	it("leaves a search that names no tool as pi ran it", () => {
		const search = narrowed(
			"lay a run on a run machine",
			["spend", "subagent"],
			TOOLS,
			new Set(["bash", "spend", "subagent"]),
		);

		expect(search).toBeUndefined();
	});

	it("reads a name as a whole word, never as part of another", () => {
		const search = narrowed(
			"review_ask council on a change, what it spends",
			["review_ask", "spend"],
			TOOLS,
			new Set(["review_ask", "spend"]),
		);

		expect(search?.loaded, "not ask, not spend").toEqual([ASK]);
		expect(search?.left).toEqual(["spend"]);
	});

	// "ask" and "review" are words a search for another tool opens with,
	// and pi ranks the tool that matches more of such a query first.
	it("leaves a query that opens with a one-word name pi ranked another tool first for", () => {
		const REVIEW = deferred("review", "Say what you are working on.");
		const asked = narrowed(
			"ask other models about a change",
			["review_ask", "ask"],
			TOOLS,
			new Set(["review_ask", "ask"]),
		);
		const reviewed = narrowed(
			"review a change with other models",
			["review_ask", "review"],
			[...TOOLS, REVIEW],
			new Set(["review_ask", "review"]),
		);

		expect(asked).toBeUndefined();
		expect(reviewed).toBeUndefined();
	});

	it("takes one-word names as their tools where the query is names alone", () => {
		const search = narrowed(
			"jobs spend",
			["subagent"],
			TOOLS,
			new Set(["bash", "subagent"]),
		);

		expect(search?.loaded).toEqual([JOBS, SPEND]);
		expect(search?.left).toEqual(["subagent"]);
	});

	it("takes a one-word name as its tool only where the query opens with it", () => {
		const about = narrowed(
			"council to ask other models about a change",
			["review_ask", "ask"],
			TOOLS,
			new Set(["review_ask", "ask"]),
		);
		const opens = narrowed(
			"ask the user a question",
			["ask", "review_ask"],
			TOOLS,
			new Set(["ask", "review_ask"]),
		);

		expect(about).toBeUndefined();
		expect(opens?.loaded).toEqual([PUT]);
		expect(opens?.left).toEqual(["review_ask"]);
	});

	it("loads a named tool the search's limit left out", () => {
		const search = narrowed(
			"jobs, review_ask",
			["subagent", "jobs"],
			TOOLS,
			new Set(["bash", "subagent", "jobs"]),
		);

		expect(search?.loaded).toEqual([JOBS, ASK]);
		expect(search?.left).toEqual(["subagent"]);
	});

	// Two searches of one turn can end in either order: the one that
	// named `subagent` may have said it is loaded before the other is read.
	it("leaves in place a tool another search of the turn named", () => {
		const search = narrowed(
			"jobs list background commands stop",
			["jobs", "subagent", "spend"],
			TOOLS,
			new Set(["bash", "jobs", "subagent", "spend"]),
			new Set(["subagent"]),
		);

		expect(search?.loaded).toEqual([JOBS]);
		expect(search?.left).toEqual(["spend"]);
	});

	// A session told a tool was "no longer available" searched for one it
	// still held, and three others came in its place.
	it("says a named tool the session held already, and loads nothing for it", () => {
		const search = narrowed(
			"jobs read background command",
			["subagent", "spend"],
			TOOLS,
			new Set(["bash", "jobs", "subagent", "spend"]),
		);

		expect(search).toEqual({
			loaded: [],
			held: ["jobs"],
			left: ["subagent", "spend"],
		});
	});
});

describe("what the session reads of it", () => {
	it("names what loaded by its first line, and what was left by name", () => {
		const said = narrowedSaid({
			loaded: [JOBS],
			held: [],
			left: ["subagent", "spend"],
		});

		expect(said).toBe(
			[
				"Loaded 1 tool, the one the search named. It is available from your next call:",
				"- jobs: List this session's background work.",
				"Matched too and not loaded: subagent, spend. A search loads the tools it names and no others; name several to load them together.",
			].join("\n"),
		);
	});

	it("says tools held already are there to call", () => {
		const said = narrowedSaid({
			loaded: [],
			held: ["jobs", "spend"],
			left: [],
		});

		expect(said).toBe(
			"Nothing loaded. Loaded already, to call as they are: jobs, spend.",
		);
	});

	it("says several loaded, and one held beside them", () => {
		const said = narrowedSaid({
			loaded: [JOBS, SPEND],
			held: ["review_ask"],
			left: [],
		});

		expect(said).toBe(
			[
				"Loaded 2 tools, the ones the search named. They are available from your next call:",
				"- jobs: List this session's background work.",
				"- spend: Report what pi has spent.",
				"Loaded already, to call as they are: review_ask.",
			].join("\n"),
		);
	});
});
