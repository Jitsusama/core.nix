/**
 * A look show_person refuses says, as its last words, the call that
 * takes it: the tool by its name and the part to change, so a session
 * refused is never left to guess what to send next.
 */

import { describe, expect, it } from "vitest";
import { LOOK_KINDS, refusalOf } from "../../../../lib/mesh/looks/looks.ts";
import { targetCall } from "../../../../lib/mesh/looks/target.ts";

/** A look said in the second form, which show_person takes whole. */
const bar = {
	kind: "pr" as const,
	target: "https://github.com/Jitsusama/agentic-harness.pi/pull/1378",
	title: "The status bar at narrow widths",
	why: "",
	ask: "",
	happened: "The status bar now keeps the model and the cost at narrow widths",
	matters: "At 76 columns it showed only the folder.",
	act: "Try the Bar",
	choices: ["Keep It", "Roll It Back"],
	follows: ["It stays as it is.", "I put the old bar back tonight."],
};

/** What every such refusal's last sentence opens with. */
const AGAIN = "Call show_person again with";

/** What a call says a sentence is held to. */
const ONE_SENTENCE =
	"one sentence, which has no . ! or ? before a space or a line break";

/** Where a call says what a happened can't hold goes, and its bound. */
const THE_REST =
	"the rest moved to matters, which runs to at most 200 characters";

/** What a look that names the agents' own talk is told of writing. */
const PLAIN =
	"Write it for the person, in plain words that say what it means for him.";

/** A part of a look that names the agents' own talk, and what it names. */
const TALK = [
	[{ happened: "WCJQSG said the bar is ready" }, "a session's address"],
	[{ matters: "See `git log` for what moved." }, "code"],
	[{ act: "Ask WCJQSG" }, "a session's address"],
	[
		{ follows: ["It stays.", "QEST-20261025-123456 takes it."] },
		"a hypha's or document's id",
	],
	[{ title: "What [0123abcd] asked for" }, "a mesh message's id"],
] as const;

describe("a look refused for a part it lacks", () => {
	it.each([
		[
			"title",
			{ title: " " },
			`A look needs what it is, in a few words. ${AGAIN} title set to those words.`,
		],
		[
			"happened",
			{ happened: " " },
			`A look needs what happened, in a sentence written for him. ${AGAIN} happened set to that sentence.`,
		],
		[
			"matters",
			{ matters: "" },
			`A look needs why what happened matters to him. ${AGAIN} matters set to what it changes for him.`,
		],
		[
			"act",
			{ act: "" },
			`A look needs its act: the words on what he presses, such as Review It. ${AGAIN} act set to those words, or to Just See where it asks nothing back.`,
		],
	])("says the call that gives its %s", (_part, lacking, refusal) => {
		expect(refusalOf({ ...bar, ...lacking })).toBe(refusal);
	});
});

describe("a look refused for how a part is written", () => {
	it.each([
		[
			"a happened past one sentence",
			{ happened: "Done. It works." },
			`A look's happened is one plain sentence, since its why reads it beside what matters. ${AGAIN} happened as ${ONE_SENTENCE}, and ${THE_REST}.`,
		],
		[
			"an act past its words",
			{ act: "Try the Bar Right Now" },
			`A look's act is a button: at most 4 words in Title Case, such as Review It. ${AGAIN} act so written.`,
		],
		[
			"an act not in Title Case",
			{ act: "try it" },
			`A look's act is a button: at most 4 words in Title Case, such as Review It. ${AGAIN} act so written.`,
		],
		[
			"a choice not in Title Case",
			{ choices: ["Keep it", "Roll It Back"] },
			`A look's choices are labels in Title Case, such as Keep It or Roll It Back. ${AGAIN} choices so written.`,
		],
		[
			"fewer follows than choices",
			{ follows: ["It stays as it is."] },
			`A look says what follows each choice: 2 choices, 1 follows. ${AGAIN} as many follows as choices, each ${ONE_SENTENCE}, in the order of choices.`,
		],
		[
			"a follows past one sentence",
			{ follows: ["It stays. Nothing more.", "Back tonight."] },
			`A look's follows say in one sentence what happens once he picks that choice. ${AGAIN} each of follows as ${ONE_SENTENCE}.`,
		],
		[
			"a follows left blank",
			{ follows: ["It stays.", " "] },
			`A look's follows say in one sentence what happens once he picks that choice. ${AGAIN} each of follows as ${ONE_SENTENCE}.`,
		],
		// The count is read before the most a look offers, so its call says
		// the cut: follows written for five would be refused next.
		[
			"fewer follows than choices, of more choices than it offers",
			{
				choices: ["Keep It", "Roll It Back", "Ask Later", "Drop It", "Wait"],
				follows: ["It stays.", "It goes.", "I ask.", "It ends."],
			},
			`A look says what follows each choice: 5 choices, 4 follows. ${AGAIN} choices cut to at most 4, and for each a follows of ${ONE_SENTENCE}, in the order of choices.`,
		],
		[
			"more choices than it offers",
			{
				choices: ["Keep It", "Roll It Back", "Ask Later", "Drop It", "Wait"],
				follows: ["It stays.", "It goes.", "I ask.", "It ends.", "It waits."],
			},
			`A look offers at most 4 choices. ${AGAIN} choices cut to at most 4, and follows to match.`,
		],
		[
			"a choice left blank",
			{ choices: ["Keep It", " "] },
			`A look's choice needs words. ${AGAIN} no empty label among choices, and follows to match.`,
		],
		[
			"two choices alike",
			{ choices: ["Keep It", "Keep It"] },
			`A look's choices each say something different. ${AGAIN} no two of choices alike, and follows to match.`,
		],
		[
			"a choice past its words",
			{ choices: ["Keep It as It Is Now", "Roll It Back"] },
			`A look's choice is a label, at most 4 words. ${AGAIN} each of choices cut to at most 4 words.`,
		],
	])("says the call that mends %s", (_what, part, refusal) => {
		expect(refusalOf({ ...bar, ...part })).toBe(refusal);
	});

	it.each([
		["happened", { happened: "The plan in ~/notes/plan.md is ready" }],
		["matters", { matters: "The design is in ~/src/core.nix/design.md." }],
		[
			"follows",
			{ follows: ["It stays.", "Read /home/someone/plan.md first."] },
		],
		// Every part that holds one, each named once: a look told of the
		// first alone would meet the same rule again for the next.
		[
			"happened and matters",
			{
				happened: "The plan in ~/notes/plan.md is ready",
				matters: "The design is in ~/src/core.nix/design.md.",
			},
		],
		[
			"matters and follows",
			{
				matters: "The design is in ~/src/core.nix/design.md.",
				follows: ["Read ~/notes/a.md first.", "Read ~/notes/b.md first."],
			},
		],
		[
			"happened, matters and follows",
			{
				happened: "The plan in ~/notes/plan.md is ready",
				matters: "The design is in ~/src/core.nix/design.md.",
				follows: ["Read ~/notes/a.md first.", "It stays."],
			},
		],
	])("says which part names a path: %s", (named, part) => {
		expect(refusalOf({ ...bar, ...part })).toBe(
			`A look's words name no path: what opens is its target. ${AGAIN} ${named} written without a path.`,
		);
	});

	// What a call says is sent, and the look is then taken, where a
	// mend short of what it says is refused again: each clause a call
	// holds is there for a rule the look would meet next without it.
	it.each([
		[
			"a blank choice dropped, its follows with it",
			{ choices: ["Keep It", " "] },
			{ choices: ["Keep It"] },
			{ choices: ["Keep It"], follows: ["It stays as it is."] },
		],
		[
			"a choice said twice dropped, its follows with it",
			{ choices: ["Keep It", "Keep It"] },
			{ choices: ["Keep It"] },
			{ choices: ["Keep It"], follows: ["It stays as it is."] },
		],
		[
			"five choices cut to four, a follows for each",
			{
				choices: ["Keep It", "Roll It Back", "Ask Later", "Drop It", "Wait"],
				follows: ["It stays.", "It goes.", "I ask.", "It ends."],
			},
			{
				choices: ["Keep It", "Roll It Back", "Ask Later", "Drop It", "Wait"],
				follows: ["It stays.", "It goes.", "I ask.", "It ends.", "It waits."],
			},
			{
				choices: ["Keep It", "Roll It Back", "Ask Later", "Drop It"],
				follows: ["It stays.", "It goes.", "I ask.", "It ends."],
			},
		],
		[
			"a follows added with no stop before a space",
			{ follows: ["It stays as it is."] },
			{ follows: ["It stays as it is.", "It is back by 9 a.m. tomorrow."] },
			{ follows: ["It stays as it is.", "It is back tomorrow morning."] },
		],
		[
			"a happened with no stop before a space",
			{ happened: "The 9 a.m. run now passes on every machine" },
			{ happened: "The run at 9 a.m. now passes on every machine" },
			{ happened: "The morning run now passes on every machine" },
		],
		[
			"the rest of a happened moved to a matters that still fits",
			{
				happened: "Done. It works on every machine now.",
				matters: `${"a".repeat(180)}.`,
			},
			{
				happened: "Done",
				matters: `${"a".repeat(180)}. It works on every machine now.`,
			},
			{
				happened: "Done",
				matters: `${"a".repeat(150)}. It works on every machine now.`,
			},
		],
		[
			"both parts written without a path",
			{
				happened: "The plan in ~/notes/plan.md is ready",
				matters: "The design is in ~/src/core.nix/design.md.",
			},
			{
				happened: "The plan is ready",
				matters: "The design is in ~/src/core.nix/design.md.",
			},
			{ happened: "The plan is ready", matters: "The design is written." },
		],
		[
			"a stake that is one sentence as the call reads one",
			{ choices: ["Tonight", "Not Yet"] },
			{
				choices: ["Tonight", "Not Yet"],
				stake: "It restarts at 9 a.m. tomorrow.",
			},
			{
				choices: ["Tonight", "Not Yet"],
				stake: "Every window closes at 9 tomorrow",
			},
		],
		[
			"both parts written without a session's address",
			{ matters: "WCJQSG wants it read.", act: "Ask WCJQSG" },
			{ matters: "He wants it read.", act: "Ask WCJQSG" },
			{ matters: "He wants it read.", act: "Ask Him" },
		],
	])(
		"takes the look sent as its call says: %s",
		(_what, refused, short, mended) => {
			expect(refusalOf({ ...bar, ...refused }), "refused first").toContain(
				AGAIN,
			);
			expect(
				refusalOf({ ...bar, ...short }),
				"a mend short of the call is refused again",
			).toContain(AGAIN);
			expect(refusalOf({ ...bar, ...mended })).toBeUndefined();
		},
	);

	// The words say what the test reads, so neither drifts from the
	// other: a stop inside a word is no end, and one before a line is.
	it("reads a sentence as its call says one is read", () => {
		const taken = "Version 1.2 of the 9.30 run now passes";
		const split = "The run now passes.\nIt is merged";

		expect(refusalOf({ ...bar, happened: taken })).toBeUndefined();
		expect(refusalOf({ ...bar, happened: split })).toContain(ONE_SENTENCE);
	});
});

describe("a look refused for running long", () => {
	it("says the call that takes what happened", () => {
		expect(refusalOf({ ...bar, happened: `${"a".repeat(120)}.` })).toBe(
			`A look's happened is at most 100 characters; it is 121. ${AGAIN} happened as ${ONE_SENTENCE}, in at most 100 characters, and ${THE_REST}.`,
		);
	});

	it("says the call that takes why it matters", () => {
		expect(refusalOf({ ...bar, matters: `${"a".repeat(200)}.` })).toBe(
			`A look's matters is at most 200 characters; it is 201. ${AGAIN} matters cut to at most 200 characters.`,
		);
	});
});

describe("a look refused for naming what the person can't place", () => {
	it.each(TALK)("says the part to write again: %j", (part, what) => {
		const [named] = Object.keys(part);

		expect(refusalOf({ ...bar, ...part })).toBe(
			`A look names ${what}, which the person can't place. ${PLAIN} ${AGAIN} ${named} written without it.`,
		);
	});

	// show_person takes no why or ask, so no call of it would write one
	// again: a look in its first form is said by no session through it.
	it.each([
		["why", { why: "WCJQSG wants it read." }],
		["ask", { ask: "Ask WCJQSG, or just see." }],
	])(
		"names no call for a part show_person doesn't take: %s",
		(_named, part) => {
			expect(
				refusalOf({
					kind: "pr",
					target: bar.target,
					title: bar.title,
					why: "Yours to read.",
					ask: "Nothing, just to see.",
					...part,
				}),
			).toBe(
				`A look names a session's address, which the person can't place. ${PLAIN}`,
			);
		},
	);

	// Every part that names it, each once: a look told of the first
	// alone would meet the same rule again for the next.
	it("says every part that names the same talk", () => {
		expect(
			refusalOf({
				...bar,
				matters: "WCJQSG wants it read.",
				act: "Ask WCJQSG",
				follows: ["WCJQSG is told.", "WCJQSG puts it back."],
			}),
		).toBe(
			`A look names a session's address, which the person can't place. ${PLAIN} ${AGAIN} matters, act and follows written without it.`,
		);
	});

	// The kinds of talk are read in one order, and a refusal says one
	// kind: of two parts that each name another, the one read first.
	it("says one part where two name talk of two kinds, by the kind read first", () => {
		expect(
			refusalOf({
				...bar,
				happened: "See `git log` for what moved",
				matters: "WCJQSG wants it read.",
			}),
		).toBe(
			`A look names a session's address, which the person can't place. ${PLAIN} ${AGAIN} matters written without it.`,
		);
	});

	it("says so of a choice", () => {
		expect(refusalOf({ ...bar, choices: ["Ask WCJQSG", "Drop It"] })).toBe(
			`A look's choice names a session's address, which the person can't place. ${AGAIN} choices written without it.`,
		);
	});
});

/** What a look whose choices only ask his go is told. */
const GO = `A look whose every choice says only when or whether to begin asks his go for work he asked for, which needs none (Joel, 13 December 2026: "you don't need my go for shit on the move"). Unless he would notice it or it can't be undone, decide it, do it, and say what you decided. ${AGAIN} stake as ${ONE_SENTENCE}, of what he would notice or what can't be undone, fitting with matters in 200 characters, or with choices that each name what it does, such as Keep It and Roll It Back.`;

/** As many follows as `choices`, each a sentence. */
const followsFor = (choices: readonly string[]) =>
	choices.map(() => "It is done so.");

/** What a look whose stake is no sentence of its own is told. */
const STAKE = `A look's stake is one sentence of what he would notice or what can't be undone. ${AGAIN} stake as ${ONE_SENTENCE}, of at least 4 words.`;

describe("a look refused for asking a go on work he asked for", () => {
	it.each([
		[["Tonight", "Sunday Afternoon", "Not Yet"]],
		[["Go Ahead", "Hold Off"]],
		[["Yes", "No"]],
		[["Start It Now"]],
		[["Do It Tomorrow Morning", "Wait"]],
		[["9 PM", "Sunday at 3 PM", "Not Yet"]],
		[["In 2 Weeks", "Wait Until Monday"]],
		[["Don't Start", "Let's Go"]],
	])("refuses picks that only say when or whether to begin: %j", (choices) => {
		expect(refusalOf({ ...bar, choices, follows: followsFor(choices) })).toBe(
			GO,
		);
	});

	it.each([
		[
			"its stake said",
			{
				choices: ["Tonight", "Not Yet"],
				stake: "Every window on your laptop closes as it restarts.",
			},
		],
		["choices that each name what it does", {}],
		[
			"one choice among them that names what it does",
			{
				choices: ["Go Ahead", "Roll It Back"],
			},
		],
		["no choices", { choices: [], follows: [] }],
		[
			"choices that count, which hold no word at all",
			{ choices: ["2", "4", "8"], follows: ["Two.", "Four.", "Eight."] },
		],
		["a switch's two ways", { choices: ["On", "Off"] }],
		["an order, which is no time", { choices: ["First", "Next"] }],
	])("takes a look with %s", (_with, part) => {
		expect(refusalOf({ ...bar, ...part })).toBeUndefined();
	});

	// The ask tool parks a question as a look in the first form, by its
	// own options (ask-workflow/parking.ts): Yes and No there are the
	// answer he was asked for, and refused it would lose its choices.
	it("leaves a look in the first form alone", () => {
		const { kind, target, title } = bar;
		const parked = { kind, target, title, why: "A question waits." };

		expect(
			refusalOf({ ...parked, ask: "Answer it.", choices: ["Yes", "No"] }),
		).toBeUndefined();
	});

	it.each([
		["a stake past one sentence", { stake: "It restarts. Twice." }, STAKE],
		[
			"a stake that says nothing",
			{ choices: ["Tonight", "Not Yet"], stake: "None." },
			STAKE,
		],
		[
			"a stake that runs it past its two lines",
			{ matters: `${"a".repeat(149)}.`, stake: `${"b".repeat(54)} c d e` },
			`A look's matters with its stake is at most 200 characters; it is 212. ${AGAIN} matters with its stake cut to at most 200 characters.`,
		],
		[
			"a stake that names what he can't place",
			{ stake: "WCJQSG restarts it tonight" },
			`A look names a session's address, which the person can't place. ${PLAIN} ${AGAIN} stake written without it.`,
		],
	])("says the call that mends %s", (_what, part, refusal) => {
		expect(refusalOf({ ...bar, ...part })).toBe(refusal);
	});
});

describe("a look refused for what it opens", () => {
	it.each([
		["pr", "the pull request's URL, beginning https://"],
		[
			"page",
			"the page's URL, beginning https://, or a mycelium: link to a place the launcher opens",
		],
		["file", "the file's absolute path, beginning with a slash"],
		[
			"diff",
			"the diff's URL, beginning https://, or its file's absolute path, beginning with a slash",
		],
		[
			"terminal",
			"the session's id, or this session's own mesh address for its own terminal",
		],
	] as const)("says what a %s's target is where it has none", (kind, is) => {
		expect(refusalOf({ ...bar, kind, target: " " })).toBe(
			`A look needs what it opens. ${AGAIN} target set to ${is}.`,
		);
	});

	it.each(LOOK_KINDS)(
		"says what a %s's target is, by its own words",
		(kind) => {
			expect(
				targetCall(kind),
				"no kind falls to the words for an unknown one",
			).not.toBe(targetCall("sketch"));
		},
	);

	it.each(["constructor", "__proto__", "toString"])(
		"reads no word every object carries as a kind: %s",
		(word) => {
			expect(targetCall(word)).toBe(targetCall("sketch"));
		},
	);

	it("says the call that opens a pull request", () => {
		expect(
			refusalOf({ ...bar, target: "Jitsusama/agentic-harness.pi#1070" }),
		).toBe(
			`A pull request opens by its URL. ${AGAIN} target set to the pull request's URL, beginning https://.`,
		);
	});

	it("says the call that opens a page", () => {
		expect(
			refusalOf({ ...bar, kind: "page", target: "example.com/tour" }),
		).toBe(
			`A page opens by its URL. ${AGAIN} target set to the page's URL, beginning https://, or a mycelium: link to a place the launcher opens.`,
		);
	});

	it("takes a page that is a place of the launcher, by its link", () => {
		expect(
			refusalOf({ ...bar, kind: "page", target: "mycelium:footprint/node" }),
		).toBeUndefined();
	});

	it("says the places that open to a link that names none of them", () => {
		expect(
			refusalOf({ ...bar, kind: "page", target: "mycelium:cell/TIDE01/go" }),
		).toBe(
			`A mycelium: link opens as a page only where it names a place the launcher opens: mycelium: alone, mycelium:health, mycelium:footprint, mycelium:footprint/node, mycelium:cell/ADDRESS/page, mycelium:quest/ID or mycelium:budget/NAME. ${AGAIN} target set to the page's URL, beginning https://, or a mycelium: link to a place the launcher opens.`,
		);
	});

	it("says the call that opens a file", () => {
		expect(refusalOf({ ...bar, kind: "file", target: "notes/plan.md" })).toBe(
			`A file opens by its absolute path. ${AGAIN} target set to the file's absolute path, beginning with a slash.`,
		);
	});
});
