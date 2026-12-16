/**
 * `ask` loads on demand: on 16 December one cloud room's sessions read
 * its 1,605 characters on every turn, and none of 146 called it. The
 * index of tools that load on demand still says what it is for.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import ask from "../../../extensions/ask-workflow/index.ts";
import { loadableIndex } from "../../../extensions/loadout-workflow/loadable.ts";

interface Registered {
	readonly name: string;
	readonly description: string;
	readonly exposure?: string;
	readonly promptSnippet?: string;
}

function registered(): Registered {
	let tool: Registered | undefined;
	const pi = {
		on: () => undefined,
		registerTool: (definition: Registered) => {
			tool = definition;
		},
	};
	ask(pi as unknown as ExtensionAPI);
	if (tool === undefined) throw new Error("ask registered no tool");
	return tool;
}

describe("ask, declared only where a session reaches for it", () => {
	it("is loaded on demand, not declared on every turn", () => {
		expect(registered().exposure).toBe("deferred");
	});

	// Undeclared, its description is read by nobody: the index line is
	// where a session learns when to reach for it.
	it("says in the index when to reach for it", () => {
		const tool = registered();
		const index = loadableIndex([{ ...tool, exposure: "deferred" }], {
			snippets: { ask: tool.promptSnippet },
			guidelines: {},
		});

		expect(index).toContain(
			"- ask: Ask the user one or more questions with options to pick from, to clarify requirements, get a preference or confirm a decision.",
		);
	});
});
