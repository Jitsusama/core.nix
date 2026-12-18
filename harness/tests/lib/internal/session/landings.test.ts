/**
 * Landings: what a session says it landed, how many stand, and when
 * a message only names one.
 */
import { EventEmitter } from "node:events";
import { describe, expect, it } from "vitest";
import {
	isLanding,
	LANDINGS_FOR_MS,
	type Landing,
	MOST_LANDINGS,
	namesLanding,
	onLanded,
	SESSION_LANDED,
	sayLanded,
	standing,
	withLanding,
} from "../../../../lib/internal/session/landings.ts";
import { SAID_NOTICE_KINDS } from "../../../../lib/internal/session/notice-kind.ts";

const noon = Date.parse("2026-11-01T12:00:00.000Z");
const landing = (ref: string, minutesAgo = 0): Landing => ({
	at: new Date(noon - minutesAgo * 60_000).toISOString(),
	ref,
	what: `${ref} landed`,
});

/** A bus as pi's: emit and on, with a disposer. */
function bus() {
	const emitter = new EventEmitter();
	return {
		emit: (channel: string, data: unknown) => emitter.emit(channel, data),
		on: (channel: string, handler: (data: unknown) => void) => {
			emitter.on(channel, handler);
			return () => emitter.off(channel, handler);
		},
	};
}

describe("a landing said on the bus", () => {
	it("is heard with its time and a single line", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{ ref: "agentic-harness.pi#920", what: "Carry  jobs\nacross" },
			noon,
		);

		expect(heard).toEqual([
			{
				at: "2026-11-01T12:00:00.000Z",
				ref: "agentic-harness.pi#920",
				what: "Carry jobs across",
			},
		]);
	});

	it("carries the areas a merge touched, and none when it said none", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(events, { ref: "a#1", what: "one", areas: ["lib/mesh"] }, noon);
		sayLanded(events, { ref: "a#2", what: "two", areas: [] }, noon);

		expect(heard.map((one) => one.areas)).toEqual([["lib/mesh"], undefined]);
		expect(
			isLanding({ ...landing("x"), areas: ["lib/mesh"] }),
			"a landing whose areas are text is one",
		).toBe(true);
		expect(
			isLanding({ ...landing("x"), areas: ["lib/mesh", 1] }),
			"a landing with an area that is no text is none",
		).toBe(false);
		expect(
			isLanding({ ...landing("x"), areas: "lib/mesh" }),
			"a landing whose areas are no list is none",
		).toBe(false);
	});

	it("is not heard when it isn't one", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		events.emit(SESSION_LANDED, { ref: "core.nix#1", what: "no time" });
		events.emit(SESSION_LANDED, { ...landing(""), ref: "" });

		expect(heard).toEqual([]);
		expect(
			isLanding({ ...landing("x"), person: "Try it" }),
			"a landing whose person's line is text is one",
		).toBe(true);
		expect(
			isLanding({ ...landing("x"), person: 1 }),
			"a landing whose person's line is a number is none",
		).toBe(false);
		expect(
			isLanding({ ...landing("x"), url: "https://x.invalid/1" }),
			"a landing whose url is text is one",
		).toBe(true);
		expect(
			isLanding({ ...landing("x"), url: 1 }),
			"a landing whose url is a number is none",
		).toBe(false);
		expect(
			isLanding({ ...landing("x"), commit: "2fcf2d5d42df" }),
			"a landing whose commit is text is one",
		).toBe(true);
		expect(
			isLanding({ ...landing("x"), commit: 1 }),
			"a landing whose commit is a number is none",
		).toBe(false);
		expect(
			isLanding({ ...landing("x"), commit: "main --all" }),
			"a landing whose commit is no commit id is none",
		).toBe(false);
		expect(
			isLanding({ ...landing("x"), commit: "" }),
			"a landing whose commit is empty is none",
		).toBe(false);
	});

	it("carries the commit a change landed as, when said", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{ ref: "agentic-harness.pi#1801", what: "x", commit: " 2fcf2d5d " },
			noon,
		);
		sayLanded(events, { ref: "core.nix#2141", what: "x", commit: "" }, noon);
		sayLanded(
			events,
			{ ref: "core.nix#2142", what: "x", commit: "HEAD~1; rm", onto: "main" },
			noon,
		);

		expect(heard[0]).toMatchObject({ commit: "2fcf2d5d" });
		expect(heard[1]).not.toHaveProperty("commit");
		expect(heard[2]).not.toHaveProperty("commit");
		expect(heard[2]).toMatchObject({ onto: "main" });
	});

	it("carries its web page and its person's line when said", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{
				ref: "core.nix#2140",
				what: "Landed",
				url: " https://github.com/Jitsusama/core.nix/pull/2140 ",
				person: "Try\nit",
			},
			noon,
		);
		sayLanded(events, { ref: "core.nix#2141", what: "x", url: "" }, noon);

		expect(heard[0]).toMatchObject({
			url: "https://github.com/Jitsusama/core.nix/pull/2140",
			person: "Try it",
		});
		expect(heard[1]).not.toHaveProperty("url");
	});

	// A line that only says there is nothing to read is one more to
	// read (WCJQSG, 16 December), so the one word that says so is kept
	// as no line at all.
	it("keeps no line for the person where theirs is the one word nothing", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{ ref: "core.nix#2140", what: "x", person: " Nothing. " },
			noon,
		);
		sayLanded(
			events,
			{ ref: "core.nix#2141", what: "x", person: "Nothing rings twice." },
			noon,
		);

		expect(heard[0]).not.toHaveProperty("person");
		expect(heard[1]).toMatchObject({ person: "Nothing rings twice." });
	});

	// With no line kept, a note to the repository's network said no
	// "For the person:" at all, and what counts merges that gave the
	// person nothing read each as one nobody had spoken for (B619F2B9,
	// 16 December). So the landing keeps that its merge said the word.
	it("marks a landing whose merge said the one word nothing", () => {
		const said = { ref: "core.nix#2142", what: "x" };

		const nothing = sayLanded(bus(), { ...said, person: "nothing" }, noon);
		const unsaid = sayLanded(bus(), said, noon);
		const line = sayLanded(bus(), { ...said, person: "Try it" }, noon);

		expect(nothing).toMatchObject({ nothingForPerson: true });
		expect(isLanding(nothing), "marked, it is still a landing").toBe(true);
		expect(unsaid).not.toHaveProperty("nothingForPerson");
		expect(line).not.toHaveProperty("nothingForPerson");
		expect(
			isLanding({ ...nothing, nothingForPerson: "nothing" }),
			"the word in the mark's place",
		).toBe(false);
	});
});

describe("the landings standing", () => {
	it("are the day's newest, at most five", () => {
		const many = [
			landing("a#1", 30),
			landing("a#2", 10),
			landing("a#3", LANDINGS_FOR_MS / 60_000 + 1),
			landing("a#4", 20),
			landing("a#5", 5),
			landing("a#6", 1),
			landing("a#7", 40),
		];

		expect(standing(many, noon).map((one) => one.ref)).toEqual(
			["a#6", "a#5", "a#2", "a#4", "a#1"].slice(0, MOST_LANDINGS),
		);
	});

	it("take a ref landing again in place of the earlier one", () => {
		const again = { ...landing("core.nix#1491"), what: "again" };

		expect(
			withLanding(
				[landing("core.nix#1491", 5), landing("core.nix#1490", 3)],
				again,
				noon,
			),
		).toEqual([again, landing("core.nix#1490", 3)]);
	});
});

describe("a message naming a landing", () => {
	const landings = [
		landing("agentic-harness.pi#920"),
		landing("PLAN-20261030-QMUYBH#14a"),
	];

	it.each([
		"#920 is merged and installed.",
		"PR 920 landed.",
		"Ticked 14a in PLAN-20261030-QMUYBH.",
	])("names one: %s", (text) => {
		expect(namesLanding(text, landings), `${text} names a landing`).toBe(true);
	});

	it.each([
		"#9201 is merged.",
		"920 tests pass.",
		"Ticked PLAN-20261030-IH3IS7#7.",
	])("names none: %s", (text) => {
		expect(namesLanding(text, landings), `${text} names no landing`).toBe(
			false,
		);
	});
});

describe("an approval said as a landing", () => {
	/** An approval of a colleague's change, as the review tools say one. */
	const approval = {
		change: "https://github.com/Harbour/wharf/pull/3101",
		author: "morgan",
		review: "77",
		on: "keep on approving it",
	};

	it("is heard whole, and again at its own time once taken back", () => {
		const events = bus();
		const heard: unknown[] = [];
		onLanded(events, (one) => heard.push(one));
		const said = { ref: "world#3101", what: "Approved world#3101", approval };
		const back = {
			...said,
			approval: {
				...approval,
				withdrawn: { at: "2026-11-01T12:05:00.000Z", how: "dismissed" },
			},
		};

		sayLanded(events, said, noon);
		sayLanded(events, back, noon);

		expect(heard).toEqual([
			{ at: "2026-11-01T12:00:00.000Z", ...said },
			{ at: "2026-11-01T12:00:00.000Z", ...back },
		]);
	});

	it("stands by when it was answered, past five landings since", () => {
		const answered: Landing = {
			...landing("world#3101 review 77", LANDINGS_FOR_MS / 60_000 + 30),
			approval: {
				...approval,
				withdrawn: {
					at: new Date(noon - 60_000).toISOString(),
					how: "dismissed",
				},
			},
		};
		const since = [30, 20, 10, 5, 3].map((ago, at) =>
			landing(`a#${at + 1}`, ago),
		);

		expect(withLanding(since, answered, noon).map((one) => one.ref)).toEqual([
			"world#3101 review 77",
			"a#5",
			"a#4",
			"a#3",
			"a#2",
		]);
	});

	it("stands no longer a day after it was answered", () => {
		const answered: Landing = {
			...landing("world#3101 review 77", 3 * (LANDINGS_FOR_MS / 60_000)),
			approval: {
				...approval,
				withdrawn: {
					at: new Date(noon - LANDINGS_FOR_MS - 60_000).toISOString(),
					how: "the host refused",
				},
			},
		};

		expect(withLanding([landing("a#1", 5)], answered, noon)).toEqual([
			landing("a#1", 5),
		]);
	});

	it.each([
		["no record", "yes"],
		["one that names no change", { author: "morgan" }],
		["one whose review is no text", { change: "x", review: 77 }],
		[
			"one taken back with no word of how",
			{ change: "x", withdrawn: { at: "2026-11-01T12:05:00.000Z" } },
		],
	])("is no landing where its approval is %s", (name, said) => {
		expect(
			isLanding({ ...landing("world#3101"), approval: said }),
			`${name} read as a landing`,
		).toBe(false);
	});
});

describe("a session's posts on a change said as a landing", () => {
	/** A review posted on a colleague's change, as the review tools say one. */
	const posted = {
		kind: "review",
		change: "https://github.com/Harbour/wharf/pull/3101",
		author: "morgan",
		verdict: "comment",
		on: "start",
		posts: 2,
	} as const;

	it("is heard whole, with no line for the person and no link", () => {
		const events = bus();
		const heard: unknown[] = [];
		onLanded(events, (one) => heard.push(one));
		const said = { ref: "world#3101 posts", what: "Reviewed it", posted };

		sayLanded(events, said, noon);

		expect(heard).toEqual([{ at: "2026-11-01T12:00:00.000Z", ...said }]);
	});

	it("takes the place of the one said before it under the same name", () => {
		const first: Landing = {
			...landing("world#3101 posts", 10),
			posted: { ...posted, posts: 1 },
		};
		const second: Landing = { ...landing("world#3101 posts", 1), posted };

		expect(withLanding([first], second, noon)).toEqual([second]);
	});

	it("is a landing with no verdict and no author", () => {
		const { verdict: _verdict, author: _author, ...bare } = posted;

		expect(
			isLanding({ ...landing("world#3101 posts"), posted: bare }),
			"a remark read as no landing",
		).toBe(true);
	});

	it.each(["own", "line", "start", "list", "bidding", "arrangement"])(
		"is a landing where a remark went on %s",
		(on) => {
			const { verdict: _verdict, ...remark } = posted;

			expect(
				isLanding({
					...landing("world#3101 posts"),
					posted: { ...remark, kind: "remark", on },
				}),
				`a remark that went on ${on} read as no landing`,
			).toBe(true);
		},
	);

	it.each([
		["no record", "yes"],
		["one of no kind", { ...posted, kind: "merge" }],
		["one that names no change", { ...posted, change: "" }],
		["one whose verdict is a word of its own", { ...posted, verdict: "lgtm" }],
		["one whose verdict is said as none", { ...posted, verdict: null }],
		["one that went on nothing named", { ...posted, on: "typed" }],
		["one that counts no post", { ...posted, posts: 0 }],
		["one that counts part of a post", { ...posted, posts: 1.5 }],
	])("is no landing where its posts are %s", (name, said) => {
		expect(
			isLanding({ ...landing("world#3101 posts"), posted: said }),
			`${name} read as a landing`,
		).toBe(false);
	});
});

// A session merges what it can undo without asking and tells its
// person after, so what undoes a merge is kept with its landing.
describe("what undoes a landing", () => {
	it("is carried in one line when its merge says it", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{
				ref: "core.nix#12383",
				what: "Say a look's kind",
				undo: "git revert -m 1\n  a7ba8cf6a4d2",
			},
			noon,
		);

		expect(heard).toEqual([
			expect.objectContaining({ undo: "git revert -m 1 a7ba8cf6a4d2" }),
		]);
	});

	it("is left out where none could be told, and is no landing as anything but words", () => {
		const events = bus();
		const said = sayLanded(events, { ref: "core.nix#1", what: "x" }, noon);

		expect(said).not.toHaveProperty("undo");
		expect(isLanding({ ...said, undo: 7 }), "a number for its undo").toBe(
			false,
		);
		expect(isLanding({ ...said, undo: "git revert 1" }), "words").toBe(true);
	});
});

// The mesh's note of a landing says it once, to the repository's
// network, in place of a line each writer wrote by hand.
describe("what is known wrong with a landing", () => {
	it("is carried in one line when its merge says it", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{
				ref: "core.nix#12383",
				what: "Say a look's kind",
				wrong: "No machine ran it;\n  a killed daemon loses its count.",
			},
			noon,
		);

		expect(heard).toEqual([
			expect.objectContaining({
				wrong: "No machine ran it; a killed daemon loses its count",
			}),
		]);
	});

	it("is kept as the one word where its merge said nothing is", () => {
		const said = sayLanded(
			bus(),
			{ ref: "core.nix#1", what: "x", wrong: "None." },
			noon,
		);

		expect(said).toMatchObject({ wrong: "none" });
	});

	it("is left out where none was said, and is no landing as anything but words", () => {
		const said = sayLanded(bus(), { ref: "core.nix#1", what: "x" }, noon);

		expect(said).not.toHaveProperty("wrong");
		expect(isLanding({ ...said, wrong: 7 }), "a number for its wrong").toBe(
			false,
		);
		expect(isLanding({ ...said, wrong: "no node ran it" }), "words").toBe(true);
	});
});

describe("a landing nobody who merged it said", () => {
	it("is carried as untold, and only as that", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		const said = sayLanded(
			events,
			{ ref: "core.nix#1", what: "x", untold: true },
			noon,
		);

		expect(heard).toEqual([expect.objectContaining({ untold: true })]);
		expect(isLanding({ ...said, untold: "yes" }), "a word for untold").toBe(
			false,
		);
	});

	it("is left out of a landing its merger said", () => {
		const said = sayLanded(bus(), { ref: "core.nix#1", what: "x" }, noon);

		expect(said).not.toHaveProperty("untold");
	});

	it("says it was by the tool's fault only where it is untold", () => {
		const merge = { ref: "core.nix#1", what: "x", byFault: true } as const;

		const untold = sayLanded(bus(), { ...merge, untold: true }, noon);
		const told = sayLanded(bus(), merge, noon);

		expect(untold).toMatchObject({ untold: true, byFault: true });
		expect(isLanding(untold), "a landing still").toBe(true);
		expect(told).not.toHaveProperty("byFault");
		expect(isLanding({ ...untold, byFault: "yes" }), "a word for it").toBe(
			false,
		);
	});

	// A keeper's loop merged it and found no line of its writer's: the
	// road's silence, counted apart from a session's.
	it("says a loop merged it only where it is untold", () => {
		const merge = { ref: "core.nix#1", what: "x", byLoop: true } as const;

		const untold = sayLanded(bus(), { ...merge, untold: true }, noon);

		expect(untold).toMatchObject({ untold: true, byLoop: true });
		expect(isLanding(untold), "a landing still").toBe(true);
		expect(sayLanded(bus(), merge, noon)).not.toHaveProperty("byLoop");
		expect(isLanding({ ...untold, byLoop: 1 }), "a number for it").toBe(false);
	});
});

// Joel, 15 December, of the page that says only what waits on him
// rings: "let's build it and iterate as we go along". The page: "A
// session says which kind each of its things is, and your laptop
// works out the kind of everything else."
describe("a landing's kind of notice", () => {
	it("is carried as noticeKind when its session says one", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{
				ref: "core.nix#12316",
				what: "Raise no want for a closing question",
				person: "A reply that only ends on a question no longer rings.",
				noticeKind: "important",
			},
			noon,
		);

		expect(heard).toEqual([
			expect.objectContaining({
				ref: "core.nix#12316",
				noticeKind: "important",
			}),
		]);
	});

	// Unmarked writes nothing, so its reader works one out by what the
	// thing is, and a landing kept before landings said one reads the
	// same as one said today.
	it("is left out when its session says none", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(events, { ref: "core.nix#1", what: "Tidy a test" }, noon);

		expect(heard).toHaveLength(1);
		expect(heard[0]).not.toHaveProperty("noticeKind");
	});

	// A landing is a fact and its mark is not: a record a later harness
	// wrote with a kind this one doesn't know is still something that
	// landed, and would otherwise fall out of every count of them.
	it("is still a landing with a kind this version doesn't know, heard as unmarked", () => {
		const said = { at: new Date(noon).toISOString(), ref: "a#1", what: "x" };
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		for (const noticeKind of SAID_NOTICE_KINDS)
			expect(isLanding({ ...said, noticeKind }), noticeKind).toBe(true);
		expect(isLanding(said), "unmarked").toBe(true);
		expect(isLanding({ ...said, noticeKind: "urgent" }), "urgent").toBe(true);

		events.emit(SESSION_LANDED, { ...said, noticeKind: "urgent" });
		events.emit(SESSION_LANDED, { ...said, noticeKind: "needs" });
		events.emit(SESSION_LANDED, { ...said, noticeKind: "interest" });

		expect(heard).toEqual([said, said, { ...said, noticeKind: "interest" }]);
	});
});
