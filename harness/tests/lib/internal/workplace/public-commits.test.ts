/**
 * What a machine refuses in a commit bound for a public remote is told
 * by its config, since the package holds no place's names. A machine
 * told none has no list; one whose config tried to tell one and can't
 * be read says how, in fixed words, and never reads as one that told a
 * list.
 */

import { rmSync } from "node:fs";
import { homedir } from "node:os";
import { describe, expect, it } from "vitest";
import { processGlobal } from "../../../../lib/internal/process/process-global.ts";
import {
	PUBLIC_COMMITS_HELD,
	toldPublicCommits,
	whyNoPublicCommits,
} from "../../../../lib/internal/workplace/public-commits.ts";
import {
	homeTelling,
	MADE_UP_LIST,
	settledList,
	settledSection,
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
	});

	it("is none for the suite's own home folder, which its setup names in the slot the reader reads", () => {
		const slot = processGlobal(
			PUBLIC_COMMITS_HELD,
			(): { home?: string } => ({}),
		);
		expect(slot.home, "the setup names the suite's home folder").toBe(
			homedir(),
		);

		const home = homeTelling();
		slot.home = home;
		try {
			expect(toldPublicCommits(home)).toEqual({});
		} finally {
			slot.home = homedir();
			rmSync(home, { recursive: true, force: true });
		}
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
