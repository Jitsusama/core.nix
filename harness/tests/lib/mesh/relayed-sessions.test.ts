/**
 * The sessions a node holds only a relayed record of, each running on
 * another machine, and the asks of theirs: answered on that machine,
 * with no answer offered here.
 */
import { describe, expect, it } from "vitest";
import type { Need } from "../../../lib/mesh/needs.ts";
import {
	answeredElsewhere,
	relayedSessions,
} from "../../../lib/mesh/relayed-sessions.ts";

/** The node's list of `sessions`. */
const listing = (...sessions: unknown[]): string =>
	JSON.stringify({ Ok: { Sessions: sessions } });

/** A session on tern this node holds only a relayed record of. */
const RELAYED = {
	id: "s-tern",
	address: "TERN01",
	machine: "tern",
	presence: { quest: "QEST-20261210-TERN01", relayedFrom: "tern" },
};

/** A session this node holds by its own machine's word. */
const OWN = {
	id: "s-skiff",
	address: "SKIFF1",
	machine: "skiff",
	presence: { quest: "QEST-20261210-SKIFF1" },
};

describe("the sessions a node holds only a relayed record of", () => {
	it("names each by its id, with the machine it was relayed from", () => {
		const relayed = relayedSessions(listing(RELAYED, OWN));

		expect([...(relayed ?? [])]).toEqual([["s-tern", "tern"]]);
	});

	it("names none whose record doesn't say where it was relayed from", () => {
		const shapeless = [
			OWN,
			{ id: "s-count", presence: { relayedFrom: 3 } },
			{ id: "s-blank", presence: { relayedFrom: " " } },
			{ presence: { relayedFrom: "tern" } },
			"torn",
		];

		expect(relayedSessions(listing(...shapeless))?.size).toBe(0);
		expect(relayedSessions("")?.size).toBe(0);
	});

	it("answers nothing known of what is no list of sessions", () => {
		expect(relayedSessions('{"Err":"no node"}')).toBeUndefined();
	});
});

describe("an ask of a session relayed from another machine", () => {
	const need: Need = {
		name: "TERN01",
		title: "Lay the keel",
		asks: "Which timber?",
		asked: "Which timber does the keel take?",
		choices: ["Oak", "Ash"],
		session: "s-tern",
		machine: "tern",
		askedSince: "2026-12-17T13:00:00.000Z",
	};

	it("is answered on that machine, its since unmoved and no answer offered", () => {
		const { choices: _offered, ...rest } = need;

		expect(answeredElsewhere([need], new Map([["s-tern", "tern"]]))).toEqual([
			{ ...rest, answeredOn: "tern" },
		]);
	});

	it("stands as it was where its session is the node's own, or it names none", () => {
		const { session: _none, ...unnamed } = need;
		const relayed = new Map([["s-other", "tern"]]);

		expect(answeredElsewhere([need, unnamed], relayed)).toEqual([
			need,
			unnamed,
		]);
	});
});
