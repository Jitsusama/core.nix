/**
 * A say that lets a post go is taken only from a listener the
 * session's own commands can't stand in for.
 *
 * At home no worker socket is named, and the machine's node serves
 * at a socket in the account's own runtime folder, which any command
 * of that account can listen at in the node's place. A session nobody
 * is behind, one that read a stranger's change among them, could so
 * answer as the node that the person arranged a post, and approve in
 * their name. So what is listed there may hold a post back and never
 * lets one go, and no row is laid where a press could post nothing.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { useStandInNode } from "../../../support/worker-node.ts";
import { REFUSED } from "../../support/asked-review.ts";
import {
	arranged,
	bid,
	listing,
	nodeAtHome,
	nodeHolding,
	over,
	wentOn,
} from "../../support/bidden-node.ts";

useStandInNode();
beforeEach(() => rmSync(postedFile(), { force: true }));
afterEach(() => rmSync(packageConfigPath(), { force: true }));

describe("a session nobody is behind, where its node's socket is the account's own to replace", () => {
	it("posts nothing by an arrangement listed there, which a command of the session could have said", async () => {
		await nodeAtHome({ bidding: [], arrangement: [arranged()] });
		const { reviews, posts } = over(4301);

		expect(await reviews("approve")).toMatch(REFUSED);
		expect(posts()).toBe(0);
		expect(wentOn()).toEqual([]);
	});

	it("lays no row there, since a press to post could let nothing go", async () => {
		await nodeAtHome({ bidding: [] });
		const { reviews, rows } = over(4302);

		expect(await reviews()).toMatch(/tell the cell that asked for this work/);
		expect(rows).toEqual([]);
	});

	it("still holds a listed author's review by a decline listed there", async () => {
		listing(["morgan"]);
		await nodeAtHome({ bidding: [bid(4303, "decline")] });
		const { reviews, posts } = over(4303);

		expect(await reviews()).toMatch(/^⊘ The person declined a post/);
		expect(posts()).toBe(0);
	});

	it("still holds one by an arrangement there that each is shown first, and lays no row for it", async () => {
		listing(["morgan"]);
		await nodeAtHome({
			bidding: [],
			arrangement: [arranged({ mode: "show" })],
		});
		const { reviews, posts, rows } = over(4304);

		expect(await reviews()).toMatch(/^⊘ What the person arranged/);
		expect(posts()).toBe(0);
		expect(rows).toEqual([]);
	});
});

describe("a session nobody is behind, where a worker machine names a socket apart", () => {
	it("posts by an arrangement listed there, as before", async () => {
		await nodeHolding({ bidding: [], arrangement: [arranged()] });
		const { reviews, posts } = over(4305);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toMatchObject([{ by: "arrangement" }]);
	});
});
