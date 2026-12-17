/**
 * A pick on a row held for the person's word, given where no load is
 * there to tell its session.
 *
 * A row outlives the load that raised it, and a pick is told to the
 * session through whichever load last said how. Where none has, the
 * pick was read, nothing was told and nothing was kept, yet the answer
 * was said taken: the person's list read "Taken" over a row that
 * still stood, and the act they gave their word for was never done.
 * The pick now answers that it stands untold, so the answer is said
 * failed with its why and the row is answered again.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { keptRowsDir } from "../../../lib/guardian/kept-rows.ts";
import {
	dropWanted,
	forgetWanted,
	noteWanted,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import { GONE, UNTOLD } from "../../../lib/internal/session/took.ts";
import {
	type AskedWant,
	createWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const NOON = 1_800_000_000_000;
const KEY = "merge:a#1";

/** A session no load has said how to tell. */
const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-untold" },
} as unknown as ExtensionContext;

/** The merge of a#1 held on a row, and a pick of its yes. */
function held() {
	const heard: WantEvent[] = [];
	const bus = createEventBus();
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(NOON);
	wants.bind(bus);
	noteWanted(SESSION, KEY, "merging a#1", NOON, {
		yes: "Merge a#1",
		typed: false,
		wants,
		now: () => NOON,
	});
	const row = () => heard.filter((want) => want.kind === "approval").at(-1);
	const pick = () => {
		const last = row();
		if (last === undefined || last.said === null) return false;
		const yes = last.ask?.choices.find((one) => one.label === "Merge a#1");
		return wants.answer?.(wantId("approval", last.since), {
			value: yes?.value ?? "",
		});
	};
	return { row, pick, said: () => heard.length };
}

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
});

describe("a pick on a held row where no load is there to tell the session", () => {
	it("is answered untold, never taken, and the row stands as it was", () => {
		const { row, pick, said } = held();
		const before = row();
		const times = said();

		const took = pick();

		expect(took, "nothing was told, so nothing took it").toBe(UNTOLD);
		expect(row(), "the row stands as it was").toEqual(before);
		expect(said(), "and was said no more").toBe(times);
		expect(
			yesTo(SESSION, KEY, NOON),
			"no word of theirs is kept",
		).toBeUndefined();
	});

	it("is taken once a load says how to tell it", () => {
		const { pick } = held();
		pick();
		const told: string[] = [];
		tellHeldThrough(SESSION, (text) => told.push(text));

		const took = pick();

		expect(took, "the same row, answered again").toBe(true);
		expect(told).toHaveLength(1);
	});
});

describe("a pick on a held row whose act is no longer held", () => {
	it("is answered gone, never taken: it did nothing", () => {
		const told: string[] = [];
		tellHeldThrough(SESSION, (text) => told.push(text));
		// Wants that keep the row showing whatever lowers it, as a copy
		// from another load does.
		const asks: AskedWant[] = [];
		const wants = {
			raise: (_kind: string, _said: string, _since: Date, ask: AskedWant) => {
				asks.push(ask);
				return () => {};
			},
		} as unknown as ReturnType<typeof createWants>;
		noteWanted(SESSION, KEY, "merging a#1", NOON, {
			yes: "Merge a#1",
			typed: false,
			wants,
			now: () => NOON,
		});
		const yes = asks[0]?.choices.find((one) => one.label === "Merge a#1");
		dropWanted(SESSION, KEY);

		const took = asks[0]?.take({ value: yes?.value ?? "" });

		expect(took, "nothing was there for it to answer").toBe(GONE);
		expect(told, "and the session is told of no pick").toEqual([]);
		expect(
			yesTo(SESSION, KEY, NOON),
			"no word of theirs is kept",
		).toBeUndefined();
	});
});
