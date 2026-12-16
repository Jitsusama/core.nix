/**
 * Where a machine works as its queue and guards ask it: read from the
 * config at each asking, nothing where the config tells none, and
 * nothing with one word to the person where it couldn't be read. A
 * reader beside the queue asks only for a command that may be a timed
 * run, and warns nobody.
 */

import { describe, expect, it } from "vitest";
import {
	timedProjectsFor,
	toldWorkplace,
} from "../../../../lib/internal/priority/told-workplace.ts";
import type { SettledWorkplace } from "../../../../lib/internal/workplace/workplace.ts";
import type { AsideContext } from "../../../../lib/ui/aside.ts";

/** A session that keeps what its person is warned of on its screen. */
function session(): AsideContext & { warned: string[] } {
	const warned: string[] = [];
	const ui = {
		notify: (said: string, level?: string) => {
			warned.push(`${level}: ${said}`);
		},
	} as AsideContext["ui"];
	return { warned, hasUI: true, ui };
}

/** A config that settles to each of `places` in turn, the last from then on. */
function config(...places: (SettledWorkplace | Error)[]) {
	const read = { times: 0 };
	const settle = async () => {
		const place = places[Math.min(read.times, places.length - 1)];
		read.times += 1;
		if (place instanceof Error) throw place;
		return place ?? {};
	};
	return { read, settle };
}

describe("where a machine works, as its queue and guards ask it", () => {
	it("is what the config tells, read anew at each asking", async () => {
		const { read, settle } = config(
			{ ownMachine: "tern" },
			{ ownMachine: "tern", timedProjects: ["tideline"] },
			{},
		);
		const told = toldWorkplace(settle);
		const here = session();

		expect([await told(here), await told(here), await told(here)]).toEqual([
			{ ownMachine: "tern" },
			{ ownMachine: "tern", timedProjects: ["tideline"] },
			{},
		]);
		expect(read.times).toBe(3);
		expect(here.warned).toEqual([]);
	});

	// One line says what a config that can't be read undoes, and no
	// more: a fault in one key leaves the other told, so a slip in the
	// timed projects turns off no refusal (council 000029, F21).
	it.each([
		[
			"can't be read at all",
			{ unread: { ownMachine: "config", timedProjects: "config" } },
			{},
			"No World build and no elsewhere run is refused on this machine, and none of its runs is timed: this machine's package config couldn't be read, so nothing says whether it is the person's own or which projects are timed. `hypha config` names the file.",
		],
		[
			"tells timed projects out of shape",
			{ unread: { timedProjects: "shape" }, ownMachine: "tern" },
			{ ownMachine: "tern" },
			"None of this machine's runs is timed: the workplace section of this machine's package config isn't in the shape read, where timedProjects, spelt so, is a list of at most 16 words a folder's name holds, each of 3 to 63 letters, digits, dots, hyphens and underscores, led by a letter or digit, so nothing says which projects are timed. `hypha config` names the file.",
		],
		[
			"tells a machine's name out of shape",
			{ unread: { ownMachine: "shape" }, timedProjects: ["tideline"] },
			{ timedProjects: ["tideline"] },
			"No World build and no elsewhere run is refused on this machine: the workplace section of this machine's package config isn't in the shape read, where ownMachine, spelt so, is a machine's short name: letters, digits and hyphens, at most 63, with no dot, so nothing says whether it is the person's own. `hypha config` names the file.",
		],
		[
			"tells only its timed projects, beside the sections",
			{ unread: { timedProjects: "beside" } },
			{},
			"None of this machine's runs is timed: workplace is written beside \"sections\" in this machine's package config, not in it, where nothing reads it, so nothing says which projects are timed. `hypha config` names the file.",
		],
		// A machine told in its place is told its timed projects beside
		// it only as a second section's (council 000033, F75).
		[
			"tells its machine in its place and its timed projects in a second section",
			{ unread: { timedProjects: "second" }, ownMachine: "tern" },
			{ ownMachine: "tern" },
			"None of this machine's runs is timed: a second workplace is written beside \"sections\" in this machine's package config, where nothing reads it, so nothing says which projects are timed. `hypha config` names the file.",
		],
		[
			"holds a section that is no object",
			{ unread: { ownMachine: "section", timedProjects: "section" } },
			{},
			"No World build and no elsewhere run is refused on this machine, and none of its runs is timed: the workplace section of this machine's package config isn't an object holding its keys, so nothing says whether it is the person's own or which projects are timed. `hypha config` names the file.",
		],
		// Each key failed its own way, so each is said with its own why
		// (council 000032, F42).
		[
			"tells its timed projects out of shape and its machine in a second section",
			{ unread: { ownMachine: "second", timedProjects: "shape" } },
			{},
			"No World build and no elsewhere run is refused on this machine: a second workplace is written beside \"sections\" in this machine's package config, where nothing reads it, so nothing says whether it is the person's own. None of this machine's runs is timed: the workplace section of this machine's package config isn't in the shape read, where timedProjects, spelt so, is a list of at most 16 words a folder's name holds, each of 3 to 63 letters, digits, dots, hyphens and underscores, led by a letter or digit, so nothing says which projects are timed. `hypha config` names the file.",
		],
		[
			"tells neither key in the shape read",
			{ unread: { ownMachine: "shape", timedProjects: "shape" } },
			{},
			"No World build and no elsewhere run is refused on this machine, and none of its runs is timed: the workplace section of this machine's package config isn't in the shape read, where ownMachine, spelt so, is a machine's short name (letters, digits and hyphens, at most 63, with no dot) and timedProjects, spelt so, is a list of at most 16 words a folder's name holds, each of 3 to 63 letters, digits, dots, hyphens and underscores, led by a letter or digit, so nothing says whether it is the person's own or which projects are timed. `hypha config` names the file.",
		],
	] as const)(
		"is what the fault spared where the config %s, said once with what it undoes",
		async (_how, settled, spared, warning) => {
			const told = toldWorkplace(config(settled).settle);
			const here = session();

			expect([await told(here), await told(here)]).toEqual([spared, spared]);
			expect(here.warned).toEqual([`warning: ${warning}`]);
		},
	);

	// The same kind of fault undoing more is another thing to say.
	it("says a fault anew where it comes to undo more", async () => {
		const told = toldWorkplace(
			config(
				{ unread: { timedProjects: "beside" } },
				{ unread: { ownMachine: "beside", timedProjects: "beside" } },
			).settle,
		);
		const here = session();

		await told(here);
		await told(here);

		expect(here.warned.map((said) => said.split(":")[1])).toEqual([
			" None of this machine's runs is timed",
			" No World build and no elsewhere run is refused on this machine, and none of its runs is timed",
		]);
	});
});

describe("the timed projects, for reading a command's kind beside the queue", () => {
	const timed = "cd ~/src/tideline && node tools/timed.mjs cold -- true";

	it("are the words the config tells, for a command that may be a timed run", async () => {
		const { read, settle } = config({ timedProjects: ["tideline", "shoal"] });

		expect(await timedProjectsFor(timed, settle)).toEqual([
			"tideline",
			"shoal",
		]);
		expect(await timedProjectsFor("npm test", settle)).toEqual([
			"tideline",
			"shoal",
		]);
		// One in a shell's body behind a build, which a reader of the
		// command's steps takes as a timed run (council 000032, F36).
		expect(
			await timedProjectsFor("cargo build && bash -c 'npm test'", settle),
		).toEqual(["tideline", "shoal"]);
		expect(read.times).toBe(3);
	});

	// Every shell call passes here, and nearly none is a timed run.
	it("are none, with nothing read, for a command that can't be one", async () => {
		const { read, settle } = config({ timedProjects: ["tideline"] });

		for (const command of ["nix build .#x", "pnpm test", "ls tools"]) {
			expect(await timedProjectsFor(command, settle), command).toEqual([]);
		}
		expect(read.times).toBe(0);
	});

	it.each([
		["tells none", {}],
		[
			"can't be read",
			{ unread: { ownMachine: "config", timedProjects: "config" } },
		],
		["throws as it is read", new Error("no leave")],
	] as const)("are none where the config %s", async (_how, place) => {
		expect(await timedProjectsFor(timed, config(place).settle)).toEqual([]);
	});

	it("are none where the reader throws outright", async () => {
		const none = await timedProjectsFor(timed, () => {
			throw new Error("no reader");
		});
		expect(none).toEqual([]);
	});
});
