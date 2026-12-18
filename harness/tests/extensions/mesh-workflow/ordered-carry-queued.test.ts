/**
 * An ordered carry ends no run while words wait in pi's queue for it:
 * pi's abort moves queued words into the editor, where nobody sends
 * them on a session with no person, and they hold every later carry and
 * reload as «text is typed and unsent». The run is let read them and
 * end, and the carry looks again then.
 */
import { describe, expect, it } from "vitest";
import {
	createOrderedCarrying,
	type OrderedCarry,
} from "../../../extensions/mesh-workflow/ordered-carry.ts";
import { until } from "../../support/until.ts";

/** A carry the session asked of itself. */
const ORDER: OrderedCarry = {
	to: "tern",
	why: "its record-keeper machine seats no session",
	by: "LRKHNI",
	itself: true,
};

const WAITING = "messages wait for it";

/** What the session is doing, as the test moves it. */
interface At {
	idle: boolean;
	queued: boolean;
}

/**
 * A session mid-run as an ordered carry sees it. Each look at its holds
 * waits until the test lets it go, as a look reading its trees takes a
 * while, and says words are queued where they are; its run is waited
 * on only until the test says it settled.
 */
function session(at: At) {
	const did: string[] = [];
	const refused: string[] = [];
	const told: string[] = [];
	const looks: (() => void)[] = [];
	const ordering = createOrderedCarrying({
		session: () => "s-queued",
		idle: () => at.idle,
		abort: () => did.push("abort"),
		waiting: () => at.queued,
		holds: () =>
			new Promise((done) => {
				looks.push(() => done(at.queued ? WAITING : undefined));
			}),
		hold: () => ({ release: () => undefined, carried: () => undefined }),
		carry: async ({ to }) => {
			did.push(`carry to ${to}`);
		},
		refuse: async (why) => {
			refused.push(why);
		},
		tell: (text) => told.push(text),
		close: () => did.push("close"),
		carryOn: () => did.push("taken up"),
		waitMs: 10_000,
		lookMs: 1_000,
		now: () => 0,
		sleep: () => new Promise<void>(() => undefined),
	});
	/** Lets the look in hand say what it found. */
	const look = async (what: string) => {
		await until(what, () => looks.length > 0);
		looks.shift()?.();
	};
	return { did, refused, told, ordering, look };
}

describe("an ordered carry with words queued for the session", () => {
	it("leaves the run under way alone while it looks, so the words refusing it reach no editor", async () => {
		const at = { idle: false, queued: true };
		const one = session(at);

		const order = one.ordering.order(ORDER);
		await until("its look began", () => true);
		one.ordering.turnEnded();
		one.ordering.started();
		await one.look("its first look");
		await order;

		expect(one.refused).toEqual([WAITING]);
		expect(one.did, "its run ended, and taken up again").toEqual([]);
	});

	it("lets the run read words queued after its first look, then carries once it ends", async () => {
		const at = { idle: false, queued: false };
		const one = session(at);

		const order = one.ordering.order(ORDER);
		await one.look("its first look");
		await until("it lets the turn end", () =>
			one.told.some((text) => text.includes("letting the turn under way end")),
		);
		at.queued = true;
		one.ordering.turnEnded();
		expect(one.did, "the run ended over words it has yet to read").toEqual([]);
		at.queued = false;
		one.ordering.turnEnded();
		expect(one.did, "the next turn's end, nothing queued").toEqual(["abort"]);
		at.idle = true;
		one.ordering.settled();
		await one.look("its look once the run ended");
		await order;

		expect(one.refused).toEqual([]);
		expect(one.did).toEqual(["abort", "carry to tern", "close"]);
	});

	it("still ends the run where nothing is queued, as it always has", async () => {
		const at = { idle: false, queued: false };
		const one = session(at);

		const order = one.ordering.order(ORDER);
		await until("its look began", () => true);
		one.ordering.turnEnded();
		await one.look("its first look");
		at.idle = true;
		one.ordering.settled();
		await one.look("its look once the run ended");
		await order;

		expect(one.did).toEqual(["abort", "carry to tern", "close"]);
	});
});
