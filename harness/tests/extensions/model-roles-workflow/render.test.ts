/**
 * What `/model-roles` says of each kind of work, with the theme's
 * colours left out.
 */

import type { Theme } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { renderWorkRoles } from "../../../extensions/model-roles-workflow/render.ts";

/** A theme that colours nothing, so a line reads as its words. */
const plain = { fg: (_colour: string, text: string) => text } as Theme;

describe("what each kind of work runs on here, as the panel says it", () => {
	it("says a role's model and effort, and nothing more where it is the first choice", () => {
		const lines = renderWorkRoles(
			[
				{
					role: "build",
					model: { provider: "anthropic", id: "fable" },
					level: "high",
					rank: 0,
					passed: [],
				},
			],
			undefined,
			plain,
		);
		expect(lines).toEqual(["", "  Work", "    build  anthropic/fable:high"]);
	});

	it("names the candidates passed over, and lines the roles' names up", () => {
		const lines = renderWorkRoles(
			[
				{
					role: "find",
					model: { provider: "anthropic", id: "opus" },
					level: "high",
					rank: 1,
					passed: ["openai/astra:high"],
				},
				{
					role: "config",
					model: { provider: "anthropic", id: "opus" },
					level: "medium",
					rank: 0,
					passed: [],
				},
			],
			undefined,
			plain,
		);
		expect(lines.slice(2)).toEqual([
			"    find    anthropic/opus:high  (not here: openai/astra:high)",
			"    config  anthropic/opus:medium",
		]);
	});

	it("says a role that fell to the machine's default model, which has no effort of the table's", () => {
		const lines = renderWorkRoles(
			[
				{
					role: "watch",
					model: { provider: "google", id: "neon" },
					rank: -1,
					passed: ["anthropic/sonnet:medium"],
				},
			],
			undefined,
			plain,
		);
		expect(lines[2]).toBe(
			"    watch  google/neon  (this machine's default model; not here: anthropic/sonnet:medium)",
		);
	});

	it("says a role with no model to ask, and why the machine's own rows aren't read", () => {
		const lines = renderWorkRoles(
			[{ role: "lead", rank: -1, passed: ["anthropic/opus:high"] }],
			"the roles section of config.json is not read",
			plain,
		);
		expect(lines.slice(1)).toEqual([
			"  Work",
			"    the roles section of config.json is not read",
			"    lead  no model this machine can ask  (not here: anthropic/opus:high)",
		]);
	});

	it("says settings that couldn't be read, where that is why a role has no default to run on", () => {
		const lines = renderWorkRoles(
			[
				{
					role: "lead",
					rank: -1,
					passed: [],
					unread: "pi's settings couldn't be read: held",
				},
			],
			undefined,
			plain,
		);
		expect(lines[2]).toBe(
			"    lead  no model this machine can ask  (pi's settings couldn't be read: held)",
		);
	});
});
