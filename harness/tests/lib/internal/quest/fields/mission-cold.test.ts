/**
 * A mission reads cold where neither its purpose nor its end names
 * something a session coined: each kind is caught, and what the person
 * names himself is let through.
 */

import { describe, expect, it } from "vitest";
import {
	coinedIn,
	coinedNames,
	namesSaid,
	readsCold,
} from "../../../../../lib/internal/quest/fields/mission-cold.ts";

describe("what a text holds that a session coined", () => {
	it("is nothing in plain words, a repository's name or a link", () => {
		expect(coinedIn("Make the launcher open in under 50 ms.")).toEqual([]);
		expect(coinedIn("Lead commit signing on kestrel/harbour.")).toEqual([]);
		expect(coinedIn("Land the change in core.nix, on Node.js 24.")).toEqual([]);
		expect(
			coinedIn("Review https://example.com/kestrel/harbour/pull/2633284 well."),
		).toEqual([]);
		expect(coinedIn("Give CI/CD and SSH a README by 16 December.")).toEqual([]);
		expect(coinedIn("Sign every release with SHA256 or BASE64.")).toEqual([]);
		expect(coinedIn("Move commit signing to ed25519 keys.")).toEqual([]);
		expect(coinedIn("Done by 16/12/2026, w/ nobody asked.")).toEqual([]);
	});

	it("is a quest's or a document's id", () => {
		expect(coinedIn("As QEST-20261115-AB12CD settled it.")).toEqual([
			"document",
		]);
		expect(coinedIn("Finish PLAN-20261204-KJGBFP.")).toEqual(["document"]);
		expect(coinedIn("Finish plan-20261204-kjgbfp.")).toEqual(["document"]);
	});

	it("is a cell's address, minted or known", () => {
		expect(coinedIn("Send 7DAD4CD8 one line an hour.")).toEqual(["address"]);
		expect(coinedIn("Until J7XHQN says so.")).toEqual(["address"]);
		expect(coinedIn("Until HARBOR says so.")).toEqual([]);
		expect(coinedIn("Until harbor says so.", new Set(["HARBOR"]))).toEqual([
			"address",
		]);
	});

	it("is a message's or a commit's id", () => {
		expect(coinedIn("By the order 55a110be.")).toEqual(["id"]);
		expect(coinedIn("Since 3bc7bc0c903d6117124832a51c98d2cc6cd0abc7.")).toEqual(
			["id"],
		);
		expect(coinedIn("It defaced 1234567 decades of work.")).toEqual([]);
	});

	it("is a file's path", () => {
		expect(coinedIn("Following docs/commands.md.")).toEqual(["path"]);
		expect(coinedIn("In harness/ only.")).toEqual(["path"]);
		expect(coinedIn("Work only in harness/.")).toEqual(["path"]);
		expect(coinedIn("Keep the notes (~/notes) true.")).toEqual(["path"]);
		expect(coinedIn("Read ~/notes first.")).toEqual(["path"]);
		expect(coinedIn("Mend lib/mesh/presence and its tests.")).toEqual(["path"]);
		expect(coinedIn("The design reading-told-to-a-cell.md says.")).toEqual([
			"path",
		]);
	});

	it("is a span of code, and every kind it holds, each once", () => {
		expect(coinedIn("Until `mycelium run` answers.")).toEqual(["code"]);
		expect(
			coinedIn(
				"For 7DAD4CD8 and 7DAD4CD9, by `quest` in QEST-20261115-AB12CD.",
			),
		).toEqual(["document", "address", "code"]);
	});
});

describe("the names a text holds that a session coined", () => {
	it("are none in plain words", () => {
		expect(coinedNames("Make the launcher open in under 50 ms.")).toEqual([]);
		expect(namesSaid([])).toBe("");
	});

	it("are each as it is written, by kind, one said twice named once", () => {
		const held = coinedNames(
			"For 7DAD4CD8 and J7XHQN, then 7DAD4CD8, by `quest` in QEST-20261115-AB12CD since 55a110be.",
		);

		expect(held).toEqual([
			{ kind: "document", names: ["QEST-20261115-AB12CD"] },
			{ kind: "address", names: ["7DAD4CD8", "J7XHQN"] },
			{ kind: "id", names: ["55a110be"] },
			{ kind: "code", names: ["`quest`"] },
		]);
		expect(namesSaid(held)).toBe(
			"a document's id (QEST-20261115-AB12CD), a cell's address (7DAD4CD8, J7XHQN), an id (55a110be), and code (`quest`)",
		);
	});

	it("are a known cell's address as the text writes it", () => {
		expect(coinedNames("Until harbor says so.", new Set(["HARBOR"]))).toEqual([
			{ kind: "address", names: ["harbor"] },
		]);
	});

	it("are a path with no blank, bracket or closing full stop around it", () => {
		const named = (text: string) =>
			coinedNames(text).flatMap(({ names }) => names);

		expect(named("Keep the notes (~/notes) true.")).toEqual(["~/notes"]);
		expect(named("Read ~/notes.")).toEqual(["~/notes"]);
		expect(named("Work only in harness/.")).toEqual(["harness/"]);
		expect(named("Mend lib/mesh/presence and src/gate/run.ts.")).toEqual([
			"lib/mesh/presence",
			"src/gate/run.ts",
		]);
	});
});

describe("a mission", () => {
	it("reads cold where its purpose and its end hold none", () => {
		expect(
			readsCold({
				purpose: "Make git maintenance never get in his way.",
				end: { when: "Seven good daily reads in a row." },
			}),
			"plain words in both halves read cold",
		).toBe(true);
		expect(
			readsCold({
				purpose: "Keep the hourly list true.",
				end: { standing: "keeper" },
			}),
			"a standing end reads cold as it is",
		).toBe(true);
	});

	it("does not where either holds one", () => {
		expect(
			readsCold({
				purpose: "Watch signing hour by hour.",
				end: { when: "7DAD4CD8's word that the watch is over." },
			}),
			"an address in the end is no cold read",
		).toBe(false);
		expect(
			readsCold({
				purpose: "Carry out PLAN-20261204-KJGBFP.",
				end: { standing: "owner" },
			}),
			"a document's id in the purpose is no cold read",
		).toBe(false);
	});
});
