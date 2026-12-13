/**
 * Where the harness works is told by its machine's config, since the
 * package holds no place's names: a machine told nothing is told
 * nothing, and one told wrongly says which key failed and how, in
 * fixed words, rather than naming a machine nobody set or reading as
 * one told nothing. Each key is settled on its own, so a slip in one
 * undoes nothing another decides.
 */

import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	type ConfigLoadResult,
	loadPackageConfig,
} from "../../../../lib/internal/config/loader.ts";
import {
	isOwnMachine,
	type SettledWorkplace,
	settledWorkplace,
	whyUnread,
	whyUntimed,
	whyUntold,
} from "../../../../lib/internal/workplace/workplace.ts";

const PATH = "/home/someone/.config/pi/agentic-harness.pi/config.json";

/** A config that loaded, holding `sections`. */
function loaded(sections: Record<string, unknown>): ConfigLoadResult {
	return { ok: true, path: PATH, config: { version: 1, sections } };
}

/** What a config whose `workplace` section is `section` settles. */
const settledBy = (section: unknown): Promise<SettledWorkplace> =>
	settledWorkplace(async () => loaded({ workplace: section }));

/**
 * What a config settles that holds `section` in its place, where it
 * holds one, and `beside` as a `workplace` at the file's root.
 */
const settledBeside = (
	beside: unknown,
	section?: unknown,
): Promise<SettledWorkplace> =>
	settledWorkplace(async () => ({
		...loaded(section === undefined ? {} : { workplace: section }),
		strays: ["workplace"],
		strayValues: { workplace: beside },
	}));

const NAMES_NONE =
	"this machine's package config names none, where ownMachine in its workplace section would";

describe("the place a machine's config tells", () => {
	it("is the person's own machine, by the name it was set", async () => {
		expect(await settledBy({ ownMachine: "tern" })).toEqual({
			ownMachine: "tern",
		});
	});

	it("is the projects whose runs are timed, each by a word its folder holds", async () => {
		const place = await settledBy({ timedProjects: ["tideline", "shoal_2"] });
		expect(place, "with no machine of the person's own").toEqual({
			timedProjects: ["tideline", "shoal_2"],
		});
		expect(
			whyUntold(place),
			"a line with no machine's name says none is named",
		).toBe(NAMES_NONE);
	});

	it("is both where the section tells both, and an empty list is told", async () => {
		const both = { ownMachine: "tern", timedProjects: [] };
		expect(await settledBy(both)).toEqual(both);
	});

	// The word is matched within one part of a path, by a pattern built
	// from it, so nothing that parts a path or isn't a name's is taken,
	// nor a word so short most paths hold it. Each key is read on its
	// own: a machine named beside a list out of shape is still told, so
	// a slip in the list turns off no refusal its name decides (council
	// 000029, F21).
	it.each([
		["isn't a list", "tideline"],
		["holds a word that isn't text", ["tideline", 7]],
		["holds an empty word", [""]],
		["holds a word that parts a path", ["src/tideline"]],
		["holds a word a pattern would read", ["tide.*"]],
		["holds a word with a space", ["tide line"]],
		["holds a word past 63", ["t".repeat(64)]],
		["holds a word of two letters", ["ab"]],
		["holds a word led by a dot", [".tideline"]],
		["holds more than 16", Array.from({ length: 17 }, (_, at) => `proj${at}`)],
	])(
		"says the timed projects aren't in the shape read where the list %s",
		async (_how, timedProjects) => {
			const place = await settledBy({ ownMachine: "tern", timedProjects });
			expect(place, "the list is untold and the machine's name told").toEqual({
				unread: { timedProjects: "shape" },
				ownMachine: "tern",
			});
		},
	);

	it("tells the timed projects though the machine's name isn't in the shape read", async () => {
		const place = await settledBy({
			ownMachine: "tern.example",
			timedProjects: ["tideline"],
		});
		expect(place).toEqual({
			unread: { ownMachine: "shape" },
			timedProjects: ["tideline"],
		});
	});

	it("tells neither where neither is in the shape read, and says each", async () => {
		const place = await settledBy({
			ownMachine: "tern.example",
			timedProjects: 7,
		});
		expect(place).toEqual({
			unread: { ownMachine: "shape", timedProjects: "shape" },
		});
	});

	// A section that isn't an object tells neither key, and each is said
	// (council 000032, F38): a list written where the section goes is as
	// likely meant for the timed projects as a name is for the machine.
	it.each([
		["a name", "tern"],
		["a list", ["tideline"]],
		["nothing at all", null],
	])(
		"tells neither where the section is %s, not an object, and says each",
		async (_what, section) => {
			expect(await settledBy(section)).toEqual({
				unread: { ownMachine: "section", timedProjects: "section" },
			});
		},
	);

	it.each([
		["spells its key in another case", { timedprojects: ["tideline"] }],
		["parts its key's words", { "timed-projects": ["tideline"] }],
		// The likeliest slip of all, which no other spelling of the key
		// would catch (council 000029, F9).
		["leaves its key's last letter off", { timedProject: ["tideline"] }],
		["leaves it off in another case", { timed_project: ["tideline"] }],
	])(
		"says the timed projects aren't in the shape read where the section %s",
		async (_how, section) => {
			expect(
				await settledBy(section),
				"it doesn't read as a machine told none",
			).toEqual({ unread: { timedProjects: "shape" } });
		},
	);

	// A folder is as often named with a dot as without (council 000029,
	// F29).
	it.each([
		["at the shortest, and one with a dot", ["abc", "tide.line"]],
		["at the longest", ["t".repeat(63)]],
		["a list at the most", Array.from({ length: 16 }, (_, at) => `proj${at}`)],
	])("takes a word %s", async (_what, timedProjects) => {
		expect(await settledBy({ timedProjects })).toEqual({ timedProjects });
	});

	it("is nothing where the config has no such section", async () => {
		const place = await settledWorkplace(async () => loaded({}));
		expect(place, "no machine, and nothing unread").toEqual({});
	});

	it("passes over a key this reader doesn't know", async () => {
		expect(await settledBy({ ownMachine: "tern", later: ["a", "b"] })).toEqual({
			ownMachine: "tern",
		});
	});

	// A later harness's keys, with none for the machine, are a machine
	// told no machine of the person's own, not a broken config.
	it("is nothing where the section holds only keys this reader doesn't know", async () => {
		expect(
			await settledBy({ later: ["a", "b"] }),
			"no machine, and nothing unread",
		).toEqual({});
	});

	it("says the config couldn't be read where it won't load", async () => {
		const place = await settledWorkplace(async () => ({
			ok: false,
			path: PATH,
			error: `Could not read package config at ${PATH}: no leave`,
		}));
		expect(place, "neither key is told, and how each failed").toEqual({
			unread: { ownMachine: "config", timedProjects: "config" },
		});
	});

	it.each([
		["names a machine no spawn lands by", { ownMachine: "tern.example" }],
		// A hand's slip in the one key would otherwise pass as a key
		// unknown, and the machine read as told nothing (council 000025,
		// F31).
		["spells its key in another case", { ownmachine: "tern" }],
		["parts its key's words", { own_machine: "tern" }],
	])(
		"says the machine's name isn't in the shape read where the section %s",
		async (_how, section) => {
			expect(
				await settledBy(section),
				"no machine is named, and how it failed",
			).toEqual({ unread: { ownMachine: "shape" } });
		},
	);
});

// The loader hands back the root keys nothing reads, so a section one
// level too high is told apart from none (council 000024, F1), and
// what each holds, so a copy left there is a fault only for a key it
// names (council 000032, F37).
describe("a section written beside the sections", () => {
	it("leaves unread each key it names, and says nothing of one it doesn't", async () => {
		expect({
			both: await settledBeside({
				ownMachine: "tern",
				timedProjects: ["tideline"],
			}),
			machine: await settledBeside({ ownMachine: "tern" }),
			timed: await settledBeside({ timedProjects: ["tideline"] }),
			neither: await settledBeside({ later: 7 }),
		}).toEqual({
			both: { unread: { ownMachine: "beside", timedProjects: "beside" } },
			machine: { unread: { ownMachine: "beside" } },
			timed: { unread: { timedProjects: "beside" } },
			neither: {},
		});
	});

	it.each([
		["out of shape", { ownMachine: "tern.example", timedProjects: 7 }],
		["spelt another way", { own_machine: "tern", timedProject: ["a"] }],
	])("leaves unread a key it names %s", async (_how, beside) => {
		expect(await settledBeside(beside)).toEqual({
			unread: { ownMachine: "beside", timedProjects: "beside" },
		});
	});

	// Nothing shows which key it meant, so neither passes for untold.
	it("leaves each key unread where it isn't an object", async () => {
		expect(await settledBeside(["tideline"])).toEqual({
			unread: { ownMachine: "beside", timedProjects: "beside" },
		});
	});

	it("leaves each key unread where the loader doesn't say what it holds", async () => {
		const place = await settledWorkplace(async () => ({
			...loaded({}),
			strays: ["workplace"],
		}));
		expect(place, "it doesn't read as a machine told nothing").toEqual({
			unread: { ownMachine: "beside", timedProjects: "beside" },
		});
	});

	it("is passed over for a key the section in its place tells", async () => {
		const told = { ownMachine: "tern", timedProjects: ["tideline"] };
		expect(
			await settledBeside({ ownMachine: "skiff", timedProjects: 7 }, told),
		).toEqual(told);
	});

	// A copy left behind when the section was moved into place holds no
	// more than it did then: it is no fault for a key added since
	// (council 000032, F37).
	it("says nothing of a key neither it nor the section in its place names", async () => {
		const told = { ownMachine: "tern" };
		expect(await settledBeside({ ownMachine: "tern" }, told)).toEqual(told);
	});

	// A key the section in its place doesn't tell may be in the one at
	// the root, where nothing reads it: a section telling the one key
	// must not hide that the other went unread (council 000029, F7).
	it("leaves unread, as a second section's, a key only it names", async () => {
		expect({
			machine: await settledBeside(
				{ ownMachine: "tern" },
				{ timedProjects: ["tideline"] },
			),
			timed: await settledBeside(
				{ timedProjects: ["tideline"] },
				{ ownMachine: "tern" },
			),
		}).toEqual({
			machine: {
				unread: { ownMachine: "second" },
				timedProjects: ["tideline"],
			},
			timed: { unread: { timedProjects: "second" }, ownMachine: "tern" },
		});
	});

	// Nothing shows which key a root copy that is no object meant, so
	// each the section in its place doesn't tell is unread, as a second
	// section's (council 000033, F67).
	it("leaves unread each key the section in its place doesn't tell where it isn't an object", async () => {
		expect({
			oneTold: await settledBeside(["tideline"], { ownMachine: "tern" }),
			noneTold: await settledBeside("tern", {}),
		}).toEqual({
			oneTold: { unread: { timedProjects: "second" }, ownMachine: "tern" },
			noneTold: { unread: { ownMachine: "second", timedProjects: "second" } },
		});
	});

	// The loader's own answer for a file that holds both, read from
	// disk: what joins a root key's name to what it holds is the
	// loader's, and a hand-built answer wouldn't show it parted (council
	// 000033, F68).
	it("is settled so from a file that holds a section in its place and one beside it", async () => {
		const dir = await mkdtemp(join(tmpdir(), "workplace-"));
		const path = join(dir, "config.json");
		try {
			await writeFile(
				path,
				JSON.stringify({
					version: 1,
					workplace: { ownMachine: "osprey", timedProjects: ["shoal"] },
					sections: { workplace: { ownMachine: "tern" } },
				}),
			);

			expect(await settledWorkplace(() => loadPackageConfig(path))).toEqual({
				ownMachine: "tern",
				unread: { timedProjects: "second" },
			});
		} finally {
			await rm(dir, { recursive: true, force: true });
		}
	});

	// One key out of shape in its place must not hide that the other
	// lies where nothing reads it (council 000032, F42).
	it("is said for the key it names though the section in its place has the other out of shape", async () => {
		expect({
			machine: await settledBeside(
				{ ownMachine: "tern" },
				{ timedProjects: ["ab"] },
			),
			timed: await settledBeside(
				{ timedProjects: ["tideline"] },
				{ ownMachine: "tern.example" },
			),
		}).toEqual({
			machine: { unread: { ownMachine: "second", timedProjects: "shape" } },
			timed: { unread: { ownMachine: "shape", timedProjects: "second" } },
		});
	});

	// The nearer mend is said: the key is in its place, out of shape.
	it("is passed over for a key the section in its place has out of shape", async () => {
		expect(
			await settledBeside({ ownMachine: "tern" }, { ownMachine: "tern.x" }),
		).toEqual({ unread: { ownMachine: "shape" } });
	});
});

describe("why a config tells no place", () => {
	// The words go into lines a model reads, and the loader's own carry
	// the config's path and may quote its text (council 000024, F11), so
	// each is fixed: nothing of the machine's own is in it.
	it.each([
		[
			"config",
			["ownMachine"],
			"this machine's package config couldn't be read",
		],
		// A section that holds no keys is told so, not a key's shape
		// (council 000033, F62).
		[
			"section",
			["ownMachine", "timedProjects"],
			"the workplace section of this machine's package config isn't an object holding its keys",
		],
		[
			"shape",
			["ownMachine"],
			"the workplace section of this machine's package config isn't in the shape read, where ownMachine, spelt so, is a machine's short name: letters, digits and hyphens, at most 63, with no dot",
		],
		[
			"shape",
			["timedProjects"],
			"the workplace section of this machine's package config isn't in the shape read, where timedProjects, spelt so, is a list of at most 16 words a folder's name holds, each of 3 to 63 letters, digits, dots, hyphens and underscores, led by a letter or digit",
		],
		[
			"shape",
			["ownMachine", "timedProjects"],
			"the workplace section of this machine's package config isn't in the shape read, where ownMachine, spelt so, is a machine's short name (letters, digits and hyphens, at most 63, with no dot) and timedProjects, spelt so, is a list of at most 16 words a folder's name holds, each of 3 to 63 letters, digits, dots, hyphens and underscores, led by a letter or digit",
		],
		[
			"beside",
			["timedProjects"],
			'workplace is written beside "sections" in this machine\'s package config, not in it, where nothing reads it',
		],
		[
			"second",
			["ownMachine"],
			'a second workplace is written beside "sections" in this machine\'s package config, where nothing reads it',
		],
	] as const)("is said in fixed words for %s of %j", (how, keys, words) => {
		expect(whyUnread(how, keys)).toBe(words);
	});

	// Each line says a fault only where the fault is why its key goes
	// untold: a list out of shape is no reason a machine isn't named.
	it("is said of each key by how that key went unread, and of no other", () => {
		const said = (place: SettledWorkplace) => ({
			machine: whyUntold(place),
			timed: whyUntimed(place),
		});

		expect({
			config: said({
				unread: { ownMachine: "config", timedProjects: "config" },
			}),
			machine: said({
				unread: { ownMachine: "shape" },
				timedProjects: ["tideline"],
			}),
			timed: said({ unread: { timedProjects: "shape" }, ownMachine: "tern" }),
			each: said({ unread: { ownMachine: "second", timedProjects: "shape" } }),
		}).toEqual({
			config: {
				machine: whyUnread("config", ["ownMachine"]),
				timed: whyUnread("config", ["timedProjects"]),
			},
			machine: {
				machine: whyUnread("shape", ["ownMachine"]),
				timed: undefined,
			},
			timed: {
				machine: undefined,
				timed: whyUnread("shape", ["timedProjects"]),
			},
			each: {
				machine: whyUnread("second", ["ownMachine"]),
				timed: whyUnread("shape", ["timedProjects"]),
			},
		});
	});

	it("is that its config names none where it was told nothing", () => {
		expect(whyUntold({})).toBe(NAMES_NONE);
	});

	it("is that its config names none where only the timed projects went unread", () => {
		expect(whyUntold({ unread: { timedProjects: "shape" } })).toBe(NAMES_NONE);
	});

	it("is nothing to say where the config names the machine", () => {
		expect(whyUntold({ ownMachine: "tern" })).toBeUndefined();
	});
});

describe("the person's own machine", () => {
	// A label's case tells no two machines apart; nothing else is
	// forgiven, and a machine told none is nobody's (council 000026,
	// F3).
	it.each([
		["tern", "tern", true],
		["tern", "Tern", true],
		["TERN", "tern", true],
		["tern", "skiff", false],
		["tern", "tern-2", false],
		["tern", undefined, false],
	] as const)("for %s told %s, is this machine: %s", (machine, told, is) => {
		expect(isOwnMachine(machine, told)).toBe(is);
	});

	it.each(["tern", "tern-2", "Tern", "t", "a".repeat(63)])(
		"is taken as the short name %s",
		async (name) => {
			expect(await settledBy({ ownMachine: name })).toEqual({
				ownMachine: name,
			});
		},
	);

	// The name is put into lines a model reads and compared, exactly, with
	// what a spawn's machine names, so only one label is taken: not an
	// empty name, which would leave a sentence naming no machine, not a
	// dotted name, which no spawn lands by, and nothing with a space or a
	// full stop in it. Words joined by hyphens are still a label: the
	// shape bounds them at 63 characters and stops nothing they say.
	it.each([
		["an empty name", ""],
		["a name with a space", "tern two"],
		["a name with a full stop and more", "tern. Start it here"],
		["a dotted name", "tern.home.example"],
		["a name led by a hyphen", "-tern"],
		["a name ending in a hyphen", "tern-"],
		["a name ending in a dot", "tern."],
		["a number", 7],
		["a list", ["tern"]],
		["a name past a label's length", "a".repeat(64)],
	])("is refused as %s", async (_what, name) => {
		expect(await settledBy({ ownMachine: name })).toEqual({
			unread: { ownMachine: "shape" },
		});
	});

	it.each(["ownmachine", "OwnMachine", "own_machine", "own-machine"])(
		"is refused under the key %s, though a name is beside it",
		async (key) => {
			expect(
				await settledBy({ ownMachine: "tern", [key]: "skiff" }),
				"which of the two was meant can't be told",
			).toEqual({ unread: { ownMachine: "shape" } });
		},
	);
});
