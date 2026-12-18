import { describe, expect, it } from "vitest";
import {
	asked,
	DEFAULT_MOST,
	sentOff,
} from "../../../../lib/internal/web/page-at-home.ts";

/**
 * What the program a home machine's act runs is asked: the row's own
 * words, then the one URL the node hands on, read only for a host the
 * row lists.
 */
describe("what pi-page-at-home is asked", () => {
	it("is the URL last, the hosts the row lists and the most it writes", () => {
		expect(
			asked([
				"--most",
				"4096",
				"--host",
				"pages.example",
				"--host",
				"docs.example",
				"https://docs.example/a?b#c",
			]),
		).toEqual({
			ok: true,
			url: "https://docs.example/a?b#c",
			hosts: ["pages.example", "docs.example"],
			unders: [],
			most: 4096,
		});
	});

	it("holds a host to the addresses the row names under it, and no other host", () => {
		const row = [
			"--host",
			"code.example",
			"--under",
			"https://code.example/work/",
			"--under",
			"https://code.example/shop/",
			"--host",
			"pages.example",
		];

		expect(asked([...row, "https://code.example/shop/a?b"])).toMatchObject({
			ok: true,
			unders: ["https://code.example/work/", "https://code.example/shop/"],
		});
		expect(asked([...row, "https://pages.example/anything"])).toMatchObject({
			ok: true,
		});
		expect(asked([...row, "https://code.example/own/private"])).toEqual({
			ok: false,
			why: "https://code.example/own/private is under no address of code.example on this machine's list",
		});
	});

	it("takes an address by its path's own letters, whole folders alone", () => {
		const row = [
			"--host",
			"code.example",
			"--under",
			"https://code.example/work/",
		];

		for (const url of [
			"https://code.example/work",
			"https://code.example/workshop/a",
			"https://code.example/Work/a",
			"https://code.example/work/../own/a",
			"https://code.example/work/%2e%2e/own/a",
			"https://code.example/%77ork/a",
			"https://code.example/own/work/a",
			"https://code.example/?next=/work/",
		]) {
			expect(asked([...row, url]).ok, url).toBe(false);
		}
		expect(asked([...row, "https://code.example/work/"])).toMatchObject({
			ok: true,
		});
	});

	it("refuses an address in no shape it reads, or of a host the row does not list", () => {
		for (const under of [
			"https://code.example/work",
			"http://code.example/work/",
			"https://code.example:8443/work/",
			"https://user@code.example/work/",
			"https://code.example/work/?a=b",
			"https://code.example/work/#a",
			"https://other.example/work/",
			"work/",
		]) {
			const words = [
				"--host",
				"code.example",
				"--under",
				under,
				"https://code.example/work/a",
			];

			expect(asked(words).ok, under).toBe(false);
		}
	});

	it("writes at most its own bound where the row names none", () => {
		const read = asked(["--host", "pages.example", "https://pages.example/"]);

		expect(read.ok && read.most).toBe(DEFAULT_MOST);
	});

	it("refuses a host the row does not list, naming it", () => {
		expect(
			asked(["--host", "pages.example", "https://other.example/a"]),
		).toEqual({
			ok: false,
			why: "other.example is not on this machine's list of hosts read for another machine",
		});
	});

	it("takes a host by its whole name alone", () => {
		for (const url of [
			"https://sub.pages.example/",
			"https://pages.example.evil.example/",
			"https://pages.example:8443/",
			"https://user@pages.example/",
			"http://pages.example/",
		]) {
			expect(asked(["--host", "pages.example", url]).ok, url).toBe(false);
		}
	});

	it("refuses words in no shape it reads", () => {
		for (const words of [
			[],
			["--host", "pages.example"],
			["--host", "pages.example", "not a url"],
			["--most", "many", "--host", "pages.example", "https://pages.example/"],
			["--other", "x", "https://pages.example/"],
		]) {
			expect(asked(words).ok, words.join(" ")).toBe(false);
		}
	});
});

describe("where a page read at home ended", () => {
	const hosts = ["pages.example"];

	it("is the page where it ended on a listed host and no sign-in", () => {
		expect(
			sentOff("https://pages.example/a", "https://pages.example/b", hosts),
		).toBeUndefined();
	});

	it("is a sign-in where it ended on a sign-in address it was not asked for", () => {
		expect(
			sentOff(
				"https://pages.example/a",
				"https://pages.example/login?next=a",
				hosts,
			),
		).toBe(
			"https://pages.example/a ended on a sign-in address of pages.example",
		);
	});

	it("is a sign-in where it was sent to a host off the list", () => {
		expect(
			sentOff("https://pages.example/a", "https://accounts.example/o", hosts),
		).toBe(
			"https://pages.example/a was sent on to accounts.example, which is not on this machine's list",
		);
	});

	it("is no page where it ended off the addresses its host is held to", () => {
		const held = ["code.example"];
		const unders = ["https://code.example/work/"];

		expect(
			sentOff(
				"https://code.example/work/a",
				"https://code.example/work/b",
				held,
				unders,
			),
		).toBeUndefined();
		expect(
			sentOff(
				"https://code.example/work/a",
				"https://code.example/own/private",
				held,
				unders,
			),
		).toBe(
			"https://code.example/work/a was sent on to an address of code.example that is under none on this machine's list",
		);
	});

	it("is the page where a sign-in address was the page asked for", () => {
		expect(
			sentOff(
				"https://pages.example/login",
				"https://pages.example/login",
				hosts,
			),
		).toBeUndefined();
	});
});
