/**
 * A machine's rows held against what the fence itself lays under the
 * home folder: a row that is, or lies above, an entry the fence keeps
 * read-only or a folder the fence works in would empty the fence's own
 * mounts, or the session's work, and say nothing, so it is refused in
 * words as the rows are read. A row below such a place is the ordinary
 * one and is taken. The rows' reading itself is fence-hidden.test.ts's.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	FENCE_HIDDEN,
	type MachineAsk,
	machineHidden,
} from "../../../../lib/internal/fence/fence-hidden.ts";
import {
	broadRow,
	fencesOwn,
	type OwnPlace,
} from "../../../../lib/internal/fence/fence-hidden-broad.ts";
import {
	FENCE_FOLDER,
	READ_ONLY,
} from "../../../../lib/internal/fence/fence-read-only.ts";
import {
	questSharesRoot,
	questTempsRoot,
	questWorkspacesRoot,
} from "../../../../lib/internal/quest/workspace/workspace-root.ts";
import { cutTreeDir } from "../../../../lib/internal/work-records.ts";
import { namingRows, outside } from "./support/hidden-words.ts";

const HOME = "/home/someone";
const PATH = `${HOME}/.config/pi/agentic-harness.pi/config.json`;

/** Who mends a row, which ends each refusal of one. */
const OUTSIDE = outside("row");

/** What mends a row over a place the fence lays where it always is. */
const MENDED = `Take the row out, and where something below it is to be hidden, name that place in a row of its own. ${OUTSIDE}`;

/** What mends a row over a folder a setting of pi's puts there. */
const mendedOr = (set: string) =>
	`Take the row out, or start pi with ${set} naming a folder outside the row's place, and where something below the row is to be hidden, name that place in a row of its own. ${OUTSIDE}`;

const KEPT = "an entry the fence keeps read-only and lays itself";
const SCRATCH: Omit<OwnPlace, "at"> = {
	what: "where the hyphae's scratch folders lie",
	set: "PI_QUEST_WORKSPACES or XDG_CACHE_HOME",
};
const SHARES: Omit<OwnPlace, "at"> = {
	what: "where the hyphae's shared folders lie",
	set: "XDG_CACHE_HOME",
};
const TREES: Omit<OwnPlace, "at"> = {
	what: "where the work broker cuts its trees",
	set: "PI_WORK_ROOT or XDG_STATE_HOME",
};

/** The fence's folders on the made-up machine, beside the entries it keeps read-only. */
const OWN: readonly OwnPlace[] = [
	...READ_ONLY.map((entry) => ({ at: `${HOME}/${entry}`, what: KEPT })),
	{
		at: `${HOME}/.cache/pi-fence`,
		what: "where the fence keeps its commands' own state",
	},
	{ at: `${HOME}/.cache/pi/shoal/quest-workspace`, ...SCRATCH },
	{ at: `${HOME}/.cache/pi/shoal/quest-shares`, ...SHARES },
	{ at: `${HOME}/.local/state/pi/shoal/work/trees`, ...TREES },
];

/** A made-up machine naming `rows`, on a disk that holds none of their places. */
const naming = (rows: readonly { home: string }[]): MachineAsk => ({
	...namingRows(PATH, rows),
	kind: () => undefined,
	spelt: (path) => path,
});

/** What that machine hides, the fence laying `OWN` unless `ask` says otherwise. */
const hiddenBy = (rows: readonly { home: string }[], ask: MachineAsk = {}) =>
	machineHidden(HOME, { ...naming(rows), own: () => OWN, ...ask });

afterEach(() => vi.unstubAllEnvs());

describe("a machine's rows held against what the fence itself lays", () => {
	it.each([
		[
			"an entry the fence keeps read-only",
			".docker/",
			`names ${HOME}/.docker, ${KEPT}`,
			MENDED,
		],
		[
			"a file the fence keeps read-only",
			".npmrc",
			`names ${HOME}/.npmrc, ${KEPT}`,
			MENDED,
		],
		[
			"a folder above such an entry",
			".local/share/",
			`lies above ${HOME}/.local/share/dbus-1, ${KEPT}`,
			MENDED,
		],
		[
			"a folder above such an entry, written without its stroke",
			".local/share",
			`lies above ${HOME}/.local/share/dbus-1, ${KEPT}`,
			MENDED,
		],
		[
			"the fence's own folder",
			".cache/pi-fence/",
			`names ${HOME}/.cache/pi-fence, where the fence keeps its commands' own state`,
			MENDED,
		],
		[
			"a folder above the hyphae's scratch folders",
			".cache/pi/",
			`lies above ${HOME}/.cache/pi/shoal/quest-workspace, where the hyphae's scratch folders lie`,
			mendedOr("PI_QUEST_WORKSPACES or XDG_CACHE_HOME"),
		],
		[
			"the hyphae's shared folders alone",
			".cache/pi/shoal/quest-shares/",
			`names ${HOME}/.cache/pi/shoal/quest-shares, where the hyphae's shared folders lie`,
			mendedOr("XDG_CACHE_HOME"),
		],
		[
			"a folder below a read-only entry and above the work trees",
			".local/state/pi/shoal/work/",
			`lies above ${HOME}/.local/state/pi/shoal/work/trees, where the work broker cuts its trees`,
			mendedOr("PI_WORK_ROOT or XDG_STATE_HOME"),
		],
	])(
		"refuse a row naming %s, by its number, the place and what mends it",
		(_what, home, said, mended) => {
			const rows = [{ home: ".local/state/kestrel/" }, { home }];

			expect(hiddenBy(rows)).toEqual({
				refused: `row 2 of the places this machine hides of its own ${said} (${PATH}), so the fence would empty what it keeps or lays there itself and nothing fenced runs. ${mended}`,
				read: rows,
			});
		},
	);

	// The ordinary rows: a place of a tool's own, and one below an entry
	// the fence keeps read-only, which is where a tool's logins lie. A
	// name that only opens as an entry's does, or that an entry's only
	// opens as, is another place.
	it.each([
		[".local/state/kestrel/"],
		[".local/state/pi/tideline/aside/"],
		[".config/tern/token"],
		[".dockerfiles/"],
		[".dock/"],
		[".local/state/nixos/"],
		[".cache/pi-fences/"],
		[".cache/pi-fenc/"],
		[".local/state/pi/shoal/work/trees-kept/"],
		[".local/state/pi/shoal/work/tree/"],
	])("take a row naming %s, which the fence lays nothing in", (home) => {
		const rows = [{ home }];

		expect(hiddenBy(rows)).toEqual({ places: rows, from: PATH });
	});

	// The broad row is refused before the disk is asked of it: what
	// lies at its place is the fence's, and no command the refusal named
	// should take that away.
	it.each([
		[".docker", `names ${HOME}/.docker, an entry`],
		[".local/share", `lies above ${HOME}/.local/share/dbus-1, an entry`],
	])(
		"refuse the broad row %s before the disk is held against it",
		(home, said) => {
			const rows = [{ home }];

			const hidden = hiddenBy(rows, { kind: () => "folder" });

			expect(hidden).toEqual({
				refused: expect.stringContaining(said),
				read: rows,
			});
			expect("refused" in hidden && hidden.refused).not.toContain("rmdir");
		},
	);

	// A home reached through a link names its places two ways, and a
	// folder the fence works in may be named by either: the row is held
	// against it from the home as named and as its link leads.
	it.each([
		["as its link leads", "/disk/someone"],
		["as named", HOME],
	])(
		"refuse a row above a folder of the fence's named from the home %s",
		(_how, from) => {
			const rows = [{ home: ".cache/" }];

			expect(
				hiddenBy(rows, {
					own: () => [{ at: `${from}/.cache/skiff`, what: "where skiff lies" }],
					followed: (path) => (path === HOME ? "/disk/someone" : path),
				}),
			).toEqual({
				refused: expect.stringContaining(
					`lies above ${from}/.cache/skiff, where skiff lies`,
				),
				read: rows,
			});
		},
	);

	// A fenced command can lay a link where it may write, the fence's
	// own folder among them. Only the home's own link is followed, so no
	// link a command lays turns a sound row into a broad one: a link at a
	// row's place is the disk's to refuse, by the link.
	it("take a sound row though a link at a folder of the fence's leads to its place", () => {
		const rows = [{ home: ".local/state/kestrel/" }];

		expect(
			hiddenBy(rows, {
				followed: (path) =>
					path.replace(
						`${HOME}/.cache/pi-fence`,
						`${HOME}/.local/state/kestrel`,
					),
			}),
		).toEqual({ places: rows, from: PATH });
	});

	it("leave to the disk a row whose own place is a link leading to an entry", () => {
		const rows = [{ home: ".local/state/kestrel/token" }];
		const place = `${HOME}/.local/state/kestrel/token`;

		const hidden = hiddenBy(rows, {
			kind: (path) => (path === place ? "link" : "folder"),
			followed: (path) => path.replace(place, `${HOME}/.docker`),
		});

		expect(hidden).toEqual({
			refused: expect.stringContaining("is a link on the disk"),
			read: rows,
		});
		expect("refused" in hidden && hidden.refused).not.toContain(".docker");
	});

	it("say nothing of rows that are none", () => {
		expect(broadRow([], [HOME], OWN)).toBeUndefined();
	});

	// A machine that names no rows asks nothing of where the fence's
	// folders lie, which is read from the disk on some machines.
	it("ask nothing of the fence's places where a machine names no rows", () => {
		const own = vi.fn(() => OWN);

		expect(hiddenBy([], { own })).toEqual({ places: [], from: PATH });
		expect(own).not.toHaveBeenCalled();
	});
});

describe("what the fence itself lays under a home", () => {
	/** Put the folders pi's settings place under the made-up home. */
	const underHome = () => {
		vi.stubEnv("XDG_CACHE_HOME", `${HOME}/.cache`);
		vi.stubEnv("XDG_STATE_HOME", `${HOME}/.local/state`);
		vi.stubEnv("PI_QUEST_WORKSPACES", "");
		vi.stubEnv("PI_WORK_ROOT", `${HOME}/.local/state/pi/shoal/work`);
	};

	it("is each entry it keeps read-only, its own folder, the hyphae's folders and the work trees, each said as a refusal says it", () => {
		expect(fencesOwn(HOME)).toEqual([
			...READ_ONLY.map((entry) => ({ at: join(HOME, entry), what: KEPT })),
			{
				at: join(HOME, FENCE_FOLDER),
				what: "where the fence keeps its commands' own state",
			},
			{ at: questWorkspacesRoot(), ...SCRATCH },
			{ at: questSharesRoot(), ...SHARES },
			{ at: cutTreeDir(), ...TREES },
		]);
	});

	// A room names a store for its quests' scratches, so their temporary
	// folders lie apart, under the cache: a row over that folder would
	// empty every quest's TMPDIR, so it is held as the scratches' is.
	it("holds the hyphae's temporary folders too, where a store is named for the scratches", () => {
		underHome();
		vi.stubEnv("PI_QUEST_WORKSPACES", "/store/quest-workspace");
		const temps = questTempsRoot();

		expect(temps?.startsWith(`${HOME}/.cache/`), temps).toBe(true);
		expect(fencesOwn(HOME)).toContainEqual({
			at: temps,
			what: "where the hyphae's temporary folders lie",
			set: "XDG_CACHE_HOME",
		});
		expect(machineHidden(HOME, naming([{ home: ".cache/pi/" }]))).toEqual({
			refused: expect.stringContaining(
				`lies above ${temps}, where the hyphae's temporary folders lie`,
			),
			read: [{ home: ".cache/pi/" }],
		});
	});

	// Asked of the list as it is, with no laying handed: a machine's row
	// is held against the fence's real entries, and against the folders
	// this process's settings place.
	it("is what a machine's rows are held against where none is handed", () => {
		underHome();
		const entry = [{ home: ".config/" }];
		const cache = [{ home: ".cache/pi/" }];

		expect(machineHidden(HOME, naming(entry))).toEqual({
			refused: expect.stringContaining(`names ${HOME}/.config, ${KEPT}`),
			read: entry,
		});
		expect(machineHidden(HOME, naming(cache))).toEqual({
			refused: expect.stringContaining(
				`lies above ${questWorkspacesRoot()}, where the hyphae's scratch folders lie`,
			),
			read: cache,
		});
	});

	// The package's own list is laid the same way, after the fence's
	// binds, so an entry of it that named such a place would empty it on
	// every machine. Held with the settings' folders under the made-up
	// home, where they lie on a machine that sets none.
	it("holds no entry of the package's own list", () => {
		underHome();
		const places = FENCE_HIDDEN.home.map((home) => ({ home }));
		const own = fencesOwn(HOME);

		expect(
			own.slice(-3).map((one) => one.at.startsWith(`${HOME}/`)),
			"the settings' folders lie under the home held",
		).toEqual([true, true, true]);
		expect(broadRow(places, [HOME], own)).toBeUndefined();
	});
});
