/**
 * What a machine holds of each ground a landing is held against: its
 * system's points, and on the code's ground the newest point any
 * commit its living sessions run holds, the system's where the
 * harness is not built from the repository, and nothing where no
 * living session says its code.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { BuiltFrom } from "../../../../lib/mesh/built-from.ts";
import { codeGround } from "../../../../lib/mesh/looks/grounds.ts";
import {
	machineAsked,
	machineKept,
} from "../../../../lib/mesh/looks/machine-held.ts";
import { keepOfCommit } from "../../../../lib/mesh/looks/trunk-held.ts";

const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const WIDGETS = "github.com/acme/widgets";
const TRUNKS = [{ repository: WIDGETS, trunk: "main" }];
const SYSTEM = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const OLD = "1111111111111111111111111111111111111111";
const NEW = "2222222222222222222222222222222222222222";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "machine-held-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** Keep that `commit` holds the widgets' trunk as of `made`, or holds none of it. */
function keep(commit: string, made: number | "not-held"): void {
	keepOfCommit(dir, commit, WIDGETS, made, NOON);
}

/** Kestrel, built from the system's commit, its living sessions running `code`. */
function kestrel(...code: readonly string[]): BuiltFrom {
	return {
		machine: "kestrel",
		commit: SYSTEM,
		since: NOON,
		...(code.length === 0
			? {}
			: {
					code: code.map((commit, at) => ({
						commit,
						loaded: NOON - (at + 1) * MINUTE,
					})),
				}),
	};
}

describe("what a machine holds of each ground", () => {
	// The harness is laid apart from the system: on 16 December a change
	// to it ran in every session and read «merged, not live».
	it("holds the code's ground at the newest point any commit its living sessions run holds", () => {
		keep(SYSTEM, NOON - 60 * MINUTE);
		keep(OLD, NOON - 90 * MINUTE);
		keep(NEW, NOON - 10 * MINUTE);

		expect(
			machineKept(dir, kestrel(OLD, NEW), TRUNKS),
			"kestrel's points, and the code behind the code's",
		).toEqual({
			machine: "kestrel",
			held: [
				{ repository: WIDGETS, made: NOON - 60 * MINUTE },
				{ repository: codeGround(WIDGETS), made: NOON - 10 * MINUTE },
			],
			unanswered: [],
			running: [
				{
					repository: WIDGETS,
					commit: NEW,
					loaded: NOON - 2 * MINUTE,
					made: NOON - 10 * MINUTE,
				},
			],
		});
	});

	it("holds no point on the code's ground where no living session says its code, and says so", () => {
		keep(SYSTEM, NOON - 60 * MINUTE);

		expect(
			machineKept(dir, kestrel(), TRUNKS),
			"kestrel's points with no code run",
		).toEqual({
			machine: "kestrel",
			held: [{ repository: WIDGETS, made: NOON - 60 * MINUTE }],
			unanswered: [],
			noCodeSaid: true,
		});
	});

	// A change to a folder of the harness's name in a repository the
	// harness isn't built from is the system's to hold.
	it("holds the code's ground where the system's stands, where no commit run is the repository's", () => {
		keep(SYSTEM, NOON - 60 * MINUTE);
		keep(NEW, "not-held");

		expect(
			machineKept(dir, kestrel(NEW), TRUNKS).held,
			"kestrel's points",
		).toEqual([
			{ repository: WIDGETS, made: NOON - 60 * MINUTE },
			{ repository: codeGround(WIDGETS), made: NOON - 60 * MINUTE },
		]);
	});

	it("names the code's ground as unanswered while its host has said nothing of a commit run", () => {
		keep(SYSTEM, NOON - 60 * MINUTE);
		keep(OLD, NOON - 90 * MINUTE);

		expect(
			[
				machineKept(dir, kestrel(NEW), TRUNKS).unanswered,
				machineKept(dir, kestrel(OLD, NEW), TRUNKS),
			],
			"with one commit unanswered, and with another answered beside it",
		).toEqual([
			[codeGround(WIDGETS)],
			{
				machine: "kestrel",
				held: [
					{ repository: WIDGETS, made: NOON - 60 * MINUTE },
					{ repository: codeGround(WIDGETS), made: NOON - 90 * MINUTE },
				],
				unanswered: [codeGround(WIDGETS)],
				running: [
					{
						repository: WIDGETS,
						commit: OLD,
						loaded: NOON - MINUTE,
						made: NOON - 90 * MINUTE,
					},
				],
			},
		]);
	});

	it("asks the host of its system's commit and of each commit its living sessions run", async () => {
		const asked: string[] = [];
		const gh = async (args: readonly string[]) => {
			const path = args.find((arg) => arg.startsWith("repos/")) ?? "";
			asked.push(path.split("...").at(-1) ?? "");
			return JSON.stringify({
				made: new Date(
					path.endsWith(NEW) ? NOON - 10 * MINUTE : NOON - 60 * MINUTE,
				).toISOString(),
			});
		};

		const held = await machineAsked(dir, kestrel(NEW), TRUNKS, gh, NOON);

		expect(
			[asked.sort(), held.held],
			"the commits asked of, and the points kept",
		).toEqual([
			[NEW, SYSTEM].sort(),
			[
				{ repository: WIDGETS, made: NOON - 60 * MINUTE },
				{ repository: codeGround(WIDGETS), made: NOON - 10 * MINUTE },
			],
		]);
	});
});
