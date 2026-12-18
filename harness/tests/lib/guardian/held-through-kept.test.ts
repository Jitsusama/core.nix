/**
 * A row held for the person's word, passed by a yes kept before it
 * reached the session, says that yes's age in the line that tells
 * the session of the pick.
 *
 * Their yes on a row can be kept by their machine's daemon while the
 * session is parked or its node is off, and handed on later. The
 * line that tells the session of the pick starts it on the act, and
 * until this said nothing of when the yes was given: its age came in
 * a message after the round that made the call. So the line says it
 * itself, in the words that message has, before the call is made
 * again, and the message is then not said for that take.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { heldRowsThrough } from "../../../lib/guardian/held-through.ts";
import { keptRowsDir } from "../../../lib/guardian/kept-rows.ts";
import {
	forgetWanted,
	noteWanted,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import {
	type Giver,
	givenBy,
	toldAtTake,
} from "../../../lib/internal/session/given-by.ts";
import { wantId } from "../../../lib/internal/session/wants.ts";
import { rowsAt } from "../../support/heard-wants.ts";

const SINCE = "2026-11-12T06:40:02.000Z";
const GIVEN = "2026-11-12T06:57:56.000Z";
const AGAIN = "2026-11-12T06:58:40.000Z";
/** When the yes reached its session: 97 seconds after it was given. */
const REACHED = Date.parse("2026-11-12T06:59:33.400Z");
const KEY = "merge:a#1";

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-kept-yes" },
} as unknown as ExtensionContext;

/** The row's line as it read before a yes said when it was given. */
const YES_LINE =
	'The person answered the row "Held for your word: merging a#1" with "Merge a#1": that is their word for merging a#1 and for nothing else, so do it now, by the same call as before.';

const LEFT_LINE =
	'The person answered the row "Held for your word: merging a#1" with "Leave It": merging a#1 stays undone. Don\'t try it again or ask them another way, and carry on with what doesn\'t wait on it.';

/** What the line says after it of a yes kept 97 seconds, for the ask begun at SINCE. */
const KEPT =
	" What this session asked the person was answered just now by an answer they gave at 2026-11-12T06:57:56Z, 1 minute 37 seconds before it reached this session at 2026-11-12T06:59:33Z, to the ask it has made since 2026-11-12T06:40:02Z. It is their word of that second, for what the ask showed them then: weigh what it lets through as any yes of that age, and stop where what it acts on has moved since.";

/**
 * The merge of a#1 held on a row since `since`, in a session whose
 * load tells it of a pick: what the session was told, and a pick of
 * `label` given by `giver`, the want it answers named on it.
 */
function held(since = SINCE) {
	const told: [string, object | undefined][] = [];
	const pi = {
		events: createEventBus(),
		sendMessage: (message: { content: string }, how?: object) => {
			told.push([message.content, how]);
		},
	} as unknown as ExtensionAPI;
	heldRowsThrough(pi)(SESSION);
	const { wants, standing, pick } = rowsAt(Date.parse(since));
	noteWanted(SESSION, KEY, "merging a#1", Date.parse(since), {
		yes: "Merge a#1",
		typed: false,
		wants,
	});
	const want = wantId("approval", standing()?.since ?? "");
	const answer = (giver: Giver, label = "Merge a#1") => {
		const by = { ...giver, want };
		return { by, took: givenBy(by, () => pick(label)) };
	};
	return { told, answer };
}

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"], now: REACHED });
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
});

afterEach(() => vi.useRealTimers());

describe("the line that tells a session of a kept yes on a held row", () => {
	it("says when the yes was given and how long it was kept, and still starts the act", () => {
		const { told, answer } = held();

		const { by, took } = answer({ kept: { given: GIVEN, since: SINCE } });

		expect(took, "nothing is refused for its age").toBe(true);
		expect(told).toEqual([
			[`${YES_LINE}${KEPT}`, { triggerTurn: true, deliverAs: "steer" }],
		]);
		expect(yesTo(SESSION, KEY, REACHED), "their yes stands for the act").toBe(
			'their yes on its row, "Merge a#1"',
		);
		expect(toldAtTake(by, SESSION), "so nothing says it again").toBe(true);
	});

	it("says the row was said again where it began at another second", () => {
		const { told, answer } = held(AGAIN);

		answer({ kept: { given: GIVEN, since: SINCE } });

		expect(told[0]?.[0]).toBe(
			`${YES_LINE} What this session asked the person was answered just now by an answer they gave at 2026-11-12T06:57:56Z, 1 minute 37 seconds before it reached this session at 2026-11-12T06:59:33Z, to the ask it made since 2026-11-12T06:40:02Z and has said again since their word, in the same words, at 2026-11-12T06:58:40Z. It is their word of that second, for what the ask showed them then: weigh what it lets through as any yes of that age, and stop where what it acts on has moved since.`,
		);
	});

	it("says it of the answer that leaves the act undone too", () => {
		const { told, answer } = held();

		const { by } = answer({ kept: { given: GIVEN, since: SINCE } }, "Leave It");

		expect(told[0]?.[0]).toBe(`${LEFT_LINE}${KEPT}`);
		expect(toldAtTake(by, SESSION), "so nothing says it again").toBe(true);
	});

	it("reads to the letter as before where nothing was kept", () => {
		const cases: [string, Giver][] = [
			["no second named", {}],
			[
				"handed within ten seconds",
				{ kept: { given: "2026-11-12T06:59:25Z" } },
			],
			["given by a clock ahead", { kept: { given: "2026-11-12T07:00:00Z" } }],
		];
		for (const [why, giver] of cases) {
			forgetWanted(SESSION);
			const { told, answer } = held();

			const { by, took } = answer(giver);

			expect(took, why).toBe(true);
			expect(
				told.map(([line]) => line),
				why,
			).toEqual([YES_LINE]);
			expect(toldAtTake(by, SESSION), why).toBe(false);
		}
	});

	it("is said of the one answer its take was given, and of no other", () => {
		const { answer } = held();
		const { by } = answer({ kept: { given: GIVEN, since: SINCE } });

		expect(
			toldAtTake({ ...by }, SESSION),
			"another steer of the same words",
		).toBe(false);
	});
});
