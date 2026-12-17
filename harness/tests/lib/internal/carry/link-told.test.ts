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
import { ownRepositoryHomes } from "../../../../lib/internal/fence/fence-home.ts";

const TOLD = { link: ["shoal", "deep", "trees"] };

describe("the folders under home that checkouts lie in", () => {
	it("are the package's own and the one a told path opens with", () => {
		expect(checkoutRoots(TOLD)).toEqual(["src", "shoal"]);
	});

	it("are the package's own alone where a place tells no path", () => {
		expect(checkoutRoots({})).toEqual(["src"]);
	});

	// The suite's own layout tells wharf/trees, which no place has, so
	// a default that read anything but the machine's layout would name
	// another folder here.
	it("are read from the machine's own layout where none is handed in", () => {
		expect(roomTreesLink()).toEqual(["wharf", "trees"]);
		expect(checkoutRoots()).toEqual(["src", "wharf"]);
		expect(roomSharesPlace("~/wharf/trees/app"), "shared").toBe(true);
		expect(toThePerson("it holds ~/src/app")).toContain(
			"or one at ~/wharf/trees by its name or as its src",
		);
	});
});

describe("the folders a fence keeps for their repositories", () => {
	const kept = (layout: { link?: readonly string[] }) =>
		ownRepositoryHomes(layout)
			.filter((home) => home.kept)
			.map((home) => home.where);

	// A carry lays a tree, and git runs in it outside every fence, so
	// each folder it may lay one in is one a fence keeps.
	it.each([
		["a told path", TOLD],
		["no path told", {}],
	])(
		"are each folder a carry lays a checkout's tree in, with %s",
		(_, layout) => {
			expect(kept(layout)).toEqual(checkoutRoots(layout));
		},
	);

	it("are the package's own and the one a told path opens with, a level deep", () => {
		expect(ownRepositoryHomes(TOLD)).toContainEqual({
			where: "shoal",
			depth: 1,
			kept: true,
		});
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
