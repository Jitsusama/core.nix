/**
 * An arrangement for every repository of a host, as a node serves
 * one the machine's own list declared: `repository` is `*`, it says
 * `declared` made it and it names no paths. The reader takes it for
 * an author's change in any repository of that host, and only where
 * the node keeps no arrangement for that one repository: one kept
 * for it, standing or ended, is the person's narrower say.
 */

import { describe, expect, it } from "vitest";
import { arrangementFrom } from "../../../lib/mesh/biddings.ts";

const AT = "2026-12-15T18:00:00.000Z";

/** The node's record of what the list declared for morgan on every repository. */
const every = (over: object = {}) => ({
	key: 'arrangement:["person","harbour.example","morgan","*"]',
	kind: "arrangement",
	heard: Date.parse(AT),
	person: "person",
	host: "harbour.example",
	author: "morgan",
	repository: "*",
	paths: [],
	mode: "post",
	state: "stands",
	by: "declared",
	surface: "root",
	at: AT,
	...over,
});

/** The node's record of what the person pressed for morgan's wren/oars. */
const pressed = (over: object = {}) =>
	every({
		key: 'arrangement:["person","harbour.example","morgan","wren/oars"]',
		repository: "wren/oars",
		by: "press",
		surface: "launcher",
		...over,
	});

const listing = (...records: object[]) => JSON.stringify({ id: 2, records });

const OF = {
	host: "harbour.example",
	author: "morgan",
	repository: "wren/oars",
};

describe("an arrangement the list declared for every repository", () => {
	it("is read for the author's change in any repository of its host", () => {
		const read = arrangementFrom(listing(every()), OF);

		expect(read?.mode).toBe("post");
		expect(read?.repository).toBe("*");
		expect(read?.by).toBe("declared");
		expect(
			arrangementFrom(listing(every()), { ...OF, repository: "Wren/Sails" })
				?.mode,
		).toBe("post");
	});

	it.each([
		["another author's", { author: "robin" }],
		["on another host", { host: "quay.example" }],
		["ended", { state: "ended" }],
		["said by a press, which arranges one repository", { by: "press" }],
		["narrowed to paths, which no two repositories share", { paths: ["a"] }],
		["dated by no instant", { at: null }],
	])("is not read where it is %s", (_what, over) => {
		expect(arrangementFrom(listing(every(over)), OF)).toBeUndefined();
	});

	it("gives way to the one kept for the repository, standing or ended", () => {
		const shown = pressed({ mode: "show" });
		expect(arrangementFrom(listing(every(), shown), OF)?.mode).toBe("show");
		expect(arrangementFrom(listing(shown, every()), OF)?.by).toBe("press");

		const ended = pressed({ state: "ended" });
		expect(arrangementFrom(listing(every(), ended), OF)).toBeUndefined();
		expect(
			arrangementFrom(listing(every(), ended), {
				...OF,
				repository: "wren/sails",
			})?.mode,
		).toBe("post");
	});

	it("is not read where one for the repository doesn't read whole, which may be its ending", () => {
		const torn = pressed({ state: "ended", at: "tomorrow" });

		expect(arrangementFrom(listing(every(), torn), OF)).toBeUndefined();
	});

	it("is the newest of those kept for every repository, an ended one standing over it", () => {
		const ended = every({ state: "ended", at: "2026-12-15T19:00:00.000Z" });

		expect(arrangementFrom(listing(every(), ended), OF)).toBeUndefined();
		expect(arrangementFrom(listing(ended, every()), OF)).toBeUndefined();
	});
});

// A login can be given up and taken by another, who would then hold
// the standing right for every repository. Where a host numbers its
// accounts, the list names the author by that number, said as
// `id:` and the number, which no login can spell.
describe("one for every repository on a host that numbers its accounts", () => {
	/** The node's record of what the list declared for account 1284. */
	const numbered = (over: object = {}) =>
		every({
			key: 'arrangement:["person","harbour.example","id:1284","*"]',
			author: "id:1284",
			...over,
		});
	const BY_NUMBER = { ...OF, account: "1284" };

	it("is read for the change whose author's number the list names", () => {
		const read = arrangementFrom(listing(numbered()), BY_NUMBER);

		expect(read?.mode).toBe("post");
		expect(read?.author).toBe("id:1284");
	});

	it("gives a login nothing where the change says its author's number", () => {
		expect(arrangementFrom(listing(every()), BY_NUMBER)).toBeUndefined();
	});

	it("is not read for another account that took the login", () => {
		const taken = { ...OF, account: "99" };

		expect(arrangementFrom(listing(numbered()), taken)).toBeUndefined();
	});

	it("is not read for a login spelled as the number, or a change that says none", () => {
		const digits = { ...OF, author: "1284" };

		expect(arrangementFrom(listing(numbered()), digits)).toBeUndefined();
		expect(arrangementFrom(listing(numbered()), OF)).toBeUndefined();
	});

	it("is not read at all for a change that says no number there", () => {
		const unsaid = { ...OF, numbered: true };

		expect(arrangementFrom(listing(every()), unsaid)).toBeUndefined();
		expect(arrangementFrom(listing(numbered()), unsaid)).toBeUndefined();
		expect(
			arrangementFrom(listing(every(), pressed()), unsaid)?.repository,
		).toBe("wren/oars");
	});

	it("gives way to one kept for the repository by the author's login", () => {
		const ended = pressed({ state: "ended", at: "2026-12-15T19:00:00.000Z" });

		expect(
			arrangementFrom(listing(numbered(), ended), BY_NUMBER),
		).toBeUndefined();
		expect(
			arrangementFrom(listing(numbered(), pressed({ mode: "show" })), BY_NUMBER)
				?.mode,
		).toBe("show");
	});
});
