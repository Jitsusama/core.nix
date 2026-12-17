/**
 * A run is the person's from a line they type in the session's
 * window until pi says the run has ended.
 *
 * A close they left by a line is put back on its row, for their
 * press, only where its session tries it inside such a run
 * (lib/guardian/wanted.ts): what a session does on a peer's message
 * or a job's report is on no line of theirs. So the hearing of typed
 * lines also hears pi's `agent_end`, and this holds the two together.
 *
 * A close they left is theirs by a yes as their next line only once
 * a reply has told them so, and a run that was stopped or failed
 * ends on no reply: the yes they type after it («go ahead») is for
 * something else.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { steerText } from "../../../extensions/mesh-workflow/steer.ts";
import { hearTypedWords } from "../../../extensions/review-integration/typed.ts";
import {
	awaitTheirYes,
	backForTheirPress,
	leftOnItsRow,
	noteWanted,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { aHomeEachCase, rowsHeard } from "../support/held-rows.ts";
import { runEndedOn } from "../support/run-ended.ts";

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
	const reads = (source: string, text: string) =>
		fires("input", { type: "input", source, text });
	const types = (text: string) => reads("interactive", text);
	const runEnds = (stopReason = "stop", text = "It stays open.") =>
		fires("agent_end", {
			type: "agent_end",
			messages: runEndedOn(stopReason, text),
		});
	return { ctx, types, reads, runEnds };
}

/** A close of `ctx` they left on its row, refused once as left. */
function leftAndRefused(ctx: ExtensionContext): void {
	const { picks } = rowsHeard();
	tellHeldThrough(ctx, () => {});
	noteWanted(ctx, KEY, `${ASKS}: its work moved`, Date.now(), {
		yes: "Retire It",
		leave: "Keep It Open",
		typed: true,
		asks: ASKS,
	});
	picks("Keep It Open");
	expect(leftOnItsRow(ctx, KEY), "they left it on its row").toBe(true);
	awaitTheirYes(ctx, KEY);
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

describe("a close they left, refused in a run", () => {
	it("is theirs by a yes as their next line once that run ended on a reply", () => {
		const { ctx, types, runEnds } = session();
		leftAndRefused(ctx);

		runEnds();
		types("go ahead");

		expect(yesTo(ctx, KEY, Date.now())).toBe("go ahead");
	});

	// Words of theirs that named no asking, to a session that has asked
	// more than once, are handed over by the mesh as an extension's: a
	// yes in them is their word for no act a guard holds.
	it("is not theirs by a yes in words that named no asking, handed over by the mesh", () => {
		const { ctx, reads, runEnds } = session();
		leftAndRefused(ctx);
		const said = steerText(
			{ text: "go ahead", from: "joel", file: "f" },
			{ busy: false },
			{ to: { asking: "unshown", kind: "question" }, asks: undefined },
		);

		runEnds();
		reads("extension", said);

		expect(said.endsWith("\n\ngo ahead"), "their words, as typed").toBe(true);
		expect(yesTo(ctx, KEY, Date.now()), "it took the close").toBeUndefined();
		expect(leftOnItsRow(ctx, KEY), "the close stays as they left it").toBe(
			true,
		);
	});

	it.each([
		["they stopped", "aborted", "It st"],
		["failed", "error", ""],
		["was cut short", "length", "It stays"],
		["ended on no words", "stop", ""],
	])("is not theirs by a yes after a run that %s", (_how, stopReason, text) => {
		const { ctx, types, runEnds } = session();
		leftAndRefused(ctx);

		runEnds(stopReason, text);
		types("go ahead");

		expect(yesTo(ctx, KEY, Date.now())).toBeUndefined();
	});
});
