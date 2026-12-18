/**
 * `ask` as a case calls it: the tool its extension registers with a pi
 * that hears nothing else, and the words it answers its caller for the
 * questions a case names, in the session the case describes. A session
 * with no screen of pi's and a person who is there are given here too,
 * for the cases that ask in one.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, vi } from "vitest";
import ask from "../../../extensions/ask-workflow/index.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { forgetNoPerson } from "../../../lib/internal/session/no-person.ts";
import type { CalledTool } from "../../support/fake-pi.ts";
import { forgetHeard } from "../../support/heard-wants.ts";

/** A theme that colours nothing, as a question's words are checked plain. */
const plain = {
	fg: (_role: string, text: string) => text,
	bg: (_role: string, text: string) => text,
	bold: (text: string) => text,
	italic: (text: string) => text,
	underline: (text: string) => text,
	strikethrough: (text: string) => text,
};

/** A session with no screen of pi's, as `ask` is handed one. */
export const NO_SCREEN = {
	hasUI: false,
	ui: { theme: plain },
	sessionManager: { getSessionId: () => "s-1" },
};

/**
 * Gives each case of the file that calls it a person who is there and
 * folders of its own, named from `prefix`: a runtime folder whose shell
 * says nothing and a state folder a parked question would be written
 * under. `begin` runs once they stand, and what the case heard is
 * forgotten when it ends.
 */
export function eachCaseAttended(prefix: string, begin: () => void): void {
	let scratch: string;
	beforeEach(() => {
		scratch = mkdtempSync(join(tmpdir(), prefix));
		vi.stubEnv("XDG_RUNTIME_DIR", scratch);
		vi.stubEnv("XDG_STATE_HOME", join(scratch, "state"));
		resetAway();
		forgetNoPerson();
		begin();
	});
	afterEach(() => {
		forgetHeard();
		vi.unstubAllEnvs();
		rmSync(scratch, { recursive: true, force: true });
	});
}

/** The `ask` tool, as its extension registers it. */
export function askTool(): CalledTool {
	let tool: CalledTool | undefined;
	const pi = {
		on: () => undefined,
		registerTool: (definition: CalledTool) => {
			tool = definition;
		},
	};
	ask(pi as unknown as ExtensionAPI);
	if (!tool) throw new Error("ask registered no tool");
	return tool;
}

/** What `ask` answers its caller for `questions`, in the session `ctx` is. */
export async function askedOf(
	questions: readonly unknown[],
	ctx: unknown,
): Promise<string> {
	const result = await askTool().execute(
		"t1",
		{ questions },
		undefined,
		undefined,
		ctx,
	);
	return result.content[0]?.text ?? "";
}
