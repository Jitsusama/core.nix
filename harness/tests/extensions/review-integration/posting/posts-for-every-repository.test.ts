/**
 * What the person's list declared for an author on every repository
 * of a host is obeyed by the tools that post, and on a forge that
 * numbers its accounts only for the account the list names by its
 * number. A login can be given up and taken by another account, who
 * would otherwise hold a standing right to posts in the person's name
 * on every repository there.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { useStandInNode } from "../../../support/worker-node.ts";
import {
	answered,
	REFUSED,
	windowHolding,
} from "../../support/asked-review.ts";
import {
	arranged,
	MINUTE,
	made,
	nodeHolding,
	over,
	wentOn,
} from "../../support/bidden-node.ts";

/** What the list declared for morgan on every repository, as a node lists it. */
const everywhere = (more: object = {}) =>
	arranged({ repository: "*", by: "declared", surface: "root", ...more });

/**
 * Morgan's change `pull` as its forge answers it where it says the
 * number of their account. Keyed apart from the answer the session
 * lays itself, and before it, so this one is found first.
 */
const numbered = (pull: number, account: number) => {
	const plain = answered(pull)[`Harbour/wharf/pulls/${pull}`]?.stdout ?? "{}";
	return {
		[`wharf/pulls/${pull}`]: {
			stdout: JSON.stringify({
				...JSON.parse(plain),
				user: { login: "morgan", id: account },
			}),
		},
	};
};

useStandInNode();
beforeEach(() => rmSync(postedFile(), { force: true }));
afterEach(() => rmSync(packageConfigPath(), { force: true }));

describe("a session nobody is behind, on a change whose author the list names for every repository", () => {
	it("posts where the list names the account by the number the change says", async () => {
		const at = made(MINUTE);
		await nodeHolding({
			bidding: [],
			arrangement: [everywhere({ author: "id:1284", at })],
		});
		const { reviews, posts } = over(
			4141,
			windowHolding(),
			numbered(4141, 1284),
		);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "arrangement", surface: "root", at }]);
	});

	it("posts nothing where the list names a login, which another account can take", async () => {
		await nodeHolding({ bidding: [], arrangement: [everywhere()] });
		const { reviews, posts } = over(
			4142,
			windowHolding(),
			numbered(4142, 1284),
		);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("posts nothing for another account that took the login", async () => {
		await nodeHolding({
			bidding: [],
			arrangement: [everywhere({ author: "id:1284" })],
		});
		const { reviews, posts } = over(4143, windowHolding(), numbered(4143, 99));

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("posts nothing where the change says no number on a forge that numbers its accounts", async () => {
		await nodeHolding({ bidding: [], arrangement: [everywhere()] });
		const { reviews, posts } = over(4144);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});
});
