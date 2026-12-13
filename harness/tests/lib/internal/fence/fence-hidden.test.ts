/**
 * The fence's hidden list, read from the package's data file that core's
 * secret asks read too, and the places a machine hides of its own, read
 * from its config each time a fence is laid.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	renameSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import { HIDDEN } from "../../../../lib/internal/fence/fence.ts";
import type { Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import {
	DOCKER_CONFIG,
	dockerArgs,
	dockerHoldsCredentials,
} from "../../../../lib/internal/fence/fence-docker.ts";
import {
	FENCE_HIDDEN,
	FENCE_HIDDEN_FILE,
	HiddenUntold,
	hiddenHome,
	type LinkReader,
	type MachineAsk,
	machineHidden,
	readFenceHidden,
} from "../../../../lib/internal/fence/fence-hidden.ts";
import { NPMRC } from "../../../../lib/internal/fence/fence-npmrc.ts";
import { whyUnhidden } from "../../../../lib/internal/workplace/hidden.ts";

const root = fileURLToPath(new URL("../../../../", import.meta.url));

describe("the fence's hidden list", () => {
	it("lives at data/fence-hidden.json, where core reads it", () => {
		expect(
			fileURLToPath(FENCE_HIDDEN_FILE),
			"the file is at the package's data folder",
		).toBe(`${root}data/fence-hidden.json`);
	});

	it("is what the fence hides", () => {
		expect(HIDDEN, "the fence hides the file's home paths").toEqual(
			FENCE_HIDDEN.home,
		);
		expect(HIDDEN, "the builders' key is hidden").toContain(
			".local/state/nix-offload/store_ed25519",
		);
		expect(HIDDEN, "a Mac run's grant is hidden").toContain(
			".local/state/nix-offload/nearby-granted",
		);
		expect(HIDDEN, "the grants' own folder is hidden whole").toContain(
			".local/state/nix-offload/granted/",
		);
		expect(HIDDEN, "the host's raw heap snapshots are hidden whole").toContain(
			".local/state/pi/agentic-harness.pi/host-service/heap-snapshots/.raw/",
		);
		expect(HIDDEN, "the login keyring is hidden whole").toContain(
			".local/share/keyrings/",
		);
		expect(NPMRC, "npm's settings are the file's").toBe(FENCE_HIDDEN.npmrc);
	});

	it("keeps only public keys, settings and known hosts in ~/.ssh", () => {
		const kept = ["config", "known_hosts", "id_ed25519.pub"].filter((name) =>
			FENCE_HIDDEN.sshKept.test(name),
		);
		expect(kept, "what names hosts and keys is kept").toEqual([
			"config",
			"known_hosts",
			"id_ed25519.pub",
		]);
		const leaked = ["id_ed25519", "id_rsa", "tpm.key", "config.d"].filter(
			(name) => FENCE_HIDDEN.sshKept.test(name),
		);
		expect(leaked, "no private key is kept").toEqual([]);
	});

	it("refuses a file of another version or missing a field", () => {
		const file = JSON.parse(readFileSync(FENCE_HIDDEN_FILE, "utf8")) as Record<
			string,
			unknown
		>;
		expect(
			() => readFenceHidden(JSON.stringify({ ...file, version: 2 })),
			"another version is refused",
		).toThrow(/version 2/);
		const { home: _home, ...noHome } = file;
		expect(
			() => readFenceHidden(JSON.stringify(noHome)),
			"a file with no home paths is refused",
		).toThrow(/needs home/);
	});
});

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

	/** What every refusal says its reading comes to. */
	const NOTHING_RUNS =
		"so what this machine hides of its own can't be told and nothing fenced runs.";

	/** Who mends `what`, and who the refusal doesn't stop. */
	const outside = (what: string) =>
		`No fenced session can mend that ${what}: a session outside the fence does. Sessions outside the fence run as they did.`;

	/** The refusal's close, after what failed in a file. */
	const UNTOLD = `${NOTHING_RUNS} ${outside("file")}`;

	/** The close of a refusal for a link that leads nowhere or can't be followed. */
	const LINK_UNTOLD = `${NOTHING_RUNS} Take the link away, or lay a plain file or folder in its place. ${outside("link")}`;

	/** The close of a refusal for a link the rows can't be trusted through. */
	const STRAYED_UNTOLD = `${NOTHING_RUNS} Make the config a plain file in plain folders under the home folder's own .config, or take the config away from where the link leads. ${outside("link")}`;

	/** What a link out of the settings does, as its refusal says it. */
	const LEADS_OUT =
		"leads out of the home folder's .config, where the fence keeps nothing from a command";

	/** What a link through a second one does, as its refusal says it. */
	const SECOND_LINK =
		"reaches the home folder's .config through a second link, which may lie where the fence keeps nothing from a command";

	/** How a config elsewhere holds its rows out of shape, the rule the reader's own. */
	const OUT_OF_SHAPE = whyUnhidden("shape", "the config there");

	const TOOL = { home: ".local/state/tideline/" };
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
	// by nothing.
	it.each([
		[
			"a folder without its closing stroke",
			{ home: ".local/state/shoal" },
			"folder",
			'names a folder without its closing "/"',
		],
		[
			"a file with a closing stroke",
			{ home: ".local/state/shoal/" },
			"file",
			'names a file with a closing "/"',
		],
	] as const)(
		"refuse where a row names %s, by its number and nothing of its text",
		(_what, row, found, slip) => {
			const asked: string[] = [];
			const hidden = hiddenBy(holding({ hidden: [TOOL, row] }), {
				kind: (path) => {
					asked.push(path);
					return path.endsWith("shoal") ? found : undefined;
				},
			});

			expect({ hidden, asked }).toEqual({
				hidden: {
					refused: `row 2 of the places this machine hides of its own ${slip} (${PATH}), so the fence would hide nothing there and nothing fenced runs. Mend the row's closing stroke, or where the row is as meant, take away what lies at its place. No fenced session can mend that file: a session outside the fence does. Sessions outside the fence run as they did.`,
					read: [TOOL, row],
				},
				asked: [`${HOME}/.local/state/tideline`, `${HOME}/.local/state/shoal`],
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

	// What stands at the config can't be told, as where a folder above
	// it can't be searched: it is judged as standing, so a link out is
	// refused rather than let by as leading to no config.
	it("refuse a link out of the settings where the config can't be told to stand", () => {
		const linked = `${HOME}/.config/pi`;
		const hidden = hiddenBy(empty(PATH), {
			links: {
				pointsTo: (path) => (path === linked ? "/srv/kestrel" : undefined),
				leads: (path) => path.replace(linked, "/srv/kestrel"),
				stands: () => true,
			},
		});

		expect(hidden).toEqual({
			refused: `a link on the way to this machine's package config ${LEADS_OUT} (${linked}), ${STRAYED_UNTOLD}`,
			read: [],
		});
	});

	// A command that makes a config where a link out leads, after the
	// links were judged and before the file was read, has its rows read
	// through that link: the links are judged again once it is read.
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
			read: [TOOL],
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

		const configOf = (at: string) =>
			join(at, ".config", "pi", "agentic-harness.pi", "config.json");

		beforeEach(() => {
			home = mkdtempSync(join(tmpdir(), "machine-hidden-"));
			mkdirSync(dirname(configOf(home)), { recursive: true });
		});

		afterEach(() => {
			vi.unstubAllEnvs();
			rmSync(home, { recursive: true, force: true });
		});

		/** Lay `rows` as the config of the config home `at`. */
		const naming = (at: string, rows: readonly unknown[]): void => {
			const config = join(at, "pi", "agentic-harness.pi", "config.json");
			mkdirSync(dirname(config), { recursive: true });
			writeFileSync(
				config,
				JSON.stringify({ sections: { workplace: { hidden: rows } } }),
			);
		};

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

		// The fence keeps the home's `.config` and not where a link in it
		// leads, so rows read through a link out of it are rows a fenced
		// command may have rewritten, with nothing to say they were.
		it.each([
			["the config itself", (at: string) => configOf(at)],
			["a folder above it", (at: string) => dirname(configOf(at))],
			["the home's settings folder", (at: string) => join(at, ".config")],
		])(
			"refuse where %s is a link out of the home's settings, though it names rows",
			(_what, linked) => {
				const kept = join(home, "osprey");
				naming(join(home, ".config"), [TOOL]);
				renameSync(linked(home), kept);
				symlinkSync(kept, linked(home));

				// The rows read past the link ride the refusal: they can
				// only add to what an unfenced copy is kept from.
				expect(machineHidden(home, { env: {} })).toEqual({
					refused: `a link on the way to this machine's package config ${LEADS_OUT} (${linked(home)}), ${STRAYED_UNTOLD}`,
					read: [TOOL],
				});
			},
		);

		// The line the fence keeps is the settings folder itself: a
		// folder beside it whose name opens the same way is outside it.
		it("refuse a link to a folder beside the settings whose name opens as theirs does", () => {
			const beside = join(home, ".config-osprey");
			naming(join(home, ".config"), [TOOL]);
			const linked = dirname(configOf(home));
			renameSync(linked, beside);
			symlinkSync(beside, linked);

			expect(machineHidden(home, { env: {} })).toEqual({
				refused: `a link on the way to this machine's package config ${LEADS_OUT} (${linked}), ${STRAYED_UNTOLD}`,
				read: [TOOL],
			});
		});

		// A link at pi's folder that points at the settings folder
		// itself leads to what the fence keeps, at its very edge.
		it("read through a link that points at the settings folder itself", () => {
			const settings = join(home, ".config");
			rmSync(join(settings, "pi"), { recursive: true, force: true });
			symlinkSync(settings, join(settings, "pi"));
			mkdirSync(join(settings, "agentic-harness.pi"));
			writeFileSync(
				join(settings, "agentic-harness.pi", "config.json"),
				JSON.stringify({ sections: { workplace: { hidden: [TOOL] } } }),
			);

			expect(machineHidden(home, { env: {} })).toEqual({
				places: [TOOL],
				from: configOf(home),
			});
		});

		// A link that comes back into the settings by way of a second
		// link rests on that one, which lies where a command may write
		// and could be led to any file in the settings that names no row.
		it("refuse a link that reaches the settings again through a second link", () => {
			const kept = join(home, ".config", "osprey");
			const between = join(home, "skiff");
			naming(join(home, ".config"), [TOOL]);
			renameSync(configOf(home), kept);
			symlinkSync(kept, between);
			symlinkSync(between, configOf(home));

			expect(machineHidden(home, { env: {} })).toEqual({
				refused: `a link on the way to this machine's package config ${SECOND_LINK} (${configOf(home)}), ${STRAYED_UNTOLD}`,
				read: [TOOL],
			});
		});

		// A home spelt through a link above it is the same home: a link
		// written from the spelling and one written from where it leads
		// point at the one place.
		it("read through a link within the settings of a home spelt through a link", () => {
			const spelt = `${home}-spelt`;
			symlinkSync(home, spelt);
			try {
				const kept = join(spelt, ".config", "osprey");
				naming(join(home, ".config"), [TOOL]);
				renameSync(configOf(home), join(home, ".config", "osprey"));
				symlinkSync(kept, configOf(home));

				expect(machineHidden(spelt, { env: {} })).toEqual({
					places: [TOOL],
					from: configOf(spelt),
				});
			} finally {
				rmSync(spelt, { force: true });
			}
		});

		// A config that names none may be one a command took the rows
		// out of, so what it says isn't asked.
		it("refuse a config reached through a link out of the home's settings, though it names no rows", () => {
			const kept = join(home, "osprey");
			writeFileSync(configOf(home), "{}");
			renameSync(join(home, ".config"), kept);
			symlinkSync(kept, join(home, ".config"));

			const hidden = machineHidden(home, { env: {} });

			expect(hidden).toEqual({
				refused: `a link on the way to this machine's package config ${LEADS_OUT} (${join(home, ".config")}), ${STRAYED_UNTOLD}`,
				read: [],
			});
		});

		// A home whose settings are a link, as a Mac's may be, with no
		// config where it leads: there are no rows to take away, so it
		// names none as any home with no config does.
		it("are none where the home's settings are a link out and no config lies where it leads", () => {
			const kept = join(home, "osprey");
			rmSync(configOf(home), { force: true });
			renameSync(join(home, ".config"), kept);
			symlinkSync(kept, join(home, ".config"));

			expect(machineHidden(home, { env: {} })).toEqual({
				places: [],
				from: configOf(home),
			});
		});

		// A link that stays within the settings leads to what the fence
		// keeps, so its rows are the machine's as any are.
		it.each([
			["the config itself", (at: string) => configOf(at)],
			["a folder above it", (at: string) => dirname(configOf(at))],
		])(
			"read through where %s is a link that stays within the home's settings",
			(_what, linked) => {
				const kept = join(home, ".config", "osprey");
				naming(join(home, ".config"), [TOOL]);
				renameSync(linked(home), kept);
				symlinkSync(kept, linked(home));

				expect(machineHidden(home, { env: {} })).toEqual({
					places: [TOOL],
					from: configOf(home),
				});
			},
		);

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

describe("Docker's settings, emptied when they hold a credential", () => {
	const home = "/home/someone";
	const holds = (settings: unknown) =>
		dockerHoldsCredentials(home, (path) =>
			path === `${home}/${DOCKER_CONFIG}`
				? JSON.stringify(settings)
				: undefined,
		);

	it("holds to a registry's login and to a keychain helper", () => {
		const login = { auths: { "ghcr.io": { auth: "bm90LWEtbG9naW4=" } } };
		const token = { auths: { "x.example": { identitytoken: "not-a-token" } } };
		expect(holds(login), "a registry's login").toBe(true);
		expect(holds(token), "an identity token").toBe(true);
		expect(holds({ credsStore: "osxkeychain" }), "the keychain's helper").toBe(
			true,
		);
	});

	it("lets through settings naming only per-registry helpers, or no login", () => {
		const helpers = {
			auths: { "ghcr.io": {} },
			credHelpers: { "gcr.io": "gcloud" },
		};
		expect(holds(helpers), "per-registry helpers only").toBe(false);
		expect(holds({ credsStore: "" }), "an empty helper").toBe(false);
	});

	it("holds to logins however their names are cased, and to headers sent everywhere", () => {
		const cased = { Auths: { "ghcr.io": { Auth: "bm90LWEtbG9naW4=" } } };
		const store = { CredsStore: "desktop" };
		const headers = { HttpHeaders: { Authorization: "Bearer not-a-token" } };
		expect(holds(cased), "a login cased otherwise").toBe(true);
		expect(holds(store), "a helper cased otherwise").toBe(true);
		expect(holds(headers), "headers").toBe(true);
		expect(holds({ HttpHeaders: {} }), "no headers").toBe(false);
	});

	it("holds to a proxy's address carrying a login, but not to a plain one", () => {
		const login = {
			proxies: {
				default: {
					httpProxy: "http://someone:not-a-password@proxy.example:3128",
				},
			},
		};
		const plain = {
			proxies: { default: { httpProxy: "http://proxy.example:3128" } },
		};
		expect(holds(login), "a proxy's login").toBe(true);
		expect(holds(plain), "a plain proxy").toBe(false);
	});

	it("holds to settings that aren't an object", () => {
		expect(holds(["not", "settings"]), "a list").toBe(true);
		expect(holds("settings"), "a string").toBe(true);
	});

	it("empties the settings file, through a link to it, and nothing else", () => {
		const home = "/home/someone";
		const at = `${home}/${DOCKER_CONFIG}`;
		const disk = (kinds: Record<string, "file" | "folder" | "link">): Disk => ({
			kind: (path) => kinds[path],
			entries: () => [],
			real: () => "/store/docker-config.json",
		});

		expect(dockerArgs(home, disk({ [at]: "file" }))).toEqual([
			"--ro-bind",
			"/dev/null",
			at,
		]);
		expect(
			dockerArgs(
				home,
				disk({ [at]: "link", "/store/docker-config.json": "file" }),
			),
		).toEqual(["--ro-bind", "/dev/null", "/store/docker-config.json"]);
		expect(dockerArgs(home, disk({ [at]: "folder" }))).toEqual([]);
		expect(dockerArgs(home, disk({}))).toEqual([]);
	});

	it("holds to settings it can't read, and lets through none at all", () => {
		const unparsed = dockerHoldsCredentials(home, () => "{ not json");
		const none = dockerHoldsCredentials(home, () => undefined);
		expect(unparsed, "unparseable settings").toBe(true);
		expect(none, "no settings").toBe(false);
	});
});

describe("the key files the fence hides beside the rest", () => {
	it("names gpg's secret keys, Docker's older logins and its TLS keys", () => {
		for (const key of [
			".gnupg/private-keys-v1.d/",
			".gnupg/secring.gpg",
			".dockercfg",
			".docker/key.pem",
			".docker/contexts/tls/",
		]) {
			expect(HIDDEN, key).toContain(key);
		}
	});

	it("names the shell's history, where a pasted token lingers", () => {
		for (const history of [
			".zsh_history",
			".zsh_sessions/",
			".bash_history",
			".local/share/zsh/",
		]) {
			expect(HIDDEN, history).toContain(history);
		}
	});

	it("names what the person typed at the portal's line and sought there, where a pasted token lingers as in a shell's history", () => {
		for (const typed of [
			".local/state/portal/history/",
			".local/state/portal/searches/",
		]) {
			expect(HIDDEN, typed).toContain(typed);
		}
	});

	it("names the other shells' and consoles' history, where a pasted token lingers too", () => {
		for (const history of [
			".histfile",
			".local/state/zsh/",
			".local/share/fish/fish_history",
			".python_history",
			".node_repl_history",
			".psql_history",
			".mysql_history",
			".sqlite_history",
			".irb_history",
		]) {
			expect(HIDDEN, history).toContain(history);
		}
	});
});
