/**
 * A machine's rows held against what the fence itself lays under the
 * home folder: a row that is, or lies above, an entry the fence keeps
 * read-only or a folder the fence works in would empty the fence's own
 * mounts, or the session's work, and say nothing, so it is refused in
 * words as the rows are read. A row below such a place is the ordinary
 * one and is taken. The rows' reading itself is fence-hidden.test.ts's.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	FENCE_HIDDEN,
	type MachineAsk,
	machineHidden,
} from "../../../../lib/internal/fence/fence-hidden.ts";
import {
	broadRow,
	fencesOwn,
} from "../../../../lib/internal/fence/fence-hidden-broad.ts";
import {
	FENCE_FOLDER,
	READ_ONLY,
} from "../../../../lib/internal/fence/fence-read-only.ts";
import {
	questSharesRoot,
	questWorkspacesRoot,
} from "../../../../lib/internal/quest/workspace/workspace-root.ts";
import { cutTreeDir } from "../../../../lib/internal/work-records.ts";

const HOME = "/home/someone";
const PATH = `${HOME}/.config/pi/agentic-harness.pi/config.json`;

/** What ends each refusal of a row: its mend, and who makes it. */
const MENDED =
	"Take the row out, and where something below it is to be hidden, name that place in a row of its own. No fenced session can mend that row: a session outside the fence does. Sessions outside the fence run as they did.";

/** The fence's folders on the made-up machine, beside the entries it keeps read-only. */
const OWN = [
	...READ_ONLY.map((entry) => ({
		at: `${HOME}/${entry}`,
		what: "an entry the fence keeps read-only and lays itself",
	})),
	{
		at: `${HOME}/.cache/pi-fence`,
		what: "where the fence keeps its commands' own state",
	},
	{
		at: `${HOME}/.cache/pi/shoal/quest-workspace`,
		what: "where the quests' scratch folders lie",
	},
	{
		at: `${HOME}/.cache/pi/shoal/quest-shares`,
		what: "where the quests' shared folders lie",
	},
	{
		at: `${HOME}/.local/state/pi/shoal/work/trees`,
		what: "where the work broker cuts its trees",
	},
];

/** A made-up machine naming `rows`, on a disk that holds none of their places. */
const naming = (rows: readonly { home: string }[]): MachineAsk => ({
	load: (): ConfigLoadResult => ({
		ok: true,
		path: PATH,
		config: { version: 1, sections: { workplace: { hidden: rows } } },
	}),
	links: {
		pointsTo: () => undefined,
		leads: (path) => path,
		stands: () => true,
	},
	env: {},
	kind: () => undefined,
	spelt: (path) => path,
	followed: (path) => path,
});

/** What that machine hides, the fence laying `OWN` unless `ask` says otherwise. */
const hiddenBy = (rows: readonly { home: string }[], ask: MachineAsk = {}) =>
	machineHidden(HOME, { ...naming(rows), own: () => OWN, ...ask });

describe("a machine's rows held against what the fence itself lays", () => {
	it.each([
		[
			"an entry the fence keeps read-only",
			".docker/",
			`names ${HOME}/.docker, an entry the fence keeps read-only and lays itself`,
		],
		[
			"a file the fence keeps read-only",
			".npmrc",
			`names ${HOME}/.npmrc, an entry the fence keeps read-only and lays itself`,
		],
		[
			"a folder above such an entry",
			".local/share/",
			`lies above ${HOME}/.local/share/dbus-1, an entry the fence keeps read-only and lays itself`,
		],
		[
			"the fence's own folder",
			".cache/pi-fence/",
			`names ${HOME}/.cache/pi-fence, where the fence keeps its commands' own state`,
		],
		[
			"a folder above the quests' scratch folders",
			".cache/pi/",
			`lies above ${HOME}/.cache/pi/shoal/quest-workspace, where the quests' scratch folders lie`,
		],
		[
			"a folder above the quests' shared folders alone",
			".cache/pi/shoal/quest-shares/",
			`names ${HOME}/.cache/pi/shoal/quest-shares, where the quests' shared folders lie`,
		],
		[
			"a folder below a read-only entry and above the work trees",
			".local/state/pi/shoal/work/",
			`lies above ${HOME}/.local/state/pi/shoal/work/trees, where the work broker cuts its trees`,
		],
	])(
		"refuse a row naming %s, by its number, the place and what mends it",
		(_what, home, said) => {
			const rows = [{ home: ".local/state/kestrel/" }, { home }];

			expect(hiddenBy(rows)).toEqual({
				refused: `row 2 of the places this machine hides of its own ${said} (${PATH}), so the fence would empty what it lays there itself and nothing fenced runs. ${MENDED}`,
				read: rows,
			});
		},
	);

	// The ordinary rows: a place of a tool's own, and one below an entry
	// the fence keeps read-only, which is where a tool's logins lie. A
	// name that only opens as an entry's does is another place.
	it.each([
		[".local/state/kestrel/"],
		[".local/state/pi/tideline/aside/"],
		[".config/tern/token"],
		[".dockerfiles/"],
		[".local/state/nixos/"],
		[".cache/pi-fences/"],
		[".local/state/pi/shoal/work/trees-kept/"],
	])("take a row naming %s, which the fence lays nothing in", (home) => {
		const rows = [{ home }];

		expect(hiddenBy(rows)).toEqual({ places: rows, from: PATH });
	});

	// A file row can't lie above anything: where its name is a folder's
	// above an entry, the disk settles it, by its closing stroke.
	it("leave to the disk a file row named as a folder above an entry is", () => {
		const rows = [{ home: ".local/share" }];

		expect(hiddenBy(rows)).toEqual({ places: rows, from: PATH });
		expect(
			hiddenBy(rows, { kind: () => "folder" }),
			"the folder standing there",
		).toEqual({
			refused: expect.stringContaining(
				'names a folder without its closing "/"',
			),
			read: rows,
		});
	});

	// The broad row is refused before the disk is asked of it: what
	// lies at its place is the fence's, and no command the refusal named
	// should take that away.
	it("refuse a broad row before the disk is held against it", () => {
		const rows = [{ home: ".docker" }];

		const hidden = hiddenBy(rows, { kind: () => "folder" });

		expect(hidden).toEqual({
			refused: expect.stringContaining(`names ${HOME}/.docker, an entry`),
			read: rows,
		});
		expect("refused" in hidden && hidden.refused).not.toContain("rmdir");
	});

	// A home reached through a link names its places two ways, and the
	// folders the fence works in may be named by either: the row is held
	// against them as each really lies.
	it("refuse a row above a folder of the fence's named past the home's link", () => {
		const real = "/disk/someone";
		const rows = [{ home: ".cache/" }];

		expect(
			hiddenBy(rows, {
				own: () => [{ at: `${real}/.cache/skiff`, what: "where skiff lies" }],
				followed: (path) => path.replace(HOME, real),
			}),
		).toEqual({
			refused: expect.stringContaining(
				`lies above ${real}/.cache/skiff, where skiff lies`,
			),
			read: rows,
		});
		expect(
			hiddenBy(rows, {
				own: () => [{ at: "/led/skiff", what: "where skiff lies" }],
				followed: (path) => path.replace("/led", `${HOME}/.cache`),
			}),
			"a folder of the fence's that a link leads under the row",
		).toEqual({
			refused: expect.stringContaining(
				"lies above /led/skiff, where skiff lies",
			),
			read: rows,
		});
	});

	it("say nothing of rows that are none", () => {
		expect(broadRow([], HOME, OWN, (path) => path)).toBeUndefined();
	});
});

describe("what the fence itself lays under a home", () => {
	it("is each entry it keeps read-only, its own folder, the quests' folders and the work trees", () => {
		const own = fencesOwn(HOME).map((one) => one.at);

		expect(own).toEqual([
			...READ_ONLY.map((entry) => join(HOME, entry)),
			join(HOME, FENCE_FOLDER),
			questWorkspacesRoot(),
			questSharesRoot(),
			cutTreeDir(),
		]);
	});

	// Asked of the list as it is, with no laying handed: a machine's row
	// is held against the fence's real entries.
	it("is what a machine's rows are held against where none is handed", () => {
		const rows = [{ home: ".config/" }];

		expect(machineHidden(HOME, naming(rows))).toEqual({
			refused: expect.stringContaining(
				`names ${HOME}/.config, an entry the fence keeps read-only and lays itself`,
			),
			read: rows,
		});
	});

	// The package's own list is laid the same way, after the fence's
	// binds, so an entry of it that named such a place would empty it on
	// every machine.
	it("holds no entry of the package's own list", () => {
		const places = FENCE_HIDDEN.home.map((home) => ({ home }));

		expect(
			broadRow(places, HOME, fencesOwn(HOME), (path) => path),
		).toBeUndefined();
	});
});
