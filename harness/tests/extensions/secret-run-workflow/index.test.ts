import { describe, expect, it } from "vitest";
import {
	answerText,
	homeAnswerText,
	noKept,
	ranHereText,
	strictRefusal,
	UNOPENED,
} from "../../../extensions/secret-run-workflow/index.ts";

describe("what the agent hears of an answer", () => {
	it("says a yes's exit and masked output", () => {
		const text = answerText({
			state: "ran",
			exit: 0,
			output: "SECRET 12",
			cut: true,
			why: "",
		});

		expect(text).toContain("exited 0");
		expect(text).toContain("SECRET 12");
		expect(text).toContain("cut at its cap");
	});

	it("says a run stopped at its limit", () => {
		expect(
			answerText({
				state: "ran",
				exit: null,
				why: "stopped at the time limit",
			}),
		).toContain("stopped at its time limit");
	});

	it("says a no, and not to ask again", () => {
		const text = answerText({ state: "refused", why: "refused by Joel" });

		expect(text).toBe(
			"Joel said no. Don't ask again for this; say in words what you need it for, or do the work another way.",
		);
	});

	// Until 12 December 2026 every refusal but one made on the way home
	// was told as "Joel said no (WHY)", so the daemon's own refusal of an
	// ask he never saw stopped work on a word he never gave.
	it.each([
		["an item the daemon doesn't list", "not listed"],
		["a manager that isn't running", "1Password isn't running"],
		["what is no ask", "not an ask: it names no item"],
	])("says the daemon's refusal of %s as one Joel never saw", (_what, why) => {
		const text = answerText({ state: "refused", why });

		expect(text).toBe(
			`The ask was refused before it reached Joel: ${why}. Joel saw nothing of it.`,
		);
	});

	it("says a refusal with no why as one Joel never saw, and that none was given", () => {
		const text = answerText({ state: "refused", why: "" });

		expect(text).toBe(
			"The ask was refused before it reached Joel, and what refused it said nothing of why. Joel saw nothing of it. Send as a finding to need (mesh_send to: need, about: secret asks) that a secret ask was refused with no reason given.",
		);
	});

	it("says a refusal at home before Joel saw a line as that, not as his no", () => {
		const text = answerText({
			state: "refused",
			why: "refused before it reached Joel: its command names gcloud, which changes a cloud",
		});

		expect(text).toBe(
			"The ask was refused before it reached Joel: its command names gcloud, which changes a cloud. Joel saw nothing of it.",
		);
	});

	it("says any other end and that nothing ran", () => {
		expect(
			answerText({ state: "expired", why: "nobody answered in 10 minutes" }),
		).toBe(
			"The ask ended expired: nobody answered in 10 minutes. Nothing ran.",
		);
	});

	it("says an ask home never filed as one Joel never saw", () => {
		expect(
			answerText({ state: "unasked", why: "the filing printed nothing" }),
		).toBe(
			"The ask never reached Joel: the filing printed nothing. Nothing ran.",
		);
	});

	it("doesn't say nothing ran of a stop, which can come after Joel's yes", () => {
		const text = answerText({
			state: "stopped",
			why: "stopped once Joel had said yes, with its command running; how that ended isn't known",
		});

		expect(text).toBe(
			"The ask ended stopped: stopped once Joel had said yes, with its command running; how that ended isn't known.",
		);
	});
});

// The person, 17 December 2026, of a cloud cell given less than one at
// home: a cloud machine's cell is given the same, so its command runs
// on its own machine, in its own tree.
describe("what the agent hears of a command run on its own machine", () => {
	it("says the yes, where it ran, its exit and its masked output", () => {
		expect(
			ranHereText({ exit: 0, output: "published [released value]", cut: true }),
		).toBe(
			"The person said yes and the command ran on this machine. It exited 0. Its output, with the value masked:\npublished [released value]\n(The output was cut at its cap.)",
		);
	});

	it("says a run stopped at its limit", () => {
		expect(ranHereText({ exit: null, output: "", cut: false })).toContain(
			"It was stopped at its time limit.",
		);
	});

	it("says a run stopped as its ask was taken back", () => {
		expect(
			ranHereText({ exit: null, output: "", cut: false, stopped: true }),
		).toContain("It was stopped as the ask was taken back.");
	});

	it("says a command that never started, and that the value went nowhere", () => {
		expect(
			ranHereText({
				exit: null,
				output: "",
				cut: false,
				refused: "PATH can't carry a value",
			}),
		).toBe(
			"The person said yes, and the command didn't start on this machine: PATH can't carry a value. Nothing ran, and the value was dropped.",
		);
	});

	it("says a sealed value that didn't open, in words that end on a way to take", () => {
		expect(UNOPENED).toMatch(/^The person said yes, /);
		expect(UNOPENED).toContain("Nothing ran");
		expect(UNOPENED).toMatch(/Ask again.*mesh_send to: need/);
	});
});

describe("what the agent hears from a home that doesn't yet take such an ask", () => {
	it.each([
		[
			"an older harness there",
			"refused before it reached Joel: the ask holds a field no ask has",
		],
		[
			"an older passwords daemon there",
			"not an ask: a tree named by an ask from another machine",
		],
	])("says so of %s, and a way to take", (_what, why) => {
		const text = homeAnswerText({ state: "refused", why });

		expect(text).toContain("saw nothing of it");
		expect(text).toMatch(
			/The person's own machine doesn't yet take an ask whose command runs on this machine.*say to the person in words what needs the secret\.$/,
		);
	});

	it("says any other end as an ask made anywhere says it", () => {
		const answer = { state: "refused", why: "refused by Joel" };

		expect(homeAnswerText(answer)).toBe(answerText(answer));
	});
});

describe("a session whose commands run strict", () => {
	it.each([
		["one in the strict sandbox", { kind: "strict" as const }],
		[
			"one asked strict whose commands run as they are",
			{ kind: "none" as const, asked: "strict" as const },
		],
		[
			"one asked strict on a machine that lays each command's own profile",
			{ kind: "seatbelt" as const, asked: "strict" as const },
		],
	])(
		"is refused, for %s, in words that end on a way to take",
		(_what, sandbox) => {
			const refused = strictRefusal(sandbox);

			expect(refused).toMatch(
				/^This machine runs this session's commands strict, /,
			);
			expect(refused).toContain("reads what strangers wrote");
			expect(refused).toMatch(/mesh_sprout\)\.$/);
		},
	);

	it("is refused where the machine runs none of its commands, saying why", () => {
		expect(
			strictRefusal({ kind: "refused", reason: "No fence can be laid." }),
		).toBe(
			"This machine runs none of this session's commands: No fence can be laid. So secret_run is refused, and the person is asked nothing. Say to the person in words what needs the secret.",
		);
	});

	it.each([
		["the agent fence", { kind: "fence" as const }],
		["no fence", { kind: "none" as const }],
		[
			"no fence, asked the agent fence",
			{ kind: "none" as const, asked: "fence" as const },
		],
		[
			"a profile of the agent fence",
			{ kind: "seatbelt" as const, asked: "fence" as const },
		],
	])("is not refused in %s", (_what, sandbox) => {
		expect(strictRefusal(sandbox)).toBeUndefined();
	});
});

describe("what a session holds for the hour", () => {
	const WHAT = '["op://Work/Registry/token",["true"]]';

	it("keeps Joel's own no to what was asked, from when it was answered", () => {
		expect(
			noKept({ state: "refused", why: "refused by Joel" }, WHAT, 1_000),
		).toEqual({ what: WHAT, at: 1_000 });
	});

	it.each([
		["the daemon's refusal, unseen by him", "refused", "not listed"],
		[
			"a refusal on the way to his machine",
			"refused",
			"refused before it reached Joel: nothing answers asks here",
		],
		["a refusal that says nothing of why", "refused", ""],
		["an ask that ran", "ran", ""],
		["an ask that ran out", "expired", "nobody answered in 10 minutes"],
	])("keeps nothing for %s", (_what, state, why) => {
		expect(noKept({ state, why }, WHAT, 1_000)).toBeUndefined();
	});
});
