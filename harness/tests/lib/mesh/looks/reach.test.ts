/**
 * Which of a quest's changes on trunk have reached a machine, by the
 * newest point of trunk its build holds: reached, merged and no more,
 * or not known, and never not reached where nothing tells.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { codeGround } from "../../../../lib/mesh/looks/grounds.ts";
import {
	type OwnChange,
	ownChanges,
	type Stands,
} from "../../../../lib/mesh/looks/own-landed.ts";
import {
	landingsReached,
	reachCounted,
} from "../../../../lib/mesh/looks/reach.ts";
import { keepStanding } from "../../../support/kept-changes.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const WIDGETS = "github.com/acme/widgets";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "reach-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** A pull request's page in a made-up repository. */
const pull = (number: number, repository = "widgets") =>
	`https://github.com/acme/${repository}/pull/${number}`;

/** The quest's changes. */
const kept = (): OwnChange[] => ownChanges(dir, QUEST);

/** Keep `url` as the quest's, standing as `stands`, read at noon. */
function standing(url: string, stands: Omit<Stands, "readAt">): void {
	keepStanding(dir, QUEST, url, { ...stands, readAt: NOON });
}

/** Each landing's number and how far it came. */
const reaches = (held: Parameters<typeof landingsReached>[1]) =>
	Object.fromEntries(
		landingsReached(kept(), held).map((one) => [
			one.change.url.split("/").slice(-3).join("/"),
			one.reach,
		]),
	);

describe("how far a quest's landings have come", () => {
	it("is reached when merged no later than the point of trunk held, merged only when after", () => {
		const merged = (at: number) =>
			({ state: "merged", mergedAt: at, onTrunk: true }) as const;
		standing(pull(1), merged(NOON - 10 * MINUTE));
		standing(pull(2), merged(NOON - 5 * MINUTE));
		standing(pull(3), merged(NOON - MINUTE));
		standing(pull(4), { state: "open" });

		expect(reaches([{ repository: WIDGETS, made: NOON - 5 * MINUTE }])).toEqual(
			{
				"widgets/pull/1": "reached",
				"widgets/pull/2": "reached",
				"widgets/pull/3": "merged-only",
			},
		);
	});

	it("is not known for a change in a repository no machine is built from, or with nothing held", () => {
		standing(pull(1), { state: "merged", mergedAt: NOON, onTrunk: true });
		standing(pull(2, "gears"), {
			state: "merged",
			mergedAt: NOON - 60 * MINUTE,
			onTrunk: true,
		});

		expect([
			reaches([{ repository: WIDGETS, made: NOON }]),
			reaches([]),
		]).toEqual([
			{ "widgets/pull/1": "reached", "gears/pull/2": "unknown" },
			{ "widgets/pull/1": "unknown", "gears/pull/2": "unknown" },
		]);
	});

	it("never says not reached of one whose host said no time it merged", () => {
		standing(pull(1), { state: "merged", onTrunk: true });

		expect([
			reaches([{ repository: WIDGETS, made: NOON + MINUTE }]),
			reaches([{ repository: WIDGETS, made: NOON - MINUTE }]),
		]).toEqual([
			{ "widgets/pull/1": "reached" },
			{ "widgets/pull/1": "unknown" },
		]);
	});

	it("goes by the machine furthest behind where several are built from one repository", () => {
		standing(pull(1), {
			state: "merged",
			mergedAt: NOON - 5 * MINUTE,
			onTrunk: true,
		});

		expect(
			reaches([
				{ repository: WIDGETS, made: NOON },
				{ repository: WIDGETS, made: NOON - 10 * MINUTE },
			]),
		).toEqual({ "widgets/pull/1": "merged-only" });
	});

	// On 16 December a change to the harness alone ran in every session
	// on the laptop and read «merged, not live»: the system was older.
	it("holds a change to the harness alone against the code living sessions run, whatever the system holds", () => {
		const code = (at: number) =>
			({
				state: "merged",
				mergedAt: at,
				onTrunk: true,
				moves: "code",
			}) as const;
		standing(pull(1), code(NOON - 10 * MINUTE));
		standing(pull(2), code(NOON - MINUTE));

		expect(
			[
				reaches([
					{ repository: WIDGETS, made: NOON - 60 * MINUTE },
					{ repository: codeGround(WIDGETS), made: NOON - 5 * MINUTE },
				]),
				reaches([
					{ repository: WIDGETS, made: NOON },
					{ repository: codeGround(WIDGETS), made: NOON - 60 * MINUTE },
				]),
			],
			"with the code ahead of the system, and with the system ahead of the code",
		).toEqual([
			{ "widgets/pull/1": "reached", "widgets/pull/2": "merged-only" },
			{ "widgets/pull/1": "merged-only", "widgets/pull/2": "merged-only" },
		]);
	});

	it("is not known for a change to the harness where no living session says its code, and never not reached", () => {
		standing(pull(1), {
			state: "merged",
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			moves: "code",
		});

		expect(
			reaches([{ repository: WIDGETS, made: NOON - 60 * MINUTE }]),
			"with the system behind it and no code said",
		).toEqual({ "widgets/pull/1": "unknown" });
	});

	it("holds a change that moved both against both: reached when both hold it, merged only when one is known not to", () => {
		standing(pull(1), {
			state: "merged",
			mergedAt: NOON - 10 * MINUTE,
			onTrunk: true,
			moves: "both",
		});
		const on = (system: number, code?: number) =>
			reaches([
				{ repository: WIDGETS, made: system },
				...(code === undefined
					? []
					: [{ repository: codeGround(WIDGETS), made: code }]),
			])["widgets/pull/1"];

		expect(
			[
				on(NOON, NOON),
				on(NOON, NOON - 60 * MINUTE),
				on(NOON - 60 * MINUTE, NOON),
				on(NOON),
				on(NOON - 60 * MINUTE),
			],
			"both hold it; the code behind; the system behind; no code said; no code said and the system behind",
		).toEqual([
			"reached",
			"merged-only",
			"merged-only",
			"unknown",
			"merged-only",
		]);
	});

	it("counts each kind, since a time where one is given", () => {
		const merged = (at: number) =>
			({ state: "merged", mergedAt: at, onTrunk: true }) as const;
		standing(pull(1), merged(NOON - 10 * MINUTE));
		standing(pull(2), merged(NOON - 5 * MINUTE));
		standing(pull(3), merged(NOON));
		standing(pull(4, "gears"), merged(NOON));
		const landed = landingsReached(kept(), [
			{ repository: WIDGETS, made: NOON - 5 * MINUTE },
		]);

		expect([
			reachCounted(landed),
			reachCounted(landed, NOON - 5 * MINUTE),
			reachCounted(landed, Number.NaN),
		]).toEqual([
			{ reached: 2, mergedOnly: 1, unknown: 1 },
			{ reached: 1, mergedOnly: 1, unknown: 1 },
			{ reached: 2, mergedOnly: 1, unknown: 1 },
		]);
	});
});
