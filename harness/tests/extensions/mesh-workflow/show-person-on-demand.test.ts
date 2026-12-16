/**
 * `show_person` loads on demand: on 16 December one cloud room's
 * sessions read its 4,983 characters on every turn, and 14 of 146
 * called it. Its line in the index of tools that load on demand is
 * what a session reads of it until then.
 */

import { describe, expect, it } from "vitest";
import { loadableIndex } from "../../../extensions/loadout-workflow/loadable.ts";
import { startSession } from "./support/mesh.ts";

/** The tool as a conversation reads it. */
interface Read {
	readonly description?: string;
	readonly exposure?: string;
	readonly promptSnippet?: string;
}

async function showPerson(): Promise<Read> {
	const started = await startSession();
	return (started.tools.get("show_person") ?? {}) as unknown as Read;
}

describe("show_person, declared only where a session reaches for it", () => {
	it("is loaded on demand, not declared on every turn", async () => {
		expect((await showPerson()).exposure).toBe("deferred");
	});

	it("is named in the index by what it does for the person", async () => {
		const tool = await showPerson();
		const index = loadableIndex(
			[
				{
					name: "show_person",
					description: tool.description ?? "",
					exposure: "deferred",
				},
			],
			{ snippets: { show_person: tool.promptSnippet }, guidelines: {} },
		);

		expect(index).toContain(
			"- show_person: Point the person at something to look at (a PR, a page, a file, a diff, a terminal): it goes on their look list, never opened for them.",
		);
	});
});
