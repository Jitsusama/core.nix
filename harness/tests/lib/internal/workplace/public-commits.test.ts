/**
 * What a machine refuses in a commit bound for a public remote is told
 * by its config, since the package holds no place's names. A machine
 * told none has no list; one whose config tried to tell one and can't
 * be read says how, in fixed words, and never reads as one that told a
 * list.
 */

import { rmSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
	toldPublicCommits,
	whyNoPublicCommits,
} from "../../../../lib/internal/workplace/public-commits.ts";
import {
	homeTelling,
	MADE_UP_LIST,
	settledList,
	settledSection,
	WEIGHED_LIST,
} from "./made-up-list.ts";

const RULE = { rule: "inner-host", text: "tideline" };
const REMOTES = ["quay.example/tideline/"];

describe("the list a machine's config tells for commits bound for a public remote", () => {
	it("is its remotes as written and its rules compiled, a rule's case told only where it says", () => {
		const { value } = settledList(MADE_UP_LIST);

		expect(value?.remotes).toEqual(MADE_UP_LIST.remotes);
		expect(value?.refuse.map((rule) => rule.rule)).toEqual([
			"inner-host",
			"build-file",
			"archive",
		]);
		expect(value?.refuse[0]?.text?.flags).toBe("i");
		expect(value?.refuse[0]?.path).toBeUndefined();
		expect(value?.refuse[1]?.path?.flags).toBe("");
		expect("deploy/wharf.yml").toMatch(value?.refuse[1]?.path ?? "");
		expect("deploy/Wharf.yml").not.toMatch(value?.refuse[1]?.path ?? "");
	});

	it("holds no weighed rule where the config tells none", () => {
		expect(settledList(MADE_UP_LIST).value?.weighed).toEqual([]);
	});

	it("holds its weighed rules beside the others: a pattern run for its every match, a floor, and what passes, in the rule's case", () => {
		const { value } = settledList(WEIGHED_LIST);

		expect(value?.refuse).toHaveLength(3);
		expect(value?.weighed.map((rule) => rule.rule)).toEqual(["keyed-value"]);
		expect(value?.weighed[0]?.text.flags).toBe("gi");
		expect(value?.weighed[0]?.entropy).toBe(3.5);
		expect(value?.weighed[0]?.unless?.flags).toBe("i");
	});

	it("holds a weighed rule that lets nothing pass and tells no case", () => {
		const weighed = [{ rule: "keyed", text: "key=(\\w+)", entropy: 8 }];

		const { value } = settledList({ ...MADE_UP_LIST, weighed });

		expect(value?.weighed[0]?.text.flags).toBe("g");
		expect(value?.weighed[0]?.unless).toBeUndefined();
		expect(value?.weighed[0]?.unlessHolds).toEqual([]);
	});

	it("holds the words a weighed rule lets a value pass by, in lower case", () => {
		const weighed = [
			{ ...WEIGHED_LIST.weighed[0], unlessHolds: ["Sample", "made-up"] },
		];

		const { value } = settledList({ ...MADE_UP_LIST, weighed });

		expect(value?.weighed[0]?.unlessHolds).toEqual(["sample", "made-up"]);
	});

	it("holds as many such words as a scan's own list runs to", () => {
		const unlessHolds = Array.from({ length: 4096 }, (_, at) => `word${at}`);
		const weighed = [{ ...WEIGHED_LIST.weighed[0], unlessHolds }];

		const { value } = settledList({ ...MADE_UP_LIST, weighed });

		expect(value?.weighed[0]?.unlessHolds).toHaveLength(4096);
	});

	// A harness from before the weighed list reads a rule's pattern
	// alone, so a weighed rule among `refuse` would refuse there every
	// line its pattern takes: the two are told apart by their list.
	it("is unread where a weighed rule isn't in the shape read", () => {
		const rule = WEIGHED_LIST.weighed[0];
		for (const weighed of [
			"all",
			{},
			["keyed-value"],
			[{ ...rule, rule: "inner-host" }],
			[rule, rule],
			[{ ...rule, rule: "Keyed Value" }],
			[{ ...rule, text: undefined }],
			[{ ...rule, text: "token\\s*=\\s*\\w{10,}" }],
			[{ ...rule, text: "token=(?:\\w{10,})" }],
			[{ ...rule, text: "(" }],
			[{ ...rule, text: `(${"t".repeat(500)})` }],
			[{ ...rule, entropy: undefined }],
			[{ ...rule, entropy: "3.5" }],
			[{ ...rule, entropy: 0 }],
			[{ ...rule, entropy: -1 }],
			[{ ...rule, entropy: 8.1 }],
			[{ ...rule, entropy: Number.NaN }],
			[{ ...rule, Entropy: 3.5 }],
			[{ ...rule, unless: "" }],
			[{ ...rule, unless: "(" }],
			[{ ...rule, unless: 7 }],
			[{ ...rule, unless: "u".repeat(501) }],
			[{ ...rule, anyCase: "yes" }],
			[{ ...rule, path: "\\.pem$" }],
			[{ ...rule, unlessHolds: "sample" }],
			[{ ...rule, unlessHolds: [7] }],
			[{ ...rule, unlessHolds: [""] }],
			// So short a word is in nearly every value, and would let all pass.
			[{ ...rule, unlessHolds: ["ab"] }],
			[{ ...rule, unlessHolds: ["w".repeat(65)] }],
			[{ ...rule, unlessHolds: Array(4097).fill("sample") }],
			[{ ...rule, unless_holds: ["sample"] }],
			Array.from({ length: 65 }, (_, at) => ({ ...rule, rule: `r${at}` })),
		]) {
			const list = { ...MADE_UP_LIST, weighed };
			expect(settledList(list), JSON.stringify(weighed)).toEqual({
				unread: "shape",
			});
		}
		// A rule of `refuse` that names a floor or what passes was meant
		// to weigh: read as a pattern alone it would refuse every line.
		for (const more of [
			{ entropy: 3.5 },
			{ unless: "^a+$" },
			{ unlessHolds: ["sample"] },
			{ Entropy: 3.5 },
			{ unless_holds: ["sample"] },
		]) {
			const refuse = [{ rule: "keyed", text: "key=(\\w+)", ...more }];
			expect(settledList({ ...MADE_UP_LIST, refuse }), "refuse").toEqual({
				unread: "shape",
			});
		}
		for (const key of ["Weighed", "weigh_ed"]) {
			const list = { ...MADE_UP_LIST, [key]: WEIGHED_LIST.weighed };
			expect(settledList(list), key).toEqual({ unread: "shape" });
		}
	});

	it("is none where the config tells none", () => {
		expect(settledList(undefined)).toEqual({});
	});

	it("is unread where it isn't in the shape read", () => {
		for (const list of [
			"all",
			[],
			{ remotes: REMOTES },
			{ refuse: [RULE] },
			{ remotes: REMOTES, refuse: [RULE], Remotes: [] },
			{ remotes: REMOTES, refused: [RULE] },
			{ remotes: "quay.example/tideline/", refuse: [RULE] },
			{ remotes: ["https://quay.example/tideline/"], refuse: [RULE] },
			{ remotes: ["git@quay.example:tideline/"], refuse: [RULE] },
			{ remotes: ["Quay.example/tideline/"], refuse: [RULE] },
			{ remotes: ["quay.example/"], refuse: [RULE] },
			{ remotes: ["quay.example"], refuse: [RULE] },
			{ remotes: Array(33).fill("quay.example/t/"), refuse: [RULE] },
			{ remotes: REMOTES, refuse: [RULE, RULE] },
			{ remotes: REMOTES, refuse: [{ rule: "inner-host" }] },
			{ remotes: REMOTES, refuse: [{ text: "tideline" }] },
			{ remotes: REMOTES, refuse: [{ rule: "Inner Host", text: "t" }] },
			{ remotes: REMOTES, refuse: [{ rule: "r", text: "(?i)tideline" }] },
			{ remotes: REMOTES, refuse: [{ rule: "r", text: "(" }] },
			{ remotes: REMOTES, refuse: [{ rule: "r", text: "" }] },
			{ remotes: REMOTES, refuse: [{ rule: "r", path: 7 }] },
			{ remotes: REMOTES, refuse: [{ rule: "r", text: "t", anycase: true }] },
			{ remotes: REMOTES, refuse: [{ rule: "r", text: "t", anyCase: "yes" }] },
			{ remotes: REMOTES, refuse: [{ rule: "r", text: "t".repeat(501) }] },
		]) {
			expect(settledList(list), JSON.stringify(list)).toEqual({
				unread: "shape",
			});
		}
	});

	it("is unread where its key is spelt another way", () => {
		for (const key of ["PublicCommits", "public-commits", "publicCommit"]) {
			expect(settledSection({ [key]: MADE_UP_LIST }), key).toEqual({
				unread: "shape",
			});
		}
	});

	it("says the shape it is read in where it was out of shape, and nothing of the config's text", () => {
		const why = whyNoPublicCommits("shape");

		expect(why).toContain("publicCommits, spelt so, is an object holding");
		expect(why).toContain("remotes");
		expect(why).toContain("refuse");
		expect(why).toContain("anyCase");
		expect(why).toContain("weighed");
		expect(why).toContain("entropy");
		expect(why).toContain("unless");
		expect(why).toContain("unlessHolds");
	});

	it("is none for the suite's own home folder, which its setup makes empty", () => {
		expect(toldPublicCommits()).toEqual({});
	});

	it("is read from the home folder's own config", () => {
		const home = homeTelling();
		try {
			expect(toldPublicCommits(home).value?.remotes).toEqual(
				MADE_UP_LIST.remotes,
			);
		} finally {
			rmSync(home, { recursive: true, force: true });
		}
	});
});
