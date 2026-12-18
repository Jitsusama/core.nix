/**
 * What a machine's file keeps, under the strict profile: Landlock only
 * grants, so a folder strict writes that holds a kept path is read and
 * run, and written only beside the way to it; one that is or lies in a
 * kept path, as all a folder kept whole holds does, is not written at
 * all. pi's own file tools reach the same.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	fileReach,
	type SandboxPlace,
	strictRules,
} from "../../../../lib/internal/sandbox/strict-rules.ts";
import { offARoom } from "../../../support/room-disk.ts";
import { madeHome } from "./support/fenced-home.ts";

/** A landrun on `PATH` that this kernel lets lay Landlock's rules, or nothing. */
function workingLandrun(): string | undefined {
	const found = spawnSync("bash", ["-c", "command -v landrun"], {
		encoding: "utf8",
	}).stdout.trim();
	if (!found) return undefined;
	const tried = spawnSync(found, ["--rox", "/", "--env", "PATH", "--", "true"]);
	return tried.status === 0 ? found : undefined;
}

const landrun = workingLandrun();

describe("what a machine keeps, under the strict profile", () => {
	let top: string;
	let store: string;
	let trees: string;
	let settings: string;
	let views: string;
	let place: SandboxPlace;

	/** The paths the rules of `at` give under `flag`. */
	const given = (at: SandboxPlace, flag: string) =>
		strictRules(at)
			.filter(([rule]) => rule === flag)
			.map(([, path]) => path);

	beforeEach(() => {
		offARoom();
		top = madeHome("strict-keeps-");
		store = join(top, "store.git");
		trees = join(top, "trees");
		settings = join(trees, ".settings", "gitconfig");
		for (const folder of ["hooks", "info", "objects", "refs", "logs"]) {
			mkdirSync(join(store, folder), { recursive: true });
		}
		writeFileSync(join(store, "config"), "[core]\n\tbare = true\n");
		writeFileSync(join(store, "HEAD"), "ref: refs/heads/main\n");
		mkdirSync(join(trees, ".settings"), { recursive: true });
		mkdirSync(join(trees, "mine"));
		mkdirSync(join(trees, "theirs"));
		writeFileSync(settings, "[user]\n\tname = someone\n");
		writeFileSync(join(trees, ".settings", "other"), "");
		views = join(trees, "views");
		mkdirSync(join(views, "current"), { recursive: true });
		writeFileSync(join(views, "current", "asked.txt"), "a view\n");
		place = {
			home: join(top, "home"),
			env: { PI_SESSION_ID: "0a1b-session" },
			runtimeDir: "/run/user/1001",
			cwd: join(trees, "mine"),
			grants: { read: [], write: [] },
			keeps: { gitFolders: [store], files: [settings], folders: [views] },
		};
	});
	afterEach(() => {
		vi.restoreAllMocks();
		rmSync(top, { recursive: true, force: true });
	});

	it("writes a granted folder that holds a kept file only beside the way to it", () => {
		const granted = { ...place, grants: { read: [], write: [trees] } };
		const written = given(granted, "--rwx");
		expect(written).toEqual(
			expect.arrayContaining([
				join(trees, "mine"),
				join(trees, "theirs"),
				join(trees, ".settings", "other"),
			]),
		);
		for (const never of [trees, join(trees, ".settings"), settings]) {
			expect(written, never.slice(top.length)).not.toContain(never);
		}
		expect(given(granted, "--rox"), "read and run instead").toContain(trees);
	});

	it("writes a granted store but for what makes git run code", () => {
		const granted = { ...place, grants: { read: [], write: [store] } };
		const written = given(granted, "--rwx");
		expect(written).toEqual(
			expect.arrayContaining([
				join(store, "objects"),
				join(store, "refs"),
				join(store, "logs"),
				join(store, "HEAD"),
			]),
		);
		for (const never of [
			store,
			join(store, "config"),
			join(store, "hooks"),
			join(store, "info"),
		]) {
			expect(written, never.slice(top.length)).not.toContain(never);
		}
	});

	it("leaves a grant that holds nothing kept as the machine gave it", () => {
		const objects = join(store, "objects");
		const granted = { ...place, grants: { read: [], write: [objects] } };
		expect(given(granted, "--rwx")).toContain(objects);
	});

	it("writes nothing granted that is, or lies in, a kept path", () => {
		const hook = join(store, "hooks", "deeper");
		mkdirSync(hook);
		const granted = {
			...place,
			grants: { read: [], write: [settings, join(store, "hooks"), hook] },
		};
		const written = given(granted, "--rwx");
		for (const never of [settings, join(store, "hooks"), hook]) {
			expect(written, never.slice(top.length)).not.toContain(never);
		}
	});

	it("writes nothing in a folder kept whole, though the folder holding it is granted", () => {
		const granted = { ...place, grants: { read: [], write: [trees] } };
		const written = given(granted, "--rwx");
		expect(written).toContain(join(trees, "mine"));
		const inViews = written.filter(
			(path) => path === views || path.startsWith(`${views}/`),
		);
		expect(inViews).toEqual([]);
	});

	it("writes nothing granted, or stood in, that lies in a folder kept whole", () => {
		const current = join(views, "current");
		const granted = {
			...place,
			cwd: current,
			grants: { read: [], write: [views, current] },
		};
		const written = given(granted, "--rwx");
		for (const never of [views, current]) {
			expect(written, never.slice(top.length)).not.toContain(never);
		}
		// Kept is read and not written: a command there still reads the
		// folder it stands in, and runs what it holds.
		expect(given(granted, "--rox"), "read and run instead").toEqual(
			expect.arrayContaining([views, current]),
		);
	});

	it("splits the folder a command stands in where that holds a kept path", () => {
		const standing = { ...place, cwd: trees };
		const written = given(standing, "--rwx");
		expect(written).toContain(join(trees, "mine"));
		expect(written).not.toContain(trees);
		expect(written).not.toContain(settings);
	});

	it("judges a granted folder where its link leads, as Landlock grants it", () => {
		const alias = join(top, "alias");
		symlinkSync(trees, alias);
		const granted = { ...place, grants: { read: [], write: [alias] } };
		const written = given(granted, "--rwx");
		expect(written).toContain(join(trees, "mine"));
		for (const never of [alias, trees, settings]) {
			expect(written, never.slice(top.length)).not.toContain(never);
		}
	});

	it("leaves a device as it was granted", () => {
		const granted = { ...place, grants: { read: [], write: ["/dev/kvm"] } };
		expect(given(granted, "--rw")).toContain("/dev/kvm");
	});

	it("gives pi's own file tools no write to a kept path", () => {
		const granted = { ...place, grants: { read: [], write: [store, trees] } };
		const reach = fileReach(granted, "write");
		const reached = [
			join(store, "objects", "pack"),
			join(trees, "mine", "file"),
			join(store, "config"),
			join(store, "config.worktree"),
			join(store, "hooks", "pre-commit"),
			settings,
			join(views, "a-new-view"),
			join(views, "current", "asked.txt"),
		].filter((path) =>
			reach.some((at) => path === at || path.startsWith(`${at}/`)),
		);
		expect(reached).toEqual([
			join(store, "objects", "pack"),
			join(trees, "mine", "file"),
		]);
	});

	it.skipIf(landrun === undefined)(
		"is refused by a real Landlock, while what lies beside is written",
		() => {
			const granted = {
				...place,
				grants: { read: [], write: [store, trees] },
			};
			mkdirSync(place.home, { recursive: true });
			const rules = strictRules(granted)
				.filter(([flag]) => flag.startsWith("--r"))
				.flatMap(([flag, path]) => [flag, path]);
			const ran = (script: string) =>
				spawnSync(
					landrun ?? "landrun",
					[
						...rules,
						"--ignore-missing",
						"--env",
						"PATH",
						"--",
						"sh",
						"-c",
						script,
					],
					{ encoding: "utf8" },
				).status === 0
					? "passes"
					: "refused";
			expect(ran(`echo '[x]' >> ${store}/config`)).toBe("refused");
			// What sends git outside to settings elsewhere, and any new name.
			expect(ran(`echo /tmp > ${store}/commondir`)).toBe("refused");
			expect(ran(`touch ${store}/any-name`)).toBe("refused");
			expect(ran(`touch ${store}/hooks/pre-commit`)).toBe("refused");
			expect(ran(`touch ${store}/config.worktree`)).toBe("refused");
			expect(ran(`echo '[x]' >> ${settings}`)).toBe("refused");
			expect(ran(`mv ${trees}/.settings ${trees}/.aside`)).toBe("refused");
			expect(ran(`mv ${store}/hooks ${store}/hooks.aside`)).toBe("refused");
			expect(ran(`touch ${views}/planted`)).toBe("refused");
			expect(ran(`ln -s /elsewhere ${views}/tools`)).toBe("refused");
			expect(ran(`echo more >> ${views}/current/asked.txt`)).toBe("refused");
			expect(ran(`mv ${views} ${views}.aside`)).toBe("refused");
			expect(ran(`touch ${store}/objects/pack-1`)).toBe("passes");
			expect(ran(`touch ${trees}/mine/file`)).toBe("passes");
		},
	);
});
