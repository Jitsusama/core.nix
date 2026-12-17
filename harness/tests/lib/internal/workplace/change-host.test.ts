/**
 * The host a machine's changes live on is told by its config, since
 * the package holds no host's name. A machine told none has none; one
 * whose config tried to name one and can't be read says how, in fixed
 * words, and never reads as one that named a host.
 */

import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	settledChangeHost,
	whyNoChangeHost,
} from "../../../../lib/internal/workplace/change-host.ts";

const PATH = "/home/someone/.config/pi/agentic-harness.pi/config.json";
const HOST = "changes.tideline.example";

/** What a config settles whose `workplace` section is `section`. */
const settledBy = (section: unknown, beside?: unknown) =>
	settledChangeHost({
		ok: true,
		path: PATH,
		config: {
			version: 1,
			sections: section === undefined ? {} : { workplace: section },
		},
		...(beside === undefined
			? {}
			: { strays: ["workplace"], strayValues: { workplace: beside } }),
	});

describe("the change host a machine's config names", () => {
	it("is the host it names, of one label or several", () => {
		expect(settledBy({ changeHost: HOST })).toEqual({ value: HOST });
		expect(settledBy({ changeHost: "tideline" })).toEqual({
			value: "tideline",
		});
		expect(settledBy({ changeHost: "c-1.shoal.example" })).toEqual({
			value: "c-1.shoal.example",
		});
	});

	it("is none where the config names none, with the section or without", () => {
		expect(settledBy({})).toEqual({});
		expect(settledBy({ ownMachine: "tern" })).toEqual({});
		expect(settledBy(undefined)).toEqual({});
	});

	// It is handed to a program as an argument and to fenced commands as
	// a variable's value, so only a host's name is taken.
	it("is unread where it isn't a host's name in lower case", () => {
		for (const changeHost of [
			`https://${HOST}`,
			`${HOST}:443`,
			`${HOST}/quay/wharf`,
			"Changes.Tideline.Example",
			"-fresh.tideline.example",
			"changes..tideline.example",
			"changes.tideline.example.",
			`${"a".repeat(64)}.example`,
			`${"a.".repeat(127)}a`,
			"changes tideline",
			"",
			7,
			[HOST],
			null,
		]) {
			expect(settledBy({ changeHost }), JSON.stringify(changeHost)).toEqual({
				unread: "shape",
			});
		}
	});

	it("takes a name of 253 characters and a label of 63, and neither a character longer", () => {
		const longest = `${"a.".repeat(126)}a`;
		expect(longest.length).toBe(253);
		expect(settledBy({ changeHost: longest })).toEqual({ value: longest });
		expect(settledBy({ changeHost: `${"a.".repeat(126)}aa` })).toEqual({
			unread: "shape",
		});
		const label = `${"a".repeat(63)}.example`;
		expect(settledBy({ changeHost: label })).toEqual({ value: label });
	});

	it("is unread where its key is spelt another way, rather than passed over", () => {
		for (const key of [
			"changehost",
			"change_host",
			"change-host",
			"ChangeHost",
		]) {
			expect(settledBy({ [key]: HOST }), key).toEqual({ unread: "shape" });
		}
	});

	it("is unread where the section isn't an object, or the config didn't load", () => {
		expect(settledBy("tideline")).toEqual({ unread: "section" });
		const unloaded: ConfigLoadResult = {
			ok: false,
			path: PATH,
			error: "Could not read package config",
		};
		expect(settledChangeHost(unloaded)).toEqual({ unread: "config" });
	});

	it("is unread where a section beside sections names it, and untold where that one doesn't", () => {
		expect(settledBy(undefined, { changeHost: HOST })).toEqual({
			unread: "beside",
		});
		expect(settledBy({ ownMachine: "tern" }, { changeHost: HOST })).toEqual({
			unread: "second",
		});
		expect(settledBy(undefined, { ownMachine: "tern" })).toEqual({});
		expect(settledBy({ changeHost: HOST }, { changeHost: "shoal" })).toEqual({
			value: HOST,
		});
	});
});

describe("why a config's change host went unread", () => {
	it("says what failed and the shape that would mend it, in fixed words", () => {
		expect(whyNoChangeHost("shape")).toBe(
			"the workplace section of this machine's package config isn't in the shape read, where changeHost, spelt so, is a host's name in lower case (labels of letters, digits and hyphens parted by dots, at most 253 long) with no scheme, port or path",
		);
		expect(whyNoChangeHost("config")).toBe(
			"this machine's package config couldn't be read",
		);
		expect(whyNoChangeHost("beside", "the config there")).toBe(
			'workplace is written beside "sections" in the config there, not in it, where nothing reads it',
		);
	});
});
