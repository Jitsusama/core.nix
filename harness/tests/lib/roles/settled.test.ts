import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../lib/internal/config/loader.ts";
import {
	candidateWord,
	type RoleCandidate,
	type RolesTable,
	resolveRole,
	settledRoles,
	shippedRoles,
	WORK_ROLE_NAMES,
} from "../../../lib/roles/index.ts";

/** A config read from `sections`, as the loader answers one. */
const holding =
	(sections: Record<string, unknown>) =>
	async (): Promise<ConfigLoadResult> => ({
		ok: true,
		path: "/etc/config.json",
		config: { version: 1, sections },
	});

/** A shipped table of two rows, as a test's own package would hold it. */
const shipped = (): RolesTable => ({
	find: [{ provider: "openai", id: "astra", level: "high" }],
	watch: [{ provider: "anthropic", id: "sonnet", level: "medium" }],
});

/** A row as it is written. */
const row = (table: RolesTable, role: keyof RolesTable) =>
	table[role]?.map(candidateWord);

/** Whether a machine with only `providers` can ask a candidate. */
const only =
	(...providers: string[]) =>
	(candidate: RoleCandidate) =>
		providers.includes(candidate.provider);

describe("a machine's roles table", () => {
	it("is the shipped table where its config has no roles section", async () => {
		const { table, warning } = await settledRoles(holding({}), shipped);
		expect(table).toEqual(shipped());
		expect(warning).toBeUndefined();
	});

	it("lays a row the config names over the shipped row, whole, and keeps the rest", async () => {
		const { table, warning } = await settledRoles(
			holding({ roles: { table: { watch: ["anthropic/opus:low"] } } }),
			shipped,
		);
		expect(warning).toBeUndefined();
		expect(row(table, "watch"), "the config's row").toEqual([
			"anthropic/opus:low",
		]);
		expect(row(table, "find"), "the shipped row").toEqual([
			"openai/astra:high",
		]);
	});

	it("takes a row for a role the shipped table leaves out, and an empty one", async () => {
		const { table } = await settledRoles(
			holding({ roles: { table: { report: ["a/b"], find: [] } } }),
			shipped,
		);
		expect(row(table, "report"), "a role the package ships no row for").toEqual(
			["a/b"],
		);
		expect(row(table, "find"), "an empty row replaces the shipped one").toEqual(
			[],
		);
	});

	it("keeps the shipped table and says why where the section can't be read", async () => {
		const { table, warning } = await settledRoles(
			holding({
				roles: { table: { watch: ["anthropic/opus:low"], ponder: ["a/b"] } },
			}),
			shipped,
		);
		expect(table, "its good row goes with its bad one").toEqual(shipped());
		expect(warning).toBe(
			"the roles section of /etc/config.json is not read: roles.table names ponder, which is none of build, find, lead, config, report, list, watch",
		);
	});

	it("says a roles written beside sections, which nothing reads", async () => {
		const beside = async (): Promise<ConfigLoadResult> => ({
			ok: true,
			path: "/etc/config.json",
			config: { version: 1, sections: {} },
			strays: ["roles"],
			strayValues: { roles: { table: { watch: ["anthropic/opus:low"] } } },
		});
		const { table, warning } = await settledRoles(beside, shipped);
		expect(table).toEqual(shipped());
		expect(warning).toBe(
			"/etc/config.json holds roles beside sections, where nothing reads it: write it inside sections",
		);
	});

	it("keeps the shipped table and says why where the config itself can't be read", async () => {
		const failed = async (): Promise<ConfigLoadResult> => ({
			ok: false,
			path: "/etc/config.json",
			error: "config.json: bad JSON",
		});
		const { table, warning } = await settledRoles(failed, shipped);
		expect(table).toEqual(shipped());
		expect(warning).toBe("config.json: bad JSON");
	});
});

describe("the table the package ships", () => {
	const table = shippedRoles();

	// Watching names one and no second: Opus 5.5 at high is the cheapest
	// setting measured to rest without a message its watch owed no more
	// often than its bar allowed, so nothing cheaper follows it.
	it("names every role, each candidate with its effort, and one candidate for watching", () => {
		expect(row(table, "watch"), "watching's row").toEqual([
			"anthropic/claude-opus-5-5:high",
		]);
		for (const role of WORK_ROLE_NAMES) {
			const candidates = table[role] ?? [];
			expect(candidates.length, `${role} has a candidate`).toBeGreaterThan(0);
			for (const candidate of candidates) {
				expect(
					candidate.level,
					`${role}'s ${candidateWord(candidate)} names its effort`,
				).toBeDefined();
			}
		}
	});

	it("runs each role on its first choice where a machine has every maker's models", () => {
		const reach = only("anthropic", "openai", "claude-code");
		const first = Object.fromEntries(
			WORK_ROLE_NAMES.map((role) => {
				const { candidate } = resolveRole(table, role, reach);
				return [role, candidate && candidateWord(candidate)];
			}),
		);
		expect(first).toEqual({
			build: "anthropic/claude-fable-5-2:high",
			find: "openai/gpt-6.3-astra:high",
			lead: "anthropic/claude-opus-5-5:high",
			config: "anthropic/claude-opus-5-5:medium",
			report: "anthropic/claude-opus-5-5:high",
			list: "anthropic/claude-fable-5-2:medium",
			watch: "anthropic/claude-opus-5-5:high",
		});
	});

	it("resolves every role on a machine with Anthropic's models alone", () => {
		for (const role of WORK_ROLE_NAMES) {
			const resolved = resolveRole(table, role, only("anthropic"));
			expect(resolved.candidate?.provider, role).toBe("anthropic");
		}
		expect(
			resolveRole(table, "find", only("anthropic")),
			"finding falls to Opus and names what it passed",
		).toMatchObject({
			candidate: { id: "claude-opus-5-5", level: "high" },
			passed: ["openai/gpt-6.3-astra:high"],
		});
	});

	// Finding names Astra first, which was marked higher at finding out,
	// and a session started on it is moved up to what building runs on
	// as one started on Opus is, once its work turns to building: pi's
	// own summariser, which writes for it, names the kind too.
	it("runs finding on Astra, passing nothing, on a machine with OpenAI's models alone", () => {
		expect(resolveRole(table, "find", only("openai"))).toMatchObject({
			candidate: { provider: "openai", id: "gpt-6.3-astra", level: "high" },
			rank: 0,
			passed: [],
		});
	});

	it("refuses a shipped file its reader can't take, saying why", () => {
		expect(() => shippedRoles('{ "table": { "ponder": [] } }')).toThrow(
			"data/roles.json.table names ponder",
		);
	});
});
