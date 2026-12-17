/**
 * A landing its session takes back from its person's list: which of
 * its own it may, the mark that says so, and the ask on pi's bus its
 * peer's keeper answers.
 *
 * On 16 December 2026 the only way a landing left the person's list
 * was the "read" their launcher sends, and a shell sent it: their
 * record said they read three landings they never opened.
 */
import { describe, expect, it } from "vitest";
import {
	askLandingWithdrawn,
	isLandingWithdrawAsk,
	isLandingWithdrawn,
	LANDING_WITHDRAW_ASK,
	type LandingWithdrawAsk,
	leftToTakeBack,
	takeBackLanding,
	withdrawnAmong,
} from "../../../../lib/internal/session/landing-withdrawn.ts";
import type { Landing } from "../../../../lib/internal/session/landings.ts";

const NOON = Date.parse("2026-12-17T12:00:00.000Z");
const AT_NOON = "2026-12-17T12:00:00.000Z";

/** A landing of `ref`, said at `at`, a time written as its session wrote it. */
const landing = (ref: string, at = "2026-12-17T09:30:00.000Z"): Landing => ({
	at,
	ref,
	what: `${ref} landed`,
});

const WIDGETS = landing("widgets#12");
const NOTES = landing("notes#3", "2026-12-17T08:00:00.000Z");

describe("a landing asked back by its session", () => {
	it("is taken, with a mark of its ref and its time letter for letter and when it was taken back", () => {
		// A time no clock here would write so: it is copied, never read.
		const odd = landing("widgets#12", "2026-12-17T09:30:00+00:00");

		expect(takeBackLanding([NOTES, odd], [], "widgets#12", NOON)).toEqual({
			how: "taken",
			landing: odd,
			mark: {
				ref: "widgets#12",
				at: "2026-12-17T09:30:00+00:00",
				withdrawn: AT_NOON,
			},
		});
	});

	it("is named whole, the case of its letters and the space about it aside", () => {
		const taken = (ref: string) =>
			takeBackLanding([WIDGETS, NOTES], [], ref, NOON).how;

		expect([
			taken(" Widgets#12 "),
			taken("widgets#1"),
			taken("#12"),
			taken(""),
		]).toEqual(["taken", "none", "none", "none"]);
	});

	it("is none where the session holds no landing of that ref, as with another session's", () => {
		expect(takeBackLanding([NOTES], [], "widgets#12", NOON)).toEqual({
			how: "none",
		});
	});

	it("is already taken back where it was before, with the mark it has", () => {
		const mark = { ref: "widgets#12", at: WIDGETS.at, withdrawn: AT_NOON };

		expect(
			takeBackLanding([WIDGETS], [mark], "widgets#12", NOON + 60_000),
		).toEqual({ how: "already", landing: WIDGETS, mark });
	});

	it("is taken anew where its ref landed again since the mark", () => {
		const before = {
			ref: "widgets#12",
			at: "2026-12-16T09:30:00.000Z",
			withdrawn: "2026-12-16T10:00:00.000Z",
		};

		expect(takeBackLanding([WIDGETS], [before], "widgets#12", NOON).how).toBe(
			"taken",
		);
	});

	// Each is the person's record of what went out in their name on no
	// line of theirs, and an approval's row is where they withdraw it.
	it("is the person's, and not taken, where it is an approval or the session's posts", () => {
		const approved: Landing = {
			...landing("gadgets#88"),
			approval: { change: "https://changes.example/acme/gadgets/88" },
		};
		const posted: Landing = {
			...landing("gadgets#89"),
			posted: {
				kind: "review",
				change: "https://changes.example/acme/gadgets/89",
				on: "line",
				posts: 2,
			},
		};

		expect(takeBackLanding([approved, posted], [], "gadgets#88", NOON)).toEqual(
			{ how: "theirs", landing: approved },
		);
		expect(takeBackLanding([approved, posted], [], "gadgets#89", NOON)).toEqual(
			{ how: "theirs", landing: posted },
		);
	});
});

describe("the marks a presence says", () => {
	const mark = (of: Landing, withdrawn = AT_NOON) => ({
		ref: of.ref,
		at: of.at,
		withdrawn,
	});

	it("are those of the landings it says, one a landing, in the landings' order", () => {
		const gone = mark(landing("gadgets#7"));
		const again = mark(landing("notes#3", "2026-12-16T08:00:00.000Z"));

		expect(
			withdrawnAmong(
				[WIDGETS, NOTES],
				[
					gone,
					again,
					mark(NOTES),
					mark(WIDGETS),
					mark(NOTES, "2026-12-17T13:00:00.000Z"),
				],
			),
		).toEqual([mark(WIDGETS), mark(NOTES)]);
	});

	it("leave a session only what it has not taken back, and what is its to take", () => {
		const approved: Landing = {
			...landing("gadgets#88"),
			approval: { change: "https://changes.example/acme/gadgets/88" },
		};

		expect(leftToTakeBack([WIDGETS, approved, NOTES], [mark(WIDGETS)])).toEqual(
			[NOTES],
		);
	});

	it("are read only where each names a landing and a time it was taken back", () => {
		const read = (data: unknown) => isLandingWithdrawn(data);

		expect([
			read(mark(WIDGETS)),
			read({ ...mark(WIDGETS), more: "kept" }),
			read({ ref: "widgets#12", at: WIDGETS.at }),
			read({ ref: "", at: WIDGETS.at, withdrawn: AT_NOON }),
			read({ ref: "widgets#12", at: "", withdrawn: AT_NOON }),
			read({ ref: "widgets#12", at: WIDGETS.at, withdrawn: "soon" }),
			read({ ref: "widgets#12", at: WIDGETS.at, withdrawn: NOON }),
			read([mark(WIDGETS)]),
			read(null),
		]).toEqual([true, true, false, false, false, false, false, false, false]);
	});
});

describe("a landing asked back over the bus", () => {
	/** A bus whose one listener fills each ask as `fill` does. */
	const busThat = (fill: (ask: LandingWithdrawAsk) => void) => ({
		emit(channel: string, data: unknown) {
			if (channel === LANDING_WITHDRAW_ASK && isLandingWithdrawAsk(data))
				fill(data);
		},
	});

	it("is what its peer's keeper filled in before the ask returned, asked as the session and the ref it named", () => {
		const asked: LandingWithdrawAsk[] = [];
		const took = takeBackLanding([WIDGETS], [], "widgets#12", NOON);
		const bus = busThat((ask) => {
			asked.push({ session: ask.session, ref: ask.ref });
			ask.took = took;
			ask.holds = [NOTES];
		});

		expect(askLandingWithdrawn(bus, "the-session", "widgets#12")).toEqual({
			took,
			holds: [NOTES],
		});
		expect(asked).toEqual([{ session: "the-session", ref: "widgets#12" }]);
	});

	it("holds nothing more where its keeper named none", () => {
		const bus = busThat((ask) => {
			ask.took = { how: "none" };
		});

		expect(askLandingWithdrawn(bus, "the-session", "widgets#12")).toEqual({
			took: { how: "none" },
			holds: [],
		});
	});

	it("took nothing back where nobody answered, where the answer is none this version reads, or where there is no bus", () => {
		const unread = busThat((ask) => {
			Reflect.set(ask, "took", { how: "gone" });
		});

		expect([
			askLandingWithdrawn(
				busThat(() => {}),
				"the-session",
				"widgets#12",
			),
			askLandingWithdrawn(unread, "the-session", "widgets#12"),
			askLandingWithdrawn(undefined, "the-session", "widgets#12"),
		]).toEqual([undefined, undefined, undefined]);
	});

	it("is an ask only with a session and a ref", () => {
		expect([
			isLandingWithdrawAsk({ session: "s", ref: "widgets#12" }),
			isLandingWithdrawAsk({ session: "s" }),
			isLandingWithdrawAsk({ ref: "widgets#12" }),
			isLandingWithdrawAsk("widgets#12"),
		]).toEqual([true, false, false, false]);
	});
});
