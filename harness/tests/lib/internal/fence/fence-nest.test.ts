/**
 * The fence's nest (lib/internal/fence/fence-nest.ts): which programs it
 * runs outside Landlock, as the machine's config names them, how
 * pi-fence is asked for it, and how a strict run lays it only where
 * the machine's grants ask. Real runs through it
 * are tests/scripts/pi-fence-nest.test.ts's.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { NEVER_THROUGH } from "../../../../lib/internal/fence/fence.ts";
import {
	layNest,
	machineNestPrograms,
	NEST_HIDES,
	NEST_SOCKET_VARIABLE,
	nestAsked,
	nestedProgram,
	nestSocket,
} from "../../../../lib/internal/fence/fence-nest.ts";
import {
	AGENTS_NIX_DOOR,
	type NixDoorDisk,
	ROOM_NIX_DOOR,
} from "../../../../lib/internal/fence/fence-nix-door.ts";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import { NEST_TOLD_BEFORE } from "../../../../lib/internal/fence/nest-told-before.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { nestProgramWord } from "../../../../lib/internal/workplace/nest-programs.ts";

/**
 * Bubblewrap's words in a fence's text: from the file it reads them
 * from, where it is handed one, else from the text.
 */
function argsOf(text: string): string[] {
	const file = /--args \d+ \d+<'([^']+)'/.exec(text)?.[1];
	return file === undefined
		? text.split(" ").map((word) => word.replaceAll("'", ""))
		: readFileSync(file, "utf8").split("\0");
}

/** A store path's hash, as Nix spells one. */
const HASH = "0123456789abcdfghijklmnpqrsvwxyz";

/** A machine's fence, granting what `nest` says, so no case reads this machine's file. */
const laid = (nest: boolean) => ({
	kind: "fence" as const,
	bwrap: "/run/current-system/sw/bin/bwrap",
	landrun: "/run/current-system/sw/bin/landrun",
	grants: () => ({ read: [], write: [], ...(nest ? { nest } : {}) }),
});

/** The programs a machine's config names in these cases. */
const PROGRAMS = [{ bin: "skiff" }, { bin: "run", numbered: "ternPart" }];

/** Writes the config of the machine whose home is `home`, its workplace section holding `keys`. */
function tellConfig(home: string, keys: Record<string, unknown>): void {
	const path = packageConfigPath({}, home);
	mkdirSync(join(path, ".."), { recursive: true });
	writeFileSync(
		path,
		JSON.stringify({ version: 1, sections: { workplace: keys } }),
	);
}

describe("the programs a machine's nest runs", () => {
	let home: string;

	beforeAll(() => {
		home = realpathSync(mkdtempSync(join(tmpdir(), "nest-home-")));
	});

	afterAll(() => {
		rmSync(home, { recursive: true, force: true });
	});

	it("are those its config names, and no other", () => {
		tellConfig(home, { nestPrograms: PROGRAMS });
		expect(machineNestPrograms(home)).toEqual(PROGRAMS);
		tellConfig(home, { nestPrograms: [] });
		expect(machineNestPrograms(home)).toEqual([]);
	});

	// A machine made before the key keeps its config and takes each new
	// harness, so a silent config runs what the nest ran until then.
	it("are what the nest ran before, where its config is silent", () => {
		tellConfig(home, { changeHost: "tideline" });
		expect(machineNestPrograms(home)).toEqual(NEST_TOLD_BEFORE);
		rmSync(packageConfigPath({}, home));
		expect(machineNestPrograms(home)).toEqual(NEST_TOLD_BEFORE);
	});

	it("are none where its config tried to name them and can't be read", () => {
		tellConfig(home, { nestPrograms: [{ bin: "bin/skiff" }] });
		expect(machineNestPrograms(home)).toEqual([]);
		tellConfig(home, { nestProgram: PROGRAMS });
		expect(machineNestPrograms(home)).toEqual([]);
		writeFileSync(packageConfigPath({}, home), "{ not json");
		expect(machineNestPrograms(home)).toEqual([]);
	});
});

describe("the programs the nest runs", () => {
	let store: string;
	let outside: string;

	beforeAll(() => {
		const base = realpathSync(mkdtempSync(join(tmpdir(), "nest-")));
		store = join(base, "store");
		outside = join(base, "outside");
		for (const program of [
			`${HASH}-skiff-1.2/bin/skiff`,
			`${HASH}-shoal-ternPart3/bin/run`,
			`${HASH}-skiff-1.2/bin/other`,
			`${HASH}-shoal-checks/bin/run`,
		]) {
			mkdirSync(join(store, program, ".."), { recursive: true });
			writeFileSync(join(store, program), "#!/bin/sh\n", { mode: 0o755 });
		}
		mkdirSync(join(outside, "bin"), { recursive: true });
		writeFileSync(join(outside, "bin", "skiff"), "#!/bin/sh\n", {
			mode: 0o755,
		});
		symlinkSync(
			join(store, `${HASH}-skiff-1.2/bin/skiff`),
			join(outside, "linked"),
		);
	});

	afterAll(() => {
		rmSync(join(store, ".."), { recursive: true, force: true });
	});

	it("runs each program the machine names as the store has it", () => {
		for (const program of [
			`${HASH}-skiff-1.2/bin/skiff`,
			`${HASH}-shoal-ternPart3/bin/run`,
		]) {
			expect(nestedProgram(join(store, program), PROGRAMS, store)).toEqual({
				program: join(store, program),
			});
		}
	});

	it("runs a link to a named program as the store's own it leads to", () => {
		expect(nestedProgram(join(outside, "linked"), PROGRAMS, store)).toEqual({
			program: join(store, `${HASH}-skiff-1.2/bin/skiff`),
		});
	});

	it("refuses one of a named program's name outside the store, which runs only under Landlock", () => {
		const judged = nestedProgram(
			join(outside, "bin", "skiff"),
			PROGRAMS,
			store,
		);
		expect(judged).toHaveProperty("refused");
		expect(JSON.stringify(judged)).toContain("as Nix built them");
		expect(JSON.stringify(judged)).toContain(
			"only skiff or the run of a store path named ternPart and a number",
		);
	});

	it("refuses the store's other programs, a runner whose path isn't numbered among them", () => {
		for (const program of [
			`${HASH}-skiff-1.2/bin/other`,
			`${HASH}-shoal-checks/bin/run`,
		]) {
			expect(
				nestedProgram(join(store, program), PROGRAMS, store),
				program,
			).toHaveProperty("refused");
		}
	});

	it("refuses every program where the machine names none, saying so", () => {
		const judged = nestedProgram(
			join(store, `${HASH}-skiff-1.2/bin/skiff`),
			[],
			store,
		);
		expect(JSON.stringify(judged)).toContain(
			"the nest runs no program, since this machine's config names it none",
		);
	});

	it("refuses a program that isn't there", () => {
		expect(nestedProgram(join(store, "missing"), PROGRAMS, store)).toEqual({
			refused: `${join(store, "missing")} isn't there`,
		});
	});
});

describe("asking pi-fence for the nest", () => {
	it("takes the program after nest's --", () => {
		expect(nestAsked(["nest", "--", "skiff", "test", "--", "x"])).toEqual({
			nest: ["skiff", "test", "--", "x"],
		});
	});

	it("takes the runner's programs, each a --runs, in the order given", () => {
		expect(
			nestAsked([
				"nest-serve",
				"--socket",
				"/run/s",
				"--runs",
				"skiff",
				"--runs",
				"run@ternPart",
				"--",
				"bash",
			]),
		).toEqual({
			serve: { socket: "/run/s", programs: PROGRAMS, words: ["bash"] },
		});
	});

	it("takes the runner's socket, journal and store", () => {
		expect(
			nestAsked([
				"nest-serve",
				"--socket",
				"/run/s",
				"--journal-fd",
				"4",
				"--store",
				"/st",
				"--",
				"bash",
				"-c",
				"x",
			]),
		).toEqual({
			serve: {
				socket: "/run/s",
				journalFd: 4,
				store: "/st",
				programs: [],
				words: ["bash", "-c", "x"],
			},
		});
	});

	it("says what is wrong with asking it wrongly", () => {
		for (const [args, said] of [
			[["nest"], "no program follows --"],
			[["nest", "--x", "--", "skiff"], "nest takes no option"],
			[
				["nest-serve", "--socket", "/s", "--runs", "bin/skiff", "--", "b"],
				"--runs names no program",
			],
			[
				["nest-serve", "--socket", "/s", "--runs", "--", "b"],
				"--runs names no program",
			],
			[["nest-serve", "--", "bash"], "--socket is missing"],
			[
				["nest-serve", "--socket", "/s", "--journal-fd", "x", "--", "b"],
				"isn't a descriptor",
			],
			[
				["nest-serve", "--socket", "/s", "--socket", "/t", "--", "b"],
				"no option here",
			],
		] as const) {
			expect(JSON.stringify(nestAsked(args)), args.join(" ")).toContain(said);
		}
	});

	it("leaves every other asking to pi-fence's own", () => {
		expect(nestAsked(["--kind", "strict", "--", "nest"])).toBeUndefined();
	});
});

describe("a strict run laying the nest", () => {
	let own: string;
	let home: string;
	let work: string;
	let runtime: string;
	let journal: string;

	beforeAll(() => {
		own = realpathSync(mkdtempSync(join(tmpdir(), "nl-")));
		home = join(own, "home");
		work = join(home, "work");
		runtime = join(own, "run");
		journal = join(own, "state", "runs.jsonl");
		mkdirSync(work, { recursive: true });
		mkdirSync(runtime);
	});

	afterAll(() => {
		rmSync(own, { recursive: true, force: true });
	});

	const strict = (nest: boolean) =>
		fenceRunText(
			{ kind: "strict", folder: work, words: ["true"] },
			{
				env: { XDG_RUNTIME_DIR: runtime },
				home,
				sandbox: laid(nest),
				nest: { journal },
			},
		);

	it("lays none where the machine doesn't ask for it", () => {
		const made = strict(false);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		expect(made.text).not.toContain("nest-serve");
		expect(made.text).not.toContain(NEST_SOCKET_VARIABLE);
		expect(made.text).not.toContain(">>");
	});

	it("starts its runner before Landlock, journalling on a descriptor opened outside", () => {
		const made = strict(true);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const runner = made.text.indexOf("nest-serve");
		expect(runner, "the runner").toBeGreaterThan(-1);
		expect(made.text.indexOf("landrun"), "Landlock after it").toBeGreaterThan(
			runner,
		);
		expect(made.text.endsWith(` 4>>'${journal}' )`), made.text).toBe(true);
	});

	it("hands its runner the programs the home's config names, and none where it can't be read", () => {
		const runs = () => {
			const made = strict(true);
			if (!("text" in made)) throw new Error(JSON.stringify(made));
			// The runner's words sit quoted inside the fence's own text.
			const unquoted = made.text.replaceAll(/[\\']/g, "");
			return [...unquoted.matchAll(/--runs (\S+)/g)].map(([, word]) => word);
		};
		expect(runs(), "a silent config").toEqual(
			NEST_TOLD_BEFORE.map(nestProgramWord),
		);
		tellConfig(home, { nestPrograms: PROGRAMS });
		expect(runs(), "a config naming two").toEqual(["skiff", "run@ternPart"]);
		tellConfig(home, { nestPrograms: "skiff" });
		expect(runs(), "a config unread").toEqual([]);
		rmSync(packageConfigPath({}, home));
	});

	it("takes no door of the machine's, and hides each door's folder from a nested program", () => {
		const made = fenceRunText(
			{ kind: "strict", folder: work, words: ["true"] },
			{
				env: { XDG_RUNTIME_DIR: runtime },
				home,
				sandbox: {
					...laid(true),
					doors: () => [{ name: "relay", folder: "/run/relay-door" }],
				},
				// The relay's folder stands on no machine these cases run on.
				nest: { journal, standing: () => "folder" },
			},
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const args = argsOf(made.text);
		const following = (option: string) =>
			args.filter((_, at) => args[at - 1] === option);
		expect(following("--tmpfs"), "hidden whole").toContain("/run/relay-door");
		expect(following("--ro-bind"), "never bound").not.toContain(
			"/run/relay-door",
		);
		expect(made.text, "no Landlock rule for it").not.toMatch(
			/--unix '?\/run\/relay-door/,
		);
	});

	it("starts bubblewrap, and so the runner, with only the variables the command may keep", () => {
		const made = strict(true);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const cleared = made.text.indexOf("exec /usr/bin/env -i");
		expect(cleared, "the environment cleared").toBeGreaterThan(-1);
		expect(made.text.indexOf("bwrap"), "before bubblewrap").toBeGreaterThan(
			cleared,
		);
		expect(made.text).toContain("*TOKEN*");
	});

	it("lays the hidden list after the root's bind, so a hide is not bound back over", () => {
		const socket = join(own, "after.sock");
		writeFileSync(socket, "");
		const made = fenceRunText(
			{ kind: "strict", folder: work, words: ["true"] },
			{
				env: { XDG_RUNTIME_DIR: runtime },
				home,
				sandbox: laid(true),
				nest: { journal, hide: [socket] },
			},
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const args = argsOf(made.text);
		const root = args.findIndex(
			(word, at) =>
				(word === "--bind" || word === "--ro-bind") &&
				args[at + 1] === "/" &&
				args[at + 2] === "/",
		);
		expect(root, "the root's bind").toBeGreaterThan(-1);
		expect(args.lastIndexOf(socket), "the hide").toBeGreaterThan(root);
	});

	it("lets the command reach the socket's own folder, and names the socket to it", () => {
		const made = strict(true);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const folder = join(runtime, "pi-nest");
		expect(nestSocket(runtime)).toBe(join(folder, "sock"));
		// Landlock's rules sit quoted twice more, inside two bash -c's.
		const unquoted = made.text.replaceAll(/[\\']/g, "");
		expect(unquoted).toContain(`--unix ${folder} `);
		expect(made.text).toContain(NEST_SOCKET_VARIABLE);
	});

	it("hides in bubblewrap what only Landlock kept shut: a folder under an empty one, anything else under the null device", () => {
		const socket = join(own, "a.sock");
		writeFileSync(socket, "");
		const folder = join(own, "daemon");
		mkdirSync(folder);
		const nest = layNest({ read: [], write: [], nest: true }, runtime, {
			journal,
			hide: [socket, folder, join(own, "not-there")],
		});
		if (nest === undefined || "refused" in nest) throw new Error("no nest");
		expect(nest.hidden).toEqual([
			"--ro-bind",
			"/dev/null",
			socket,
			"--tmpfs",
			folder,
		]);
	});

	it("hides the Nix daemon's own socket and the absolute doors the fence keeps out, where they lie", () => {
		const nest = layNest({ read: [], write: [], nest: true }, runtime, {
			journal,
		});
		if (nest === undefined || "refused" in nest) throw new Error("no nest");
		for (const path of [
			"/nix/var/nix/daemon-socket",
			...NEVER_THROUGH.filter((name) => name.startsWith("/")),
		]) {
			expect(nest.hidden.includes(path), path).toBe(existsSync(path));
		}
	});

	it("hides a room's gcloud door whole, which the ordinary fence reaches", () => {
		expect(NEST_HIDES, "what a nest hides where it lies").toContain(
			"/run/gcloud-door",
		);
	});

	// Our own council: only Landlock shut a room's door to Nix in a
	// strict run, and a nested program runs outside Landlock.
	it("hides a room's door to Nix whole, which a strict run reaches only on a word", () => {
		expect(NEST_HIDES, "what a nest hides where it lies").toContain(
			"/run/nix-untrusted",
		);
	});

	it("leaves the folder of the door its run took unhidden, and hides any other's", () => {
		const folder = join(own, "doors");
		mkdirSync(folder);
		const hidden = (nixDoor?: string) => {
			const nest = layNest({ read: [], write: [], nest: true }, runtime, {
				journal,
				hide: [folder],
				...(nixDoor === undefined ? {} : { nixDoor }),
			});
			if (nest === undefined || "refused" in nest) throw new Error("no nest");
			return nest.hidden;
		};

		expect(hidden()).toEqual(["--tmpfs", folder]);
		expect(hidden(join(own, "elsewhere", "worker.sock"))).toEqual([
			"--tmpfs",
			folder,
		]);
		expect(hidden(join(folder, "worker.sock"))).toEqual([]);
		// A door one folder above what is hidden is no door in it.
		expect(hidden(join(own, "worker.sock"))).toEqual(["--tmpfs", folder]);
		// Nor is one in a folder below it.
		expect(hidden(join(folder, "deeper", "worker.sock"))).toEqual([
			"--tmpfs",
			folder,
		]);
	});

	// Our own council: the nest follows the door the run took, never
	// the one it asked for, and a door taken in a folder above what is
	// hidden, as the agents' door at home is, uncovers nothing.
	it("hides a room's door from a nested program unless its run took that door", () => {
		const rooms: NixDoorDisk = {
			ownSocket: (path) => path === ROOM_NIX_DOOR,
			rootsAlone: () => true,
		};
		const hidden = (nixDoor: boolean, nixDoors: NixDoorDisk = rooms) => {
			const made = fenceRunText(
				{
					kind: "strict",
					folder: work,
					words: ["true"],
					...(nixDoor ? { nixDoor } : {}),
				},
				{
					env: { XDG_RUNTIME_DIR: runtime },
					home,
					sandbox: { ...laid(true), nixDoors },
					// A room's door stands on no machine these cases run on.
					nest: { journal, standing: () => "folder" },
				},
			);
			if (!("text" in made)) throw new Error(JSON.stringify(made));
			const args = argsOf(made.text);
			return args.filter((_, at) => args[at - 1] === "--tmpfs");
		};

		expect(hidden(false)).toContain("/run/nix-untrusted");
		expect(hidden(true)).not.toContain("/run/nix-untrusted");
		expect(hidden(true)).toContain("/run/gcloud-door");
		// Asked for, and not given: its folder is not root's alone.
		expect(
			hidden(true, {
				...rooms,
				rootsAlone: (folder) => folder !== "/run/nix-untrusted",
			}),
		).toContain("/run/nix-untrusted");
		// The agents' door stands in the folder the others are below.
		const agents = hidden(true, {
			ownSocket: (path) => path === AGENTS_NIX_DOOR,
			rootsAlone: () => true,
		});
		expect(agents).toContain("/run/nix-untrusted");
		expect(agents).toContain("/run/gcloud-door");
	});

	it("lays none without a runtime folder to put its socket in", () => {
		expect(
			layNest({ read: [], write: [], nest: true }, undefined),
		).toBeUndefined();
	});
});
