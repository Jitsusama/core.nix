/**
 * The home folder held by every name the machine's mount table gives
 * it: on a made-up table where the home is a second mount of a disk
 * mounted whole elsewhere, each mount the fence lays in the home is
 * laid again by the other name, no more and no less, and pi's file
 * tools judge a path by the other name as the home's own.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	type FencePlace,
	fenceArgs,
} from "../../../../lib/internal/fence/fence.ts";
import { DISK, type Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import {
	byHomeName,
	heldByEachName,
	otherHomeNames,
} from "../../../../lib/internal/fence/fence-home-names.ts";
import { mountsOf } from "../../../../lib/internal/fence/fence-pins.ts";
import { fileToolRefusal } from "../../../../lib/internal/sandbox/sandbox-files.ts";
import { diskOf } from "./support/disk-of.ts";

const HOME = "/home/someone";

/** The home's name under the mount of the whole disk. */
const OTHER = "/volume/homes/someone";

/** A mount table's line, as Linux writes one. */
const line = (id: number, device: string, root: string, at: string) =>
	`${id} 20 ${device} ${root} ${at} rw,noatime - ext4 /dev/disk rw`;

/**
 * A table where one disk is mounted whole at `/volume` and its folder
 * of the home at the home's own name, beside the machine's own disk.
 */
const TABLE = [
	line(21, "8:1", "/", "/"),
	line(30, "8:16", "/", "/volume"),
	line(31, "8:16", "/homes/someone", HOME),
].join("\n");

/** What the home holds in every case, as paths from it. */
const HELD = [
	".cache/other/",
	".config/git/config",
	".gitconfig",
	".keys/id",
	".local/share/other/",
	".local/state/pi/agentic-harness.pi/",
	".token",
	"work/notes.md",
];

/** What the fence hides in the home in every case. */
const HIDDEN = [".token", ".keys/"];

/**
 * A disk whose table is `table`, holding `HELD` by the home's name and,
 * but for `lacking`, by the other: one folder by both, so each path is
 * the same file by either unless `apart` says the other name is
 * another folder.
 */
function twiceNamed(
	given: {
		readonly table?: string;
		readonly lacking?: readonly string[];
		readonly apart?: boolean;
	} = {},
): Disk {
	const { table = TABLE, lacking = [], apart = false } = given;
	const disk = diskOf([
		...HELD.map((path) => `${HOME}/${path}`),
		...HELD.filter((path) => !lacking.includes(path)).map(
			(path) => `${OTHER}/${path}`,
		),
	]);
	return {
		...disk,
		mounts: () => table,
		identity: (path) =>
			disk.kind(path) === undefined
				? undefined
				: apart
					? path
					: byHomeName(path, HOME, [OTHER]),
	};
}

/** The place every case fences, standing in the home's browsed `work`. */
const PLACE: FencePlace = {
	home: HOME,
	runtimeDir: undefined,
	cwd: `${HOME}/work`,
	hidden: HIDDEN,
	tempCaches: [],
	compileRoots: [],
};

/**
 * What `args` mount at or in `top`, each as its option, its source and
 * where it lands, read from `top`: a source in `top` too is read from
 * it, so two names' mounts compare.
 */
function laidIn(args: readonly string[], top: string): string[][] {
	const from = (path: string | undefined) =>
		path === undefined
			? ""
			: path === top || path.startsWith(`${top}/`)
				? `~${path.slice(top.length)}`
				: path;
	return mountsOf(args)
		.filter(
			({ to }) => to !== undefined && (to === top || to.startsWith(`${top}/`)),
		)
		.map((mount) => [mount.option, from(mount.from), from(mount.to)]);
}

describe("the home by every name the mount table gives it", () => {
	it("is told its other name from the table, where that is the same folder", () => {
		expect(otherHomeNames(HOME, twiceNamed())).toEqual([OTHER]);
	});

	it("has no other name on a disk with no table, or one that names it once", () => {
		expect(otherHomeNames(HOME, diskOf([`${HOME}/`]))).toEqual([]);
		const once = [line(21, "8:1", "/", "/"), line(31, "8:16", "/", HOME)];
		expect(
			otherHomeNames(HOME, twiceNamed({ table: once.join("\n") })),
		).toEqual([]);
	});

	it("takes no name that is another folder, as one a later mount lies over", () => {
		expect(otherHomeNames(HOME, twiceNamed({ apart: true }))).toEqual([]);
	});

	it("lays every mount of the home again by the other name, in the same order", () => {
		const args = fenceArgs(PLACE, twiceNamed());
		const home = laidIn(args, HOME);
		expect(home).toContainEqual(["--ro-bind", "~", "~"]);
		expect(home).toContainEqual(["--bind", "~/.cache", "~/.cache"]);
		expect(home).toContainEqual(["--bind", "~/work", "~/work"]);
		expect(home).toContainEqual([
			"--ro-bind",
			"~/.local/state/pi",
			"~/.local/state/pi",
		]);
		expect(home).toContainEqual(["--ro-bind", "/dev/null", "~/.token"]);
		expect(home).toContainEqual(["--tmpfs", "", "~/.keys"]);
		expect(home).toContainEqual(["--remount-ro", "", "~/.keys"]);
		expect(laidIn(args, OTHER)).toEqual(home);
	});

	it("lays the other name's after all of the home's, so none lies over them", () => {
		const lands = mountsOf(fenceArgs(PLACE, twiceNamed())).map(
			({ to }) => to ?? "",
		);
		const last = lands.map((to) => to.startsWith(HOME)).lastIndexOf(true);
		const first = lands.findIndex((to) => to.startsWith(OTHER));
		expect(first).toBeGreaterThan(last);
	});

	it("lays nothing more where the home has one name", () => {
		const plain = diskOf(HELD.map((path) => `${HOME}/${path}`));
		const named = fenceArgs(PLACE, {
			...plain,
			mounts: () => [line(21, "8:1", "/", "/")].join("\n"),
			identity: (path) => path,
		});
		expect(named).toEqual(fenceArgs(PLACE, plain));
	});

	it("lays nothing at a name that is another folder", () => {
		const args = fenceArgs(PLACE, twiceNamed({ apart: true }));
		expect(laidIn(args, OTHER)).toEqual([]);
	});

	it("leaves out what the other name lacks, and its remount with it", () => {
		const disk = twiceNamed({ lacking: [".keys/id"] });
		const args = fenceArgs(PLACE, disk);
		const home = laidIn(args, HOME);
		expect(home).toContainEqual(["--remount-ro", "", "~/.keys"]);
		expect(laidIn(args, OTHER)).toEqual(
			home.filter(([, , to]) => to !== "~/.keys"),
		);
	});

	it("takes a mount's mode with it, and remounts only what it laid", () => {
		const args = [
			"--bind",
			"/",
			"/",
			"--perms",
			"0700",
			"--tmpfs",
			`${HOME}/.keys`,
			"--remount-ro",
			`${HOME}/.keys`,
			"--remount-ro",
			`${HOME}/.cache`,
		];
		expect(heldByEachName(args, HOME, twiceNamed())).toEqual([
			...args,
			"--perms",
			"0700",
			"--tmpfs",
			`${OTHER}/.keys`,
			"--remount-ro",
			`${OTHER}/.keys`,
		]);
	});

	it("lays a mount where a link leads it, and none a link leads out of the home", () => {
		const out = `${HOME}/src/project/.git/config`;
		const inside = `${HOME}/.profile/bin`;
		const leads: Record<string, string> = {
			[out]: "/volume/src/project/.git/config",
			[inside]: `${HOME}/.local/share/other/bin`,
		};
		const disk: Disk = {
			...twiceNamed(),
			kind: () => "folder",
			real: (path) => leads[path] ?? path,
		};
		const args = ["--ro-bind", out, out, "--ro-bind", inside, inside];
		const landed = `${OTHER}/.local/share/other/bin`;
		expect(heldByEachName(args, HOME, disk)).toEqual([
			...args,
			"--ro-bind",
			landed,
			landed,
		]);
	});

	it("lays a mount a link leads to the other name by every name, after that name's own", () => {
		const token = ".local/share/other/token";
		const disk: Disk = { ...twiceNamed(), kind: () => "folder" };
		// The home's own bind, then a hide laid where the hidden file's link
		// leads: the home by its other name.
		const args = [
			"--ro-bind",
			HOME,
			HOME,
			"--ro-bind",
			"/dev/null",
			`${OTHER}/${token}`,
		];
		const again = (name: string) => [
			"--ro-bind",
			name,
			name,
			"--ro-bind",
			"/dev/null",
			`${name}/${token}`,
		];
		expect(heldByEachName(args, HOME, disk)).toEqual([
			...args,
			...again(HOME),
			...again(OTHER),
		]);
	});

	it("lays no link again that is made outside the home, wherever the disk's leads", () => {
		// The fence makes the link in a folder of its own; on the disk the
		// same name is a link into the home, which the fence never follows.
		const link = "/run/user/1000/link";
		const disk: Disk = {
			...twiceNamed(),
			kind: () => "folder",
			real: (path) => (path === link ? `${HOME}/.cache/other` : path),
		};
		const args = ["--symlink", `${HOME}/.cache/other`, link];
		expect(heldByEachName(args, HOME, disk)).toEqual(args);
	});

	it("reads a mode as no mount, whatever folder its digits name", () => {
		// A home that holds the folder the cases run in, so a bare word
		// read as a path would lie in it.
		const here = process.cwd();
		const disk: Disk = {
			kind: () => "folder",
			entries: () => [],
			mounts: () =>
				[line(30, "8:16", "/", "/volume"), line(31, "8:16", "/h", here)].join(
					"\n",
				),
			identity: () => "one folder",
		};
		const args = ["--perms", "0700", "--tmpfs", "/run/elsewhere"];
		expect(otherHomeNames(here, disk)).toEqual(["/volume/h"]);
		expect(heldByEachName(args, here, disk)).toEqual(args);
	});

	it("reads the machine's own table, and a folder as itself alone", () => {
		const folder = mkdtempSync(join(tmpdir(), "home-names-disk-"));
		try {
			const inner = join(folder, "inner");
			mkdirSync(inner);
			expect(DISK.identity?.(folder)).toBe(DISK.identity?.(`${folder}/.`));
			expect(DISK.identity?.(inner)).not.toBe(DISK.identity?.(folder));
			expect(DISK.identity?.(join(folder, "absent"))).toBeUndefined();
			if (process.platform === "linux") {
				expect(DISK.mounts?.()).toMatch(/^\d+ \d+ \d+:\d+ \S+ \/ /m);
			}
		} finally {
			rmSync(folder, { recursive: true, force: true });
		}
	});

	it("reads a path by the other name as the home's, and no other path", () => {
		const read = (path: string) => byHomeName(path, HOME, [OTHER]);
		expect(read(`${OTHER}/.config/git/config`)).toBe(
			`${HOME}/.config/git/config`,
		);
		expect(read(OTHER)).toBe(HOME);
		expect(read(`${OTHER}/`)).toBe(HOME);
		expect(read("/volume//homes/someone/.config")).toBe(`${HOME}/.config`);
		expect(read(`${OTHER}-else/.config`)).toBe(`${OTHER}-else/.config`);
		expect(read("/volume/work/notes.md")).toBe("/volume/work/notes.md");
	});
});

/** What a case reads where the fence refuses nothing. */
const LET_THROUGH = "let through";

/** A file of the home's that the package's own list hides. */
const HISTORY = ".bash_history";

describe("pi's file tools, by the home's other name", () => {
	let base: string;
	let home: string;
	let other: string;

	/** Why the fence refuses `toolName` at `path`, or that it doesn't. */
	const refusal = (toolName: string, path: string) =>
		fileToolRefusal(
			{ toolName, input: { path } },
			{
				cwd: join(home, ".cache"),
				env: { PI_SANDBOX: "fence", XDG_RUNTIME_DIR: "/run/user/1000" },
				home,
				grants: () => ({ read: [], write: [] }),
				configHome: () => [],
				hidden: () => ({ places: [], from: join(home, ".config") }),
				homeNames: () => [other],
			},
		) ?? LET_THROUGH;

	beforeAll(() => {
		base = realpathSync(mkdtempSync(join(tmpdir(), "home-names-")));
		home = join(base, "home");
		// The other name stands for the same folder; only what a walk must
		// find there is laid in it.
		other = join(base, "volume", "homes", "someone");
		for (const top of [home, other]) {
			mkdirSync(join(top, ".config"), { recursive: true });
			mkdirSync(join(top, ".cache"));
			writeFileSync(join(top, HISTORY), "a line typed");
		}
	});
	afterAll(() => rmSync(base, { recursive: true, force: true }));

	it("refuses a write the home's name refuses", () => {
		expect(refusal("write", join(home, ".config", "settings.json"))).toContain(
			"didn't run",
		);
		expect(refusal("write", join(other, ".config", "settings.json"))).toContain(
			"didn't run",
		);
		expect(refusal("write", join(other, ".bashrc"))).toContain("didn't run");
	});

	it("lets through a write the home's name lets through", () => {
		expect(refusal("write", join(home, ".cache", "notes"))).toBe(LET_THROUGH);
		expect(refusal("write", join(other, ".cache", "notes"))).toBe(LET_THROUGH);
	});

	it("refuses a read of what the fence hides", () => {
		expect(refusal("read", join(home, HISTORY))).toContain("didn't run");
		expect(refusal("read", join(other, HISTORY))).toContain("didn't run");
	});

	it("follows a link from the name it is opened by", () => {
		// From the other name's folders this climbs to the disk's mount and
		// comes down on the hidden file; from the home's it leads nowhere.
		const climbs = join(other, ".cache", "climbs");
		symlinkSync("../../../homes/someone/.bash_history", climbs);
		expect(refusal("read", climbs)).toContain("didn't run");
		const settings = join(other, ".cache", "settings");
		symlinkSync("../../../homes/someone/.config/settings.json", settings);
		expect(refusal("write", settings)).toContain("didn't run");
	});

	it("refuses a read a link leads to what the fence hides by the other name", () => {
		const leads = join(home, ".cache", "leads");
		symlinkSync(join(other, HISTORY), leads);
		expect(refusal("read", leads)).toContain("didn't run");
	});

	it("refuses a read of a hidden file's own place by the other name", () => {
		// The hidden file is a link to a file of the home by its other name,
		// so the fence hides that place, spelt as the link spells it.
		const kept = join(other, ".cache", "registry");
		writeFileSync(kept, "a token");
		symlinkSync(kept, join(home, ".npmrc"));
		expect(refusal("read", join(home, ".npmrc"))).toContain("didn't run");
		expect(refusal("read", kept)).toContain("didn't run");
	});

	it("walks no folder that holds what the fence hides by that name", () => {
		expect(refusal("grep", join(base, "volume"))).toContain("didn't walk");
	});
});
