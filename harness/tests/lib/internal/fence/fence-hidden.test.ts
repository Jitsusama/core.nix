/**
 * The places a machine hides of its own, read from its config each time
 * a fence is laid. The package's own list is fence-hidden-list.test.ts's,
 * and a link on the way to the config that leads somewhere is
 * fence-hidden-links.test.ts's.
 */

import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	FENCE_HIDDEN,
	HiddenUntold,
	hiddenHome,
	type MachineAsk,
	machineHidden,
} from "../../../../lib/internal/fence/fence-hidden.ts";
import type { LinkReader } from "../../../../lib/internal/workplace/config-links.ts";
import { whyUnhidden } from "../../../../lib/internal/workplace/hidden.ts";
import {
	configOf,
	LEADS_OUT,
	LINK_UNTOLD,
	NOTHING_RUNS,
	naming,
	outside,
	STRAYED_UNTOLD,
	TOOL,
} from "./support/hidden-words.ts";

describe("the places a machine hides of its own", () => {
	/** The made-up machine's home folder, and its own config in it. */
	const HOME = "/home/someone";
	const PATH = `${HOME}/.config/pi/agentic-harness.pi/config.json`;

	/** The config a pi started with the config home `/srv/kestrel` reads. */
	const ELSEWHERE = "/srv/kestrel/pi/agentic-harness.pi/config.json";

	/** A config that loaded, holding `workplace` as its section of that name. */
	const holding = (workplace: unknown, path = PATH): ConfigLoadResult => ({
		ok: true,
		path,
		config: { version: 1, sections: { workplace } },
	});

	/** A config that names no section, as a file that isn't there loads. */
	const empty = (path: string): ConfigLoadResult => ({
		ok: true,
		path,
		config: { version: 1, sections: {} },
	});

	/** A disk with no link on it, where every path leads to itself and stands. */
	const NO_LINKS: LinkReader = {
		pointsTo: () => undefined,
		leads: (path) => path,
		stands: () => true,
	};

	/** What `realpathSync` throws where a path's end isn't there. */
	const gone = (): never => {
		throw Object.assign(new Error("no such file"), { code: "ENOENT" });
	};

	/**
	 * What the made-up machine hides where its own config loads as
	 * `loaded`, on a disk holding none of its places and no link,
	 * started with no config home but its own; `ask` changes any of the
	 * four.
	 */
	const hiddenBy = (loaded: ConfigLoadResult, ask: MachineAsk = {}) =>
		machineHidden(HOME, {
			load: () => loaded,
			kind: () => undefined,
			links: NO_LINKS,
			env: {},
			...ask,
		});

	/** The refusal's close, after what failed in a file. */
	const UNTOLD = `${NOTHING_RUNS} ${outside("file")}`;

	/** How a config elsewhere holds its rows out of shape, the rule the reader's own. */
	const OUT_OF_SHAPE = whyUnhidden("shape", "the config there");

	const SAVED = {
		home: ".local/state/shoal/aside/",
		route: "It is work set aside, which the person brings back.",
	};

	it("are those its config names, with the file that named them", () => {
		expect(hiddenBy(holding({ hidden: [TOOL, SAVED] }))).toEqual({
			places: [TOOL, SAVED],
			from: PATH,
		});
	});

	it("are none where the config names none or isn't there", () => {
		const none = { places: [], from: PATH };
		expect(hiddenBy(holding({ ownMachine: "tern" }))).toEqual(none);
		expect(
			hiddenBy(empty(PATH)),
			"a config with no such section, as a missing file loads",
		).toEqual(none);
	});

	it("are read anew each time they're asked", () => {
		let rows: unknown[] = [TOOL];
		const load = () => holding({ hidden: rows });
		const first = hiddenBy(empty(PATH), { load });
		rows = [TOOL, SAVED];
		expect([first, hiddenBy(empty(PATH), { load })]).toEqual([
			{ places: [TOOL], from: PATH },
			{ places: [TOOL, SAVED], from: PATH },
		]);
	});

	// The home's own config is the one file the fence keeps from every
	// command on both systems; a config home named in a pi's settings is
	// kept only so far, and a pi started with one would read a file that
	// isn't there and hide the package's list alone.
	it("are read from the home folder's own config, whatever config home a pi was started with", () => {
		const asked: string[] = [];
		const hidden = hiddenBy(empty(PATH), {
			load: (path) => {
				asked.push(path);
				return path === PATH ? holding({ hidden: [TOOL] }) : empty(path);
			},
			env: { XDG_CONFIG_HOME: "/srv/kestrel" },
		});

		expect({ hidden, asked }).toEqual({
			hidden: { places: [TOOL], from: PATH },
			asked: [PATH, ELSEWHERE],
		});
	});

	it("ask no other file where the config home named is the home's own", () => {
		const asked: string[] = [];
		hiddenBy(empty(PATH), {
			load: (path) => {
				asked.push(path);
				return empty(path);
			},
			env: { XDG_CONFIG_HOME: `${HOME}/.config` },
		});

		expect(asked).toEqual([PATH]);
	});

	// Rows written where nothing reads them would hide nothing and say
	// nothing, as a section written beside `sections` would. The home's
	// own rows were read whole, so the refusal carries them. A slip
	// there may hold no row to be found, so how it slipped is said.
	it.each([
		[
			"names some",
			holding({ hidden: [SAVED] }, ELSEWHERE),
			"names places for this machine to hide",
		],
		[
			"names them out of shape",
			holding({ hidden: "tideline" }, ELSEWHERE),
			`tries to name places for this machine to hide, since ${OUT_OF_SHAPE}`,
		],
		[
			"names them under a slipped key",
			holding({ Hidden: [] }, ELSEWHERE),
			`tries to name places for this machine to hide, since ${OUT_OF_SHAPE}`,
		],
		[
			"names its section in another case, holding no row",
			{
				ok: true,
				path: ELSEWHERE,
				config: { version: 1, sections: { Workplace: { ownMachine: "tern" } } },
			} as const,
			"tries to name places for this machine to hide, since a section of the config there is named workplace in another case or with its letters parted, where nothing reads it",
		],
	])(
		"refuse where the config home a pi was started with %s, naming both files",
		(_how, other, tells) => {
			const hidden = hiddenBy(holding({ hidden: [TOOL] }), {
				load: (path) => (path === PATH ? holding({ hidden: [TOOL] }) : other),
				env: { XDG_CONFIG_HOME: "/srv/kestrel" },
			});

			expect(hidden).toEqual({
				refused: `the config home this pi was started with ${tells} (${ELSEWHERE}), where nothing reads them: they are read from the home folder's own config alone (${PATH}), which the fence keeps from every command, ${UNTOLD}`,
				read: [TOOL],
			});
		},
	);

	// A project's config that won't parse costs its extensions a warning,
	// and no row there is read whatever it holds, so it stops nothing.
	it.each([
		["names none", holding({ ownMachine: "tern" }, ELSEWHERE)],
		[
			"can't be read",
			{ ok: false, path: ELSEWHERE, error: "no leave" } as const,
		],
	])(
		"pass over the config home a pi was started with where its config %s",
		(_how, other) => {
			const hidden = hiddenBy(empty(PATH), {
				load: (path) => (path === PATH ? holding({ hidden: [TOOL] }) : other),
				env: { XDG_CONFIG_HOME: "/srv/kestrel" },
			});

			expect(hidden).toEqual({ places: [TOOL], from: PATH });
		},
	);

	// The fence lays a hide by the row's form, so a folder named as a
	// file, or a file as a folder, would be hidden by nothing and probed
	// by nothing. A command inside the fence can make the other kind at
	// a row's place before the place is there, which stops every fenced
	// run, so the refusal names that place and the one command that takes
	// it away: whoever is stopped is freed by any session outside the
	// fence, with no source read.
	it.each([
		[
			"a folder without its closing stroke",
			{ home: ".local/state/shoal" },
			"folder",
			'names a folder without its closing "/"',
			`the folder at its place (rmdir -- '${HOME}/.local/state/shoal', which takes only a folder that holds nothing; where it refuses, list the folder, which is either what the row meant, wanting its closing stroke, or a command's, to take away whole)`,
		],
		[
			"a file with a closing stroke",
			{ home: ".local/state/shoal/" },
			"file",
			'names a file with a closing "/"',
			`the file at its place, reading it first, since one that holds anything may be what the row meant to hide (rm -- '${HOME}/.local/state/shoal')`,
		],
	] as const)(
		"refuse where a row names %s, by its number, its place and what takes away what lies there",
		(_what, row, found, slip, taken) => {
			const asked: string[] = [];
			const hidden = hiddenBy(holding({ hidden: [TOOL, row] }), {
				kind: (path) => {
					asked.push(path);
					if (path.endsWith("shoal")) return found;
					return path.endsWith("tideline") ? undefined : "folder";
				},
			});

			expect({ hidden, asked }).toEqual({
				hidden: {
					refused: `row 2 of the places this machine hides of its own ${slip} (${PATH}), so the fence would hide nothing there and nothing fenced runs. Mend the row's closing stroke, or where the row is as meant, take away ${taken}. No fenced session can mend that row or its place: a session outside the fence does. Sessions outside the fence run as they did.`,
					read: [TOOL, row],
				},
				// The folders above the place are asked too: a command is
				// named only where none of them is a link.
				asked: [
					`${HOME}/.local/state/tideline`,
					`${HOME}/.local/state/shoal`,
					`${HOME}/.local`,
					`${HOME}/.local/state`,
				],
			});
		},
	);

	it("take a row whose place is what its stroke says, or isn't there yet", () => {
		const token = { home: ".config/shoal/token" };
		const later = { home: ".local/state/skiff/" };
		const hidden = hiddenBy(holding({ hidden: [TOOL, token, later] }), {
			kind: (path) => {
				if (path.endsWith("tideline")) return "folder";
				return path.endsWith("token") ? "file" : undefined;
			},
		});

		expect(hidden).toEqual({ places: [TOOL, token, later], from: PATH });
	});

	it.each([
		[
			"couldn't be opened, with the system's code",
			{ how: "read", code: "EACCES" },
			": it couldn't be opened (EACCES)",
		],
		[
			"couldn't be opened, with a code that isn't one",
			{ how: "read", code: "PRIVATE text" },
			": it couldn't be opened",
		],
		["isn't JSON", { how: "parse" }, ": it isn't JSON"],
		[
			"holds nothing",
			{ how: "empty" },
			": it holds nothing, where a config that names nothing holds {}",
		],
		[
			"has a root out of shape",
			{ how: "envelope" },
			": its root, its version or its sections isn't in the shape read",
		],
		["failed in a way its reader doesn't say", {}, ""],
	] as const)(
		"refuse every fenced run where the config %s, naming the file and who mends it",
		(_how, failure, clause) => {
			const unread = hiddenBy({
				ok: false,
				path: PATH,
				error: "Could not parse it: PRIVATE text of the file",
				...failure,
			});

			expect(unread).toEqual({
				refused: `this machine's package config couldn't be read${clause} (${PATH}), ${UNTOLD}`,
			});
		},
	);

	it.each([
		["a row whose path climbs out of the home", [{ home: "../tideline/" }]],
		["two rows naming one place", [TOOL, { home: ".local/state/tideline" }]],
		["a list that isn't one", ".local/state/tideline/"],
	])(
		"refuse where the config names %s, saying the shape and nothing of the file's",
		(_what, hidden) => {
			const unread = hiddenBy(holding({ hidden }));
			const said = "refused" in unread ? unread.refused : "";
			expect(said, "it names the file and the shape read").toMatch(
				new RegExp(
					`isn't in the shape read, where hidden, spelt so, is a list of at most 16 rows.* \\(${PATH}\\), so what this machine hides of its own can't be told and nothing fenced runs\\.`,
					"u",
				),
			);
			expect(said, "nothing of the rows is said back").not.toContain(
				"tideline",
			);
		},
	);

	it("ride after the package's own in what the fence hides, none said twice", () => {
		const own = FENCE_HIDDEN.home[0] ?? "";
		const hides = hiddenHome({
			places: [TOOL, { home: own }, SAVED],
			from: PATH,
		});
		expect(hides).toEqual([...FENCE_HIDDEN.home, TOOL.home, SAVED.home]);
	});

	it("throw where nothing could be refused in words, so no fence is laid by the package's list alone", () => {
		expect(() => hiddenHome({ refused: "the rows can't be told" })).toThrow(
			HiddenUntold,
		);
	});

	// A home that is the disk's top, as an account with no folder of
	// its own may have: its links are walked as any home's are.
	it("refuse a link that leads nowhere in a home that is the disk's top", () => {
		const linked = "/.config/pi";
		const hidden = machineHidden("/", {
			load: empty,
			kind: () => undefined,
			env: {},
			links: {
				pointsTo: (path) => (path === linked ? "/skiff" : undefined),
				leads: (path) => (path.startsWith(linked) ? gone() : path),
				stands: () => false,
			},
		});

		expect(hidden).toEqual({
			refused: `a link on the way to this machine's package config leads nowhere (${linked}), ${LINK_UNTOLD}`,
		});
	});

	// A config past a link out is one a command may have written, a
	// file that never ends among what it may lay there: it is refused
	// unopened, so nothing of it is read and none of its rows judge.
	it("refuse a config past a link out of the settings unopened", () => {
		const linked = `${HOME}/.config/pi`;
		const load = vi.fn(empty);
		const hidden = hiddenBy(empty(PATH), {
			load,
			links: {
				pointsTo: (path) => (path === linked ? "/srv/kestrel" : undefined),
				leads: (path) => path.replace(linked, "/srv/kestrel"),
				stands: () => true,
			},
		});

		expect(hidden).toEqual({
			refused: `a link on the way to this machine's package config ${LEADS_OUT} (${linked}), ${STRAYED_UNTOLD}`,
		});
		expect(load, "the config past the link stays unopened").not.toBeCalled();
	});

	// A command that makes a config where a link out leads, after the
	// links were judged and before the file was read, has its rows read
	// through that link: the links are judged again once it is read, and
	// the rows, which are that command's own, ride no refusal.
	it("refuse a config made where a link out leads while the file was read", () => {
		const linked = `${HOME}/.config/pi`;
		let made = false;
		const hidden = hiddenBy(holding({ hidden: [TOOL] }), {
			load: () => {
				made = true;
				return holding({ hidden: [TOOL] });
			},
			links: {
				pointsTo: (path) => (path === linked ? "/srv/kestrel" : undefined),
				leads: (path) => path.replace(linked, "/srv/kestrel"),
				stands: () => made,
			},
		});

		expect(hidden).toEqual({
			refused: `a link on the way to this machine's package config ${LEADS_OUT} (${linked}), ${STRAYED_UNTOLD}`,
		});
	});

	// What a case shows hidden by a machine's row is hidden by that row:
	// the package's list holds none of the cases' made-up places. That
	// the list names no real machine's place is the names check's to hold.
	it("are the cases' own, none of them in the package's list", () => {
		expect(
			FENCE_HIDDEN.home.filter((path) => /tideline|shoal|skiff/u.test(path)),
			"the made-up rows are the cases' own",
		).toEqual([]);
	});

	// The join production runs through: no reader handed, a file on a
	// disk. The suite's setup keeps only its developer's own config out.
	describe("read from a home folder on the disk", () => {
		let home = "";

		beforeEach(() => {
			home = mkdtempSync(join(tmpdir(), "machine-hidden-"));
			mkdirSync(dirname(configOf(home)), { recursive: true });
		});

		afterEach(() => {
			vi.unstubAllEnvs();
			rmSync(home, { recursive: true, force: true });
		});

		// No settings handed: the config home is the one this process was
		// started with, which a case names as a pi's start would.
		it("refuse where the config home this process was started with names rows", () => {
			const other = join(home, "kestrel");
			naming(join(home, ".config"), [TOOL]);
			naming(other, [SAVED]);
			vi.stubEnv("XDG_CONFIG_HOME", other);

			const hidden = machineHidden(home);

			expect("refused" in hidden ? hidden.refused : "").toContain(
				`the config home this pi was started with names places for this machine to hide (${join(other, "pi", "agentic-harness.pi", "config.json")})`,
			);
		});

		// A link someone laid, or a home reached past one: the same file under
		// another spelling isn't a second config, and a refusal there would
		// send its reader to take the machine's real rows out.
		it("take a config home that leads to the home's own as the one file", () => {
			const spelt = join(home, "osprey");
			naming(join(home, ".config"), [TOOL]);
			symlinkSync(join(home, ".config"), spelt);

			expect(machineHidden(home, { env: { XDG_CONFIG_HOME: spelt } })).toEqual({
				places: [TOOL],
				from: configOf(home),
			});
		});

		// The loader reads a file that isn't there as a machine naming
		// nothing, which a link left behind isn't. The link is what to
		// mend, so it is the path said, not the config's.
		it.each([
			["the config itself", (at: string) => configOf(at)],
			["a folder above it", (at: string) => dirname(configOf(at))],
			["pi's folder", (at: string) => dirname(dirname(configOf(at)))],
		])(
			"refuse where %s is a link that leads nowhere, naming the link",
			(_what, linked) => {
				rmSync(linked(home), { recursive: true, force: true });
				symlinkSync(join(home, "gone"), linked(home));

				expect(machineHidden(home, { env: {} })).toEqual({
					refused: `a link on the way to this machine's package config leads nowhere (${linked(home)}), ${LINK_UNTOLD}`,
				});
			},
		);

		// A link that leads round to itself is there and leads to no
		// file: it is said as it is, not as a link to nothing.
		it("refuse a link that leads round to itself, saying it can't be followed", () => {
			rmSync(configOf(home), { force: true });
			symlinkSync(configOf(home), configOf(home));

			expect(machineHidden(home, { env: {} })).toEqual({
				refused: `a link on the way to this machine's package config can't be followed (${configOf(home)}), ${LINK_UNTOLD}`,
			});
		});

		// A home named with a closing stroke, as a shell may set it, is
		// the same home: a walk that missed its links would read the one
		// left behind as a machine naming nothing.
		it("refuse a link that leads nowhere in a home named with a closing stroke", () => {
			rmSync(configOf(home), { force: true });
			symlinkSync(join(home, "gone"), configOf(home));

			const hidden = machineHidden(`${home}/`, { env: {} });

			expect("refused" in hidden ? hidden.refused : "").toContain(
				`a link on the way to this machine's package config leads nowhere (${configOf(home)})`,
			);
		});

		it("are the rows its config file names", () => {
			writeFileSync(
				configOf(home),
				JSON.stringify({ sections: { workplace: { hidden: [TOOL] } } }),
			);

			expect(machineHidden(home, { env: {} })).toEqual({
				places: [TOOL],
				from: configOf(home),
			});
		});

		it("are none where the home holds no config", () => {
			rmSync(configOf(home), { force: true });

			expect(machineHidden(home, { env: {} })).toEqual({
				places: [],
				from: configOf(home),
			});
		});

		// A file of no bytes, as a save cut off before its first leaves:
		// it may have named rows, so it is refused, in words that say
		// what an empty config holds instead.
		it.each([
			["no bytes", ""],
			["blanks alone", " \n"],
		])(
			"refuse where the file holds %s, saying what an empty config holds",
			(_what, text) => {
				writeFileSync(configOf(home), text);

				expect(machineHidden(home, { env: {} })).toEqual({
					refused: `this machine's package config couldn't be read: it holds nothing, where a config that names nothing holds {} (${configOf(home)}), ${UNTOLD}`,
				});
			},
		);

		// What stands there is no config and was never read as one, so
		// it is said as what it is.
		it("refuse where a folder stands at the file's place, saying it isn't a plain file", () => {
			mkdirSync(configOf(home));

			expect(machineHidden(home, { env: {} })).toEqual({
				refused: `this machine's package config couldn't be read: it isn't a plain file (${configOf(home)}), ${UNTOLD}`,
			});
		});

		it("refuse where the file is cut short, saying it isn't JSON", () => {
			writeFileSync(configOf(home), '{ "sections": { "workplace"');

			expect(machineHidden(home, { env: {} })).toEqual({
				refused: `this machine's package config couldn't be read: it isn't JSON (${configOf(home)}), ${UNTOLD}`,
			});
		});

		it("refuse a folder on the disk that a row names as a file", () => {
			mkdirSync(join(home, ".local/state/tideline"), { recursive: true });
			writeFileSync(
				configOf(home),
				JSON.stringify({
					sections: {
						workplace: { hidden: [{ home: ".local/state/tideline" }] },
					},
				}),
			);

			const hidden = machineHidden(home, { env: {} });

			expect("refused" in hidden ? hidden.refused : "").toContain(
				'row 1 of the places this machine hides of its own names a folder without its closing "/"',
			);
		});
	});
});
