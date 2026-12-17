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
			most: 4096,
		});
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
