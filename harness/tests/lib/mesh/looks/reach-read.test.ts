/**
 * Which machines a quest's landings were held against and which they
 * could not be, and the one sentence a reading, the missions count
 * and the seal all say of it.
 */

import { describe, expect, it } from "vitest";
import {
	heldReadOn,
	type MachineHeld,
	machinesReadOn,
	reachReadSaid,
} from "../../../../lib/mesh/looks/reach-read.ts";

const NOON = Date.parse("2026-12-08T12:00:00Z");
const WIDGETS = "github.com/acme/widgets";
const GADGETS = "github.com/acme/gadgets";

/** A machine whose build holds `repositories`' trunks as of noon. */
const holding = (machine: string, ...repositories: string[]): MachineHeld => ({
	machine,
	held: repositories.map((repository) => ({ repository, made: NOON })),
	unanswered: [],
});

/** A machine whose host gave no answer of the widgets for its build. */
const unanswered = (machine: string): MachineHeld => ({
	machine,
	held: [],
	unanswered: [WIDGETS],
});

describe("which machines landings were held against", () => {
	it("reads on a machine that holds a landing's repository, and lists one that holds another as not known", () => {
		expect(
			machinesReadOn(
				[holding("kestrel", WIDGETS), holding("tern", GADGETS)],
				new Set([WIDGETS]),
			),
		).toEqual({ read: ["kestrel"], unknown: ["tern"] });
	});

	it("lists a machine with no answer yet as not known, the others as read where each is held on its own", () => {
		expect(
			machinesReadOn(
				[holding("kestrel", WIDGETS), unanswered("osprey")],
				new Set([WIDGETS]),
			),
		).toEqual({ read: ["kestrel"], unknown: ["osprey"] });
	});

	it("holds a repository against no machine while one has no answer of it, where landings count by the furthest behind", () => {
		const machines = heldReadOn([
			holding("kestrel", WIDGETS, GADGETS),
			unanswered("osprey"),
		]);

		expect([
			machines.map((one) => one.held.map((point) => point.repository)),
			machinesReadOn(machines, new Set([WIDGETS])),
			machinesReadOn(machines, new Set([WIDGETS, GADGETS])),
		]).toEqual([
			[[GADGETS], []],
			{ read: [], unknown: ["kestrel", "osprey"] },
			{ read: ["kestrel"], unknown: ["osprey"] },
		]);
	});

	it("does not read on a machine whose point of trunk has no time", () => {
		const timeless: MachineHeld = {
			machine: "skiff",
			held: [{ repository: WIDGETS, made: Number.NaN }],
			unanswered: [],
		};

		expect(machinesReadOn([timeless], new Set([WIDGETS]))).toEqual({
			read: [],
			unknown: ["skiff"],
		});
	});

	it("is nothing where there is no landing or no machine", () => {
		expect([
			machinesReadOn([holding("kestrel", WIDGETS)], new Set()),
			machinesReadOn([], new Set([WIDGETS])),
		]).toEqual([undefined, undefined]);
	});
});

describe("how reach is said", () => {
	it("names the machines on each side, three at the most, and says nothing where neither has one", () => {
		expect([
			reachReadSaid({ read: ["kestrel"], unknown: [] }, true),
			reachReadSaid({ read: ["kestrel", "osprey"], unknown: ["tern"] }, true),
			reachReadSaid({ read: [], unknown: ["tern", "skiff"] }, true),
			reachReadSaid(
				{ read: ["kestrel", "osprey", "skiff", "tern"], unknown: [] },
				true,
			),
			reachReadSaid({ read: [], unknown: [] }, true),
			reachReadSaid(undefined, true),
		]).toEqual([
			"Reach is read on kestrel.",
			"Reach is read on kestrel and osprey; not known on tern.",
			"Reach is not known on tern and skiff.",
			"Reach is read on kestrel, osprey, skiff and 1 more.",
			"",
			"",
		]);
	});

	it("counts the machines where they are not to be named, or a name is not a machine's", () => {
		expect([
			reachReadSaid({ read: ["kestrel", "osprey"], unknown: ["tern"] }, false),
			reachReadSaid({ read: ["a name; with words"], unknown: [] }, true),
		]).toEqual([
			"Reach is read on 2 machines; not known on 1 machine.",
			"Reach is read on 1 machine.",
		]);
	});
});
