/**
 * A machine's doors as the agent fence lays them: bound read-only at
 * their names in the emptied runtime folder, before the fence's own
 * doors, told to Landlock whole, and never to a language server's fence.
 */

import { describe, expect, it } from "vitest";
import {
	fenceArgs,
	fenceRules,
	LET_THROUGH,
	NEVER_THROUGH,
} from "../../../../lib/internal/fence/fence.ts";
import type { Disk } from "../../../../lib/internal/fence/fence-disk.ts";

/** The relay's folder in these cases, and the name it is laid at. */
const RELAY = "/run/relay-door";
const DOOR = { name: "relay", folder: RELAY };

const RUNTIME = "/run/user/1001";

/**
 * A home no machine holds: the fence reads the repository homes a home's
 * own settings name from the home itself (`fence-repository-homes.ts`),
 * so the running account's own would bring in what its machine named.
 */
const HOME = "/home/someone";
const place = { home: HOME, runtimeDir: RUNTIME, doors: [DOOR] };

/** A disk where every path is a folder but those in `absent`. */
function disk(absent: readonly string[] = []): Disk {
	return {
		kind: (path) => {
			if (path.split("/").includes(".git")) return undefined;
			return absent.includes(path) ? undefined : "folder";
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

/** The sockets and folders Landlock is told a command may reach. */
function reached(rules: readonly string[]): string[] {
	return rules.filter((_, index) => rules[index - 1] === "--unix");
}

/** Whether `path`, from the runtime folder, is, holds or lies in `name`. */
function meets(path: string, name: string): boolean {
	const stem = name.endsWith("*") ? name.slice(0, -1) : name;
	return name.endsWith("*")
		? path.startsWith(stem)
		: path === stem ||
				path.startsWith(`${stem}/`) ||
				stem.startsWith(`${path}/`);
}

describe("a machine's door in the agent fence", () => {
	const bind = ["--ro-bind", RELAY, `${RUNTIME}/relay`];

	it("is bound read-only at its name, after the runtime folder is emptied", () => {
		const args = fenceArgs(place, disk());
		expect(at(args, bind), "the door is bound").toBeGreaterThan(-1);
		expect(at(args, bind)).toBeGreaterThan(at(args, ["--tmpfs", RUNTIME]));
	});

	it("is laid before the fence's own doors, so one the fence lays wins", () => {
		const args = fenceArgs(place, disk());
		for (const name of LET_THROUGH) {
			const own = `${RUNTIME}/${name}`;
			expect(at(args, bind), name).toBeLessThan(
				at(args, ["--ro-bind", own, own]),
			);
		}
	});

	it("is left out where its folder isn't there, as bubblewrap would refuse it", () => {
		expect(at(fenceArgs(place, disk([RELAY])), bind)).toBe(-1);
	});

	it("is told to Landlock by its folder, whole, so a relay started again is still reached", () => {
		expect(reached(fenceRules(place))).toContain(RELAY);
	});

	it("is not laid for, or told to, a language server's fence", () => {
		const served = { ...place, served: true };
		expect(at(fenceArgs(served, disk()), bind)).toBe(-1);
		expect(reached(fenceRules(served))).not.toContain(RELAY);
	});

	it("is not laid where the session has no runtime folder to lay it in", () => {
		const args = fenceArgs({ ...place, runtimeDir: undefined }, disk());
		expect(args).not.toContain(RELAY);
	});

	it("leaves a machine without one as it was", () => {
		const without = { home: HOME, runtimeDir: RUNTIME };
		expect(fenceArgs(without, disk())).not.toContain(RELAY);
		expect(fenceRules(without)).toEqual(
			fenceRules(place).filter(
				(word, index, rules) =>
					!(
						word === RELAY ||
						(word === "--unix" && rules[index + 1] === RELAY)
					),
			),
		);
	});

	it("leaves the gcloud door and every name the fence keeps out as before", () => {
		const rules = reached(fenceRules(place));
		expect(rules).toContain("/run/gcloud-door");
		const args = fenceArgs(place, disk());
		const bound = args.filter(
			(_, index) =>
				["--ro-bind", "--bind", "--dev-bind"].includes(args[index - 2] ?? "") &&
				args[index]?.startsWith(`${RUNTIME}/`),
		);
		const inside = [
			...bound,
			...rules.filter((path) => path.startsWith(`${RUNTIME}/`)),
		].map((path) => path.slice(RUNTIME.length + 1));
		for (const name of NEVER_THROUGH) {
			if (name.startsWith("/")) {
				expect(rules, name).not.toContain(name);
				continue;
			}
			expect(
				inside.filter((path) => meets(path, name)),
				name,
			).toEqual([]);
		}
	});
});
