/**
 * What `/model-roles` reads of a session whose registry lists the
 * kinds of work beside its models.
 */

import { describe, expect, it } from "vitest";
import { readModelRoles } from "../../../extensions/model-roles-workflow/reading.ts";
import type { RolesDeps } from "../../../extensions/model-roles-workflow/started.ts";

/** A model as the registry lists it, priced by what a cache read costs. */
const priced = (provider: string, id: string, cacheRead: number) => ({
	provider,
	id,
	cost: { input: 1, output: 1, cacheRead, cacheWrite: 1 },
});

const MODELS = [
	priced("acme", "small", 1),
	priced("acme", "middle", 3),
	priced("acme", "large", 5),
	// As pi lists a role: a model that prices nothing.
	priced("role", "find", 0),
	priced("role", "build", 0),
];

const deps: RolesDeps = {
	settled: async () => ({
		table: { find: [{ provider: "acme", id: "large", level: "high" }] },
		warning: "the machine's rows are odd",
	}),
	argv: () => [],
	machineDefault: () => ({ provider: "acme", id: "middle" }),
};

const ctx = {
	cwd: "/work",
	isProjectTrusted: () => true,
	modelRegistry: { getAvailable: () => MODELS },
} as never;

describe("what /model-roles reads", () => {
	it("derives premium, primary and light from the priced models, leaving the roles out", async () => {
		const { roles, archaic } = await readModelRoles(ctx, deps);
		expect(roles).toEqual([
			{ provider: "acme", premium: "large", primary: "middle", light: "small" },
		]);
		expect(archaic).toEqual([]);
	});

	it("says what each kind of work runs on, and why the machine's rows aren't read", async () => {
		const { work, warning } = await readModelRoles(ctx, deps);
		expect(work.find((one) => one.role === "find")).toMatchObject({
			model: { provider: "acme", id: "large" },
			level: "high",
			rank: 0,
		});
		expect(
			work.find((one) => one.role === "build"),
			"a role with no row runs on the machine's default",
		).toMatchObject({ model: { provider: "acme", id: "middle" }, rank: -1 });
		expect(warning).toBe("the machine's rows are odd");
	});
});
