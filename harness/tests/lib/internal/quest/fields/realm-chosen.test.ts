/**
 * How a hypha's realm came, as it is settled when the hypha is made:
 * the starter's word that chose the realm, from the hypha above or
 * from its maker, and nothing where the realm was only taken.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	chosenByHere,
	realmAtBirth,
	starterWord,
} from "../../../../../lib/internal/quest/fields/realm-chosen.ts";
import { createPresences } from "../../../../../lib/mesh/presence.ts";
import { presence } from "../../../../support/worker-node.ts";

/** A hypha above, saying `realm` and that `by` chose it. */
const above = (realm?: string, by?: unknown) => ({
	...(realm !== undefined && { realm }),
	...(by !== undefined && { _extra: { "realm-chosen-by": by } }),
});

describe("how a new hypha's realm came", () => {
	it("is by its maker's starter, where one chose the maker's realm", () => {
		expect(
			realmAtBirth(undefined, { realm: "tern", chosenBy: "launcher" }),
		).toEqual({ realm: "tern", said: { "realm-chosen-by": "launcher" } });
	});

	it("is unsaid where its maker only took the realm its machine starts in", () => {
		expect(realmAtBirth(undefined, { realm: "tern" })).toEqual({
			realm: "tern",
			said: {},
		});
	});

	it("is unsaid where no realm is stamped at all", () => {
		expect(realmAtBirth(undefined, { chosenBy: "launcher" })).toEqual({
			said: {},
		});
	});

	it("is as the hypha above says, with that one's realm", () => {
		const maker = { realm: "tern", chosenBy: "launcher" };

		expect(realmAtBirth(above("skiff", "sprout"), maker)).toEqual({
			realm: "skiff",
			said: { "realm-chosen-by": "sprout" },
		});
	});

	it("is unsaid where the realm is the one above's, taken, and its maker chose another", () => {
		const maker = { realm: "tern", chosenBy: "launcher" };

		expect(realmAtBirth(above("skiff"), maker)).toEqual({
			realm: "skiff",
			said: {},
		});
	});

	// Every hypha made before the line says none: one made below it
	// by a session a starter chose that realm for is the realm's own.
	it("is by its maker's starter where the one above took the same realm", () => {
		const maker = { realm: "tern", chosenBy: "inoculate" };

		expect(realmAtBirth(above("tern"), maker)).toEqual({
			realm: "tern",
			said: { "realm-chosen-by": "inoculate" },
		});
	});

	it("passes over what the hypha above says where that one names no realm", () => {
		expect(realmAtBirth(above(undefined, "sprout"), { realm: "tern" })).toEqual(
			{ realm: "tern", said: {} },
		);
	});

	it("takes only a starter's word in a presence's own shape", () => {
		for (const by of ["Launcher", "", "tern skiff", "a".repeat(33), 42, true]) {
			expect(starterWord(by), String(by)).toBeUndefined();
			expect(
				realmAtBirth(above("tern", by), { realm: "tern", chosenBy: by }).said,
				String(by),
			).toEqual({});
		}
		expect(starterWord("re-open2")).toBe("re-open2");
	});
});

describe("the word that chose a session's realm, read on its machine", () => {
	const SESSION = "sess-1";
	let dir = "";
	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "chosen-"));
	});
	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	/** Lay the session's presence, saying `more` beside what every one says. */
	async function present(more: object): Promise<void> {
		const presences = createPresences(dir);
		presences.publish({ ...presence(SESSION), ...more });
		await presences.settle();
	}

	it("is the one its own presence says", async () => {
		await present({ realmChosenBy: "launcher" });

		expect(await chosenByHere(dir, SESSION)).toBe("launcher");
	});

	it("is none where its presence says none, or it has no presence", async () => {
		expect(await chosenByHere(dir, SESSION), "no presence").toBeUndefined();
		await present({});

		expect(await chosenByHere(dir, SESSION), "no word").toBeUndefined();
	});

	it("is none of a presence its node wrote of the session on another machine", async () => {
		await present({ realmChosenBy: "launcher", machine: "osprey" });

		expect(await chosenByHere(dir, SESSION)).toBeUndefined();
	});
});
