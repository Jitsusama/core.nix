/**
 * A run is the person's from a line they type in the session's
 * window until pi says the run has ended.
 *
 * A close they left by a line is put back on its row, for their
 * press, only where its session tries it inside such a run
 * (lib/guardian/wanted.ts): what a session does on a peer's message
 * or a job's report is on no line of theirs. So the hearing of typed
 * lines also hears pi's `agent_end`, and this holds the two together.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { hearTypedWords } from "../../../extensions/review-integration/typed.ts";
import { backForTheirPress, noteWanted } from "../../../lib/guardian/wanted.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { aHomeEachCase, rowsHeard } from "../support/held-rows.ts";

aHomeEachCase("typed-run-ends-");

const KEY = "seal:retire:H1";
const ASKS = "retiring the hypha Calm Water";

/** A session with a window of the person's, and pi's events fired at it. */
function session() {
	const ctx = {
		hasUI: true,
		ui: { notify: () => {} },
		sessionManager: { getSessionId: () => "typed-run-ends" },
	} as unknown as ExtensionContext;
	const pi = fakePi();
	hearTypedWords(pi);
	const fires = (name: string, event: object) => {
		for (const handler of pi.recorded.handlers.get(name) ?? []) {
			handler(event, ctx);
		}
	};
	const types = (text: string) =>
		fires("input", { type: "input", source: "interactive", text });
	const runEnds = () => fires("agent_end", { type: "agent_end", messages: [] });
	return { ctx, types, runEnds };
}

describe("a run a line of the person's began", () => {
	it("is theirs until pi says it ended: a close their line left comes back only inside it", () => {
		const { ctx, types, runEnds } = session();
		const { row } = rowsHeard();
		noteWanted(ctx, KEY, `${ASKS}: its work moved`, Date.now(), {
			yes: "Retire It",
			typed: true,
			asks: ASKS,
		});
		const was = row();

		types("what is this?");
		expect(row(), "their line left the row standing").toBeUndefined();
		runEnds();
		expect(backForTheirPress(ctx, KEY), "in a run not theirs").toBeUndefined();
		expect(row(), "a row came back in a run not theirs").toBeUndefined();

		types("and now?");

		expect(backForTheirPress(ctx, KEY)).toBe("and now?");
		expect(row(), "its start, its words or its count moved").toEqual(was);
	});
});
