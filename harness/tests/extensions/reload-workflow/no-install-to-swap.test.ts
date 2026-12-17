/**
 * Where pi's settings name no install of this harness, the reload tool
 * says what tries a tree there, before any session calls it to find out.
 *
 * A reload onto a tree swaps the tree in for the settings' entry, and a
 * machine whose pi is handed the harness as a folder has no entry to
 * swap. The tool's first rule told every session that changes an
 * extension to call it all the same, so on 16 December five sessions on
 * one cloud machine each paid a call to be refused.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	reloadRules,
	settingsNameAPackage,
	treeInItsOwnPi,
} from "../../../extensions/reload-workflow/rules.ts";
import { requestReload } from "../../../extensions/reload-workflow/transitions.ts";
import type { PackageSettings } from "../../../lib/internal/reload/settings.ts";

/** Settings that name no package at all, as a cloud machine's do. */
const NAMING_NONE: PackageSettings = {
	read: () => [],
	write: async () => {},
	rootOf: () => undefined,
};

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "no-install-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe("the reload tool's rules", () => {
	it("tell a session to reload onto its worktree where the settings name an install", () => {
		const [first] = reloadRules(true, "installed");

		expect(first).toMatch(/^When you change this harness's extensions, /u);
		expect(first).toContain("call reload with onto set to the worktree");
	});

	it("tell a session to run the tree in a pi of its own where they name none, and never to reload onto it", () => {
		const [first, ...rest] = reloadRules(false, "installed");

		// The list of tools loaded on demand keeps a rule that opens so.
		expect(first).toMatch(/^When you change this harness's extensions, /u);
		expect(first).toContain(treeInItsOwnPi("<tree>"));
		expect(first).toContain("refused");
		expect([first, ...rest].join(" ")).not.toContain(
			"call reload with onto set to the worktree",
		);
	});

	it("tell a session to reload onto its worktree's harness folder where they name none and the machine's launcher takes a tree on a start", () => {
		const rules = reloadRules(false, "installed", true);

		expect(rules[0]).toMatch(/^When you change this harness's extensions, /u);
		expect(rules[0]).toContain(
			"call reload with onto set to the worktree's harness folder",
		);
		expect(rules[0]).toContain("started again on the tree");
		expect(rules.join(" ")).not.toContain("refused");
		expect(rules.at(-1)).toContain('Reload onto "installed"');
	});

	it("keep the rules of a machine whose settings name an install, whatever its launcher takes", () => {
		expect(reloadRules(true, "installed", true)).toEqual(
			reloadRules(true, "installed"),
		);
	});

	it("name the command by the tree's harness folder, loading it alone, with a prompt to give it", () => {
		// Without --no-extensions a pi whose settings name an install
		// loads the tree beside it, and every tool is registered twice.
		expect(treeInItsOwnPi("/w/tree")).toBe(
			'pi -p --no-session --no-extensions -e /w/tree "<what to try>"',
		);
	});

	it("quote a tree whose path a shell would read as more than one word", () => {
		expect(treeInItsOwnPi("/w/my tree's")).toBe(
			`pi -p --no-session --no-extensions -e '/w/my tree'\\''s' "<what to try>"`,
		);
	});

	it("say nothing, where the settings name none, of a reload the session can't make there", () => {
		expect(reloadRules(false, "installed")).toHaveLength(1);
	});
});

describe("whether pi's settings name a package", () => {
	it("is no for settings that list none", () => {
		writeFileSync(join(dir, "settings.json"), JSON.stringify({ theme: "x" }));

		expect(
			settingsNameAPackage(dir),
			"settings with no list of packages name none",
		).toBe(false);
	});

	it("is no for an empty list", () => {
		writeFileSync(join(dir, "settings.json"), JSON.stringify({ packages: [] }));

		expect(
			settingsNameAPackage(dir),
			"an empty list of packages names none",
		).toBe(false);
	});

	it("is yes for settings that list one", () => {
		writeFileSync(
			join(dir, "settings.json"),
			JSON.stringify({ packages: ["git:example.invalid/a/harness"] }),
		);

		expect(settingsNameAPackage(dir), "a list of one package names one").toBe(
			true,
		);
	});

	it("is no where there are no settings at all", () => {
		expect(
			settingsNameAPackage(dir),
			"a folder with no settings file names none",
		).toBe(false);
	});

	it("is yes for settings that don't parse, so the usual rule stands", () => {
		writeFileSync(join(dir, "settings.json"), "{ not json");

		expect(
			settingsNameAPackage(dir),
			"settings that can't be read are taken to name one",
		).toBe(true);
	});
});

describe("a reload asked onto a tree where the settings name no install", () => {
	it("is refused with the command that tries the tree there", async () => {
		await expect(
			requestReload("try it", "/w/tree", NAMING_NONE, () => {}),
		).rejects.toThrow(
			`Try the tree in a pi of its own, as a command: \`${treeInItsOwnPi("/w/tree")}\`.`,
		);
	});
});
