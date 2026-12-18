/**
 * The names of the runtime folder a machine lets through, as the agent
 * fence lays them: each bound read-only over itself in the emptied
 * runtime folder, before the machine's doors and the fence's own, and
 * told to Landlock; never for a language server, and never in a strict
 * run or a strict session, whatever the machine's file names.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import {
	fenceArgs,
	fenceRules,
	LET_THROUGH,
} from "../../../../lib/internal/fence/fence.ts";
import type { Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import { wrapFor } from "../../../../lib/internal/sandbox/sandbox.ts";

const RUNTIME = "/run/user/1001";

/** A home no machine holds, so no machine's own settings are read. */
const HOME = "/home/someone";

/** A daemon's socket and its folder of records, in the runtime folder. */
const SOCKET = "daemons/tideline.sock";
const RECORDS = "tideline";
const DOOR = { name: "relay", folder: "/run/relay-door" };

const place = { home: HOME, runtimeDir: RUNTIME, through: [SOCKET, RECORDS] };

/**
 * A disk where every path is a folder, but `SOCKET`, which is a file as
 * the fence reads a socket, and those `as` says otherwise.
 */
function disk(as: Readonly<Record<string, "link" | undefined>> = {}): Disk {
	return {
		kind: (path) => {
			if (path.split("/").includes(".git")) return undefined;
			if (path in as) return as[path];
			return path === `${RUNTIME}/${SOCKET}` ? "file" : "folder";
		},
		entries: () => [],
	};
}

/** Where `args` holds the run of words `run`, or -1. */
function at(args: readonly string[], run: readonly string[]): number {
	return args.findIndex((_, start) =>
		run.every((word, offset) => args[start + offset] === word),
	);
}

/** The run of words that binds `name` of the runtime folder over itself. */
const bind = (name: string) => [
	"--ro-bind",
	`${RUNTIME}/${name}`,
	`${RUNTIME}/${name}`,
];

/** The sockets and folders Landlock is told a command may reach. */
function reached(rules: readonly string[]): string[] {
	return rules.filter((_, index) => rules[index - 1] === "--unix");
}

describe("a name of the runtime folder a machine lets through", () => {
	it("is bound read-only over itself, after the runtime folder is emptied", () => {
		const args = fenceArgs(place, disk());
		for (const name of [SOCKET, RECORDS]) {
			expect(at(args, bind(name)), name).toBeGreaterThan(
				at(args, ["--tmpfs", RUNTIME]),
			);
		}
	});

	it("is never bound writable", () => {
		const args = fenceArgs(place, disk());
		for (const name of [SOCKET, RECORDS]) {
			expect(at(args, ["--bind", `${RUNTIME}/${name}`]), name).toBe(-1);
		}
	});

	it("is laid before the machine's doors and the fence's own, so each of those wins", () => {
		const args = fenceArgs({ ...place, doors: [DOOR] }, disk());
		const relay = ["--ro-bind", DOOR.folder, `${RUNTIME}/${DOOR.name}`];
		expect(at(args, relay), "the machine's door is laid").toBeGreaterThan(-1);
		for (const name of [SOCKET, RECORDS]) {
			expect(at(args, bind(name)), `${name} is laid`).toBeGreaterThan(-1);
			expect(at(args, bind(name)), name).toBeLessThan(at(args, relay));
			for (const own of LET_THROUGH) {
				expect(at(args, bind(name)), `${name} before ${own}`).toBeLessThan(
					at(args, bind(own)),
				);
			}
		}
	});

	it("is left out where it isn't there, as bubblewrap would refuse it", () => {
		const args = fenceArgs(
			place,
			disk({ [`${RUNTIME}/${SOCKET}`]: undefined }),
		);
		expect(at(args, bind(SOCKET))).toBe(-1);
		expect(at(args, bind(RECORDS))).toBeGreaterThan(-1);
	});

	it("is left out where a link has come to stand at it, which bubblewrap would follow", () => {
		const args = fenceArgs(place, disk({ [`${RUNTIME}/${RECORDS}`]: "link" }));
		expect(at(args, bind(RECORDS))).toBe(-1);
	});

	it("is told to Landlock, so a command may connect to it", () => {
		const rules = reached(fenceRules(place));
		expect(rules).toContain(`${RUNTIME}/${SOCKET}`);
		expect(rules).toContain(`${RUNTIME}/${RECORDS}`);
	});

	it("is not laid for, or told to, a language server's fence", () => {
		const served = { ...place, served: true };
		const args = fenceArgs(served, disk());
		const rules = reached(fenceRules(served));
		for (const name of [SOCKET, RECORDS]) {
			expect(at(args, bind(name)), name).toBe(-1);
			expect(rules, name).not.toContain(`${RUNTIME}/${name}`);
		}
	});

	it("is not laid where the session has no runtime folder to lay it in", () => {
		const nowhere = { ...place, runtimeDir: undefined };
		const args = fenceArgs(nowhere, disk());
		expect(args.filter((word) => word.endsWith(SOCKET))).toEqual([]);
		expect(
			reached(fenceRules(nowhere)).filter((path) => path.endsWith(SOCKET)),
		).toEqual([]);
	});

	it("leaves a machine that names none as it was", () => {
		const without = { home: HOME, runtimeDir: RUNTIME };
		const named = [`${RUNTIME}/${SOCKET}`, `${RUNTIME}/${RECORDS}`];
		expect(
			fenceArgs(without, disk()).filter((word) => named.includes(word)),
		).toEqual([]);
		expect(fenceRules(without)).toEqual(
			fenceRules(place).filter(
				(word, index, rules) =>
					!(
						named.includes(word) ||
						(word === "--unix" && named.includes(rules[index + 1] ?? ""))
					),
			),
		);
	});
});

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

describe("who is laid the names a machine's file lets through", () => {
	let own: string;
	let home: string;
	let work: string;
	let runtime: string;
	let socket: string;
	let records: string;

	/** A machine's fence whose file lets `SOCKET` and `RECORDS` through. */
	const naming = () => {
		const through = vi.fn(() => [SOCKET, RECORDS]);
		const laid = {
			kind: "fence" as const,
			bwrap: "/run/current-system/sw/bin/bwrap",
			landrun: "/run/current-system/sw/bin/landrun",
			grants: () => ({ read: [], write: [] }),
			doors: () => [],
			through,
		};
		return { laid, through };
	};

	beforeAll(() => {
		own = realpathSync(mkdtempSync(join(tmpdir(), "tl-")));
		home = join(own, "home");
		work = join(home, "work");
		runtime = join(own, "run");
		socket = join(runtime, SOCKET);
		records = join(runtime, RECORDS);
		mkdirSync(work, { recursive: true });
		mkdirSync(join(runtime, "daemons"), { recursive: true });
		mkdirSync(records);
		// A file stands in for the socket: the fence binds either alike.
		writeFileSync(socket, "");
	});

	afterAll(() => {
		rmSync(own, { recursive: true, force: true });
	});

	/** The paths bubblewrap binds read-only in `text`. */
	const bound = (text: string) => {
		const args = argsOf(text);
		return args.filter((_, index) => args[index - 2] === "--ro-bind");
	};

	it("a session's own command in the agent fence is", () => {
		const { laid, through } = naming();
		const text =
			wrapFor(
				laid,
				{ cwd: work, env: { XDG_RUNTIME_DIR: runtime } },
				home,
			)?.("true") ?? "";
		expect(through).toHaveBeenCalledWith({ home, runtimeDir: runtime });
		for (const path of [socket, records]) {
			expect(bound(text), path).toContain(path);
			expect(text, "Landlock is told of it").toContain(`'--unix' '${path}'`);
		}
	});

	it("a language server's fence never is, and its machine's file is not read for it", () => {
		const { laid, through } = naming();
		const text =
			wrapFor(
				{ ...laid, served: true },
				{ cwd: work, env: { XDG_RUNTIME_DIR: runtime } },
				home,
			)?.("tsserver") ?? "";
		expect(text).toContain("tsserver");
		expect(through).not.toHaveBeenCalled();
		for (const path of [socket, records]) {
			expect(bound(text), path).not.toContain(path);
			expect(text, "Landlock is told nothing of it").not.toContain(path);
		}
	});

	it("a strict run never is, and its machine's file is not read for it", () => {
		const { laid, through } = naming();
		const made = fenceRunText(
			{ kind: "strict", folder: work, words: ["true"] },
			{ env: { XDG_RUNTIME_DIR: runtime }, home, sandbox: laid },
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		expect(through).not.toHaveBeenCalled();
		for (const path of [socket, records]) {
			expect(bound(made.text), path).not.toContain(path);
			expect(made.text, "Landlock is told nothing of it").not.toContain(path);
		}
	});

	it("a strict session's own command never is, and its machine's file is not read for it", () => {
		const { laid, through } = naming();
		const strict = { ...laid, kind: "strict" as const };
		const text =
			wrapFor(
				strict,
				{ cwd: work, env: { XDG_RUNTIME_DIR: runtime } },
				home,
			)?.("true") ?? "";
		expect(text).toContain("true");
		expect(through).not.toHaveBeenCalled();
		for (const path of [socket, records]) {
			expect(text, path).not.toContain(path);
		}
	});
});
