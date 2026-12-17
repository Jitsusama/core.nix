/**
 * The folders under a home a fence keeps for their repositories, by
 * the layout the home's own config tells: the one its path to the
 * trees opens with, and always the one the layout a silent config
 * falls to has, so a config that leaves the path out takes no hold
 * off.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	homesKeptFor,
	keptHomesSaid,
} from "../../../../lib/internal/fence/fence-home.ts";
import { ownConfigPath } from "../../../../lib/internal/workplace/own-config.ts";

const made: string[] = [];

afterEach(() => {
	for (const folder of made.splice(0)) {
		rmSync(folder, { recursive: true, force: true });
	}
});

/** A home folder whose own config tells `room`, or tells nothing. */
function homeTelling(room?: object): string {
	const home = mkdtempSync(join(tmpdir(), "kept-homes-"));
	made.push(home);
	if (room !== undefined) {
		const config = ownConfigPath(home);
		mkdirSync(dirname(config), { recursive: true });
		writeFileSync(
			config,
			JSON.stringify({ version: 1, sections: { workplace: { room } } }),
		);
	}
	return home;
}

const kept = (home: string) =>
	homesKeptFor(home)
		.filter((one) => one.kept)
		.map((one) => one.where);

const ROOM = { root: "/atoll", store: "reef.git" };

describe("the folders a fence keeps under a home for their repositories", () => {
	// The suite's own layout stands where the one held before a config
	// could tell stood, and its path opens with wharf.
	it("are src and the folder the layout held before has, where a config tells nothing", () => {
		expect(kept(homeTelling())).toEqual(["src", "wharf"]);
	});

	it("are the folder a told path opens with as well, each once", () => {
		expect(kept(homeTelling({ ...ROOM, link: "shoal/trees" }))).toEqual([
			"src",
			"shoal",
			"wharf",
		]);
		expect(kept(homeTelling({ ...ROOM, link: "wharf/deep/trees" }))).toEqual([
			"src",
			"wharf",
		]);
	});

	it("still hold the folder the layout held before has where a told layout leaves the path out", () => {
		const home = homeTelling(ROOM);
		expect(kept(home)).toEqual(["src", "wharf"]);
		expect(keptHomesSaid(home)).toBe("~/src and ~/wharf");
	});
});
