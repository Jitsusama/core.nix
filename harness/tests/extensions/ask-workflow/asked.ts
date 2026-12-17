/**
 * `ask` as a case calls it: the tool its extension registers with a pi
 * that hears nothing else, and the words it answers its caller for the
 * questions a case names, in the session the case describes.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import ask from "../../../extensions/ask-workflow/index.ts";
import type { CalledTool } from "../../support/fake-pi.ts";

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
