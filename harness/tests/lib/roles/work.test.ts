import { describe, expect, it } from "vitest";
import {
	candidateFrom,
	candidateWord,
	parseRolesTable,
	type RoleCandidate,
	type RolesTable,
	resolveRole,
} from "../../../lib/roles/index.ts";

/** A table read from what a file would hold, or a failure of the test. */
function tableFrom(held: unknown): RolesTable {
	const parsed = parseRolesTable(held, "roles");
	if (!parsed.ok) throw new Error(parsed.error);
	return parsed.value;
}

/** Whether a machine with only `providers` can ask a candidate. */
const only =
	(...providers: string[]) =>
	(candidate: RoleCandidate) =>
		providers.includes(candidate.provider);

describe("reading a candidate", () => {
	it("splits a provider, a model id and an effort", () => {
		expect(candidateFrom("openai/gpt-6.3-astra:high")).toEqual({
			provider: "openai",
			id: "gpt-6.3-astra",
			level: "high",
		});
	});

	it("keeps a colon that no effort follows as part of the id", () => {
		expect(candidateFrom("bedrock/anthropic.claude:0")).toEqual({
			provider: "bedrock",
			id: "anthropic.claude:0",
		});
	});

	it("keeps a slash after the first as part of the id", () => {
		expect(candidateFrom("router/vendor/model:low")).toEqual({
			provider: "router",
			id: "vendor/model",
			level: "low",
		});
	});

	it("reads nothing from a word with no provider or no id", () => {
		expect(candidateFrom("claude-opus-5-5"), "no provider").toBeUndefined();
		expect(candidateFrom("anthropic/"), "no id").toBeUndefined();
		expect(candidateFrom("anthropic/:high"), "an effort alone").toBeUndefined();
	});

	it("writes a candidate back as it was read", () => {
		for (const word of ["openai/astra:high", "router/vendor/model"]) {
			const read = candidateFrom(word);
			expect(read && candidateWord(read), word).toBe(word);
		}
	});
});

describe("reading a roles table", () => {
	it("reads nothing at all as a table that names no role", () => {
		expect(tableFrom(undefined)).toEqual({});
		expect(tableFrom({})).toEqual({});
	});

	it("reads each role's candidates in the order written", () => {
		const table = tableFrom({
			table: { find: ["openai/astra:high", "anthropic/opus:medium"] },
		});
		expect(table.find?.map(candidateWord)).toEqual([
			"openai/astra:high",
			"anthropic/opus:medium",
		]);
	});

	it("refuses a role it has no word for, naming it and the roles there are", () => {
		const parsed = parseRolesTable({ table: { ponder: ["a/b"] } }, "roles");
		expect(parsed).toEqual({
			ok: false,
			error: expect.stringMatching(/^roles\.table names ponder.*build, find/u),
		});
	});

	it("refuses a candidate that is no provider and id, naming its role", () => {
		const parsed = parseRolesTable({ table: { find: ["opus"] } }, "roles");
		expect(parsed).toMatchObject({
			ok: false,
			error: expect.stringContaining("roles.table.find must be a list"),
		});
	});

	it("refuses a row that is no list", () => {
		const parsed = parseRolesTable({ table: { find: "a/b" } }, "roles");
		expect(parsed).toMatchObject({
			ok: false,
			error: expect.stringContaining("roles.table.find must be a list"),
		});
	});

	it("refuses a key beside table rather than dropping it, naming it", () => {
		const parsed = parseRolesTable({ find: ["a/b"] }, "roles");
		expect(parsed).toEqual({
			ok: false,
			error: "roles holds find, and only table is read",
		});
	});

	it("refuses what is no object, in the words of where it was read", () => {
		expect(parseRolesTable(["a/b"], "data/roles.json")).toEqual({
			ok: false,
			error: "data/roles.json must be an object",
		});
		expect(parseRolesTable({ table: [] }, "roles")).toEqual({
			ok: false,
			error: "roles.table must be an object",
		});
	});
});

describe("resolving a role on a machine", () => {
	const table = tableFrom({
		table: {
			find: ["openai/astra:high", "anthropic/opus:high"],
			list: ["anthropic/fable:medium"],
			watch: [],
		},
	});

	it("takes the first candidate where the machine can ask it", () => {
		expect(resolveRole(table, "find", only("openai", "anthropic"))).toEqual({
			role: "find",
			candidate: { provider: "openai", id: "astra", level: "high" },
			rank: 0,
			passed: [],
		});
	});

	it("passes over a candidate the machine can't ask, and says which", () => {
		expect(resolveRole(table, "find", only("anthropic"))).toEqual({
			role: "find",
			candidate: { provider: "anthropic", id: "opus", level: "high" },
			rank: 1,
			passed: ["openai/astra:high"],
		});
	});

	it("resolves nothing where the machine can ask none, naming each it passed", () => {
		expect(resolveRole(table, "find", only("google"))).toEqual({
			role: "find",
			rank: -1,
			passed: ["openai/astra:high", "anthropic/opus:high"],
		});
	});

	it("resolves nothing for a role the table leaves out or gives an empty row", () => {
		const reach = only("openai", "anthropic");
		expect(resolveRole(table, "report", reach), "left out").toEqual({
			role: "report",
			rank: -1,
			passed: [],
		});
		expect(resolveRole(table, "watch", reach), "an empty row").toEqual({
			role: "watch",
			rank: -1,
			passed: [],
		});
	});

	it("takes the candidate after one its caller answers no for, as one that failed", () => {
		const reach = only("openai", "anthropic");
		const notAstra = (candidate: RoleCandidate) =>
			candidate.id !== "astra" && reach(candidate);
		expect(resolveRole(table, "find", notAstra)).toMatchObject({
			candidate: { provider: "anthropic", id: "opus" },
			rank: 1,
			passed: ["openai/astra:high"],
		});
	});
});
