/**
 * The path from a home to a room's shared trees, as a place's config
 * tells it: which folders under home checkouts lie in, which places a
 * room's shared trees take by name, and what a refusal tells the
 * person, each with a path told and with none.
 */

import { describe, expect, it } from "vitest";
import {
	checkoutRoots,
	roomSharesPlace,
	roomTreesLink,
} from "../../../../lib/internal/carry/arrival-place.ts";
import { toThePerson } from "../../../../lib/internal/carry/room-takes.ts";

const TOLD = { link: ["shoal", "deep", "trees"] };

describe("the folders under home that checkouts lie in", () => {
	it("are the package's own and the one a told path opens with", () => {
		expect(checkoutRoots(TOLD)).toEqual(["src", "shoal"]);
	});

	it("are the package's own alone where a place tells no path", () => {
		expect(checkoutRoots({})).toEqual(["src"]);
	});

	it("are read from the machine's own layout where none is handed in", () => {
		const [through] = roomTreesLink() ?? [];
		expect(checkoutRoots()).toEqual(["src", through]);
	});
});

describe("a place a room's shared trees take by a told path", () => {
	it.each(["~/shoal/deep/trees/app", "~/shoal/deep/trees/app/src"])(
		"is %s",
		(named) => {
			expect(roomSharesPlace(named, TOLD), named).toBe(true);
		},
	);

	it.each([
		"~/shoal/trees/app",
		"~/shoal/deep/trees",
		"~/shoal/deep/trees/.app",
		"~/shoal/deep/trees/app/lib",
		"/shoal/deep/trees/app",
	])("is not %s", (named) => {
		expect(roomSharesPlace(named, TOLD), named).toBe(false);
	});

	it("is none where a place tells no path", () => {
		expect(roomSharesPlace("~/shoal/deep/trees/app", {}), "untold").toBe(false);
	});
});

describe("a refusal said to the person, by the path a place tells", () => {
	it("names the told path as the one other place a room takes a tree", () => {
		expect(toThePerson("it holds ~/src/app", TOLD)).toContain(
			"A room takes only a tree the work tool cut, or one at ~/shoal/deep/trees by its name or as its src. Move its work",
		);
	});

	it("names the work tool's trees alone where a place tells no path", () => {
		expect(toThePerson("it holds ~/src/app", {})).toContain(
			"A room takes only a tree the work tool cut. Move its work",
		);
	});
});
