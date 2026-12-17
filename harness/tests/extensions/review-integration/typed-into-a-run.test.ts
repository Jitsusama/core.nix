/**
 * The hearing of the person's typed lines says of each whether it was
 * typed into a run under way: such a line is read before the run has
 * replied, so it is no answer to what that reply tells them
 * (lib/mesh/typed-say.ts).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { hearTypedWords } from "../../../extensions/review-integration/typed.ts";
import {
	forgetTypedLines,
	type TypedLine,
	tellTypedLines,
} from "../../../lib/guardian/typed-lines.ts";
import { fakePi } from "../../support/fake-pi.ts";

const ctx = {
	hasUI: true,
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "typed-into-a-run" },
} as unknown as ExtensionContext;

beforeEach(() => forgetTypedLines(ctx));

describe("a line the person types in the session's window", () => {
	it("is kept as typed into a run where pi says one is under way", () => {
		const heard: Pick<TypedLine, "text" | "into">[] = [];
		tellTypedLines(ctx, "test", (_session, { text, into }) =>
			heard.push({ text, into }),
		);
		const pi = fakePi();
		hearTypedWords(pi);
		const types = (text: string, streamingBehavior?: "steer" | "followUp") => {
			const event = { type: "input", source: "interactive", text };
			for (const handler of pi.recorded.handlers.get("input") ?? []) {
				handler({ ...event, streamingBehavior }, ctx);
			}
		};

		types("yes");
		types("go ahead", "steer");
		types("and then this", "followUp");

		expect(heard).toEqual([
			{ text: "yes", into: false },
			{ text: "go ahead", into: true },
			{ text: "and then this", into: true },
		]);
	});
});
