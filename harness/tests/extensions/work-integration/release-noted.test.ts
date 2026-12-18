/**
 * What a release leaves for the session's next carry to say.
 *
 * A machine a session was carried from and came back to holds a copy
 * of each tree that carry left, and carried it back to a session that
 * had released it meanwhile (18 December, sixteen of twenty). A
 * release that goes through is noted for the session, so its next
 * done file from here says the tree was given back
 * (lib/internal/carry/released.ts); one that is refused notes nothing.
 */

import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";
import { forgetTreeBroker } from "../../../extensions/work-integration/broker.ts";
import { withinHome } from "../../../lib/internal/carry/handover.ts";
import { releasedBy } from "../../../lib/internal/carry/released.ts";
import { CARRIED, treeRecordDir } from "../../../lib/internal/work-records.ts";
import { HEADLESS } from "../support/review-extension.ts";
import { cut, work } from "./worked.ts";

/** The session these cases run in. */
const session = (): string => HEADLESS.sessionManager.getSessionId();

it("notes the tree a session released, as its done file would name it", async () => {
	const { key, path } = await cut();

	const released = await work({ action: "release", tree: key });

	expect(released.details, "what the answer carries").toMatchObject({
		released: key,
	});
	expect(existsSync(path), "the tree's folder").toBe(false);
	expect(releasedBy(session())).toEqual([withinHome(path, homedir())]);
});

it("notes each of two trees released, the first first", async () => {
	const one = await cut("topic-one");
	const two = await cut("topic-two");

	await work({ action: "release", tree: one.key });
	await work({ action: "release", tree: two.key });

	expect(releasedBy(session())).toEqual(
		[one.path, two.path].map((path) => withinHome(path, homedir())),
	);
});

it("notes nothing of a tree whose release is refused", async () => {
	const { key, path } = await cut();
	// A carry's own record of it, which the tool gives no tree back by.
	const [name] = readdirSync(treeRecordDir());
	const file = join(treeRecordDir(), name ?? "");
	const { owners: _, ...rest } = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(
		file,
		JSON.stringify({
			...rest,
			providerId: CARRIED,
			sessions: [session()],
			arrived: { stood: "a-folder", carries: ["a-carry"] },
		}),
	);
	forgetTreeBroker();

	const released = await work({ action: "release", tree: key });

	expect(released.details, "what the answer carries").toHaveProperty("error");
	expect(existsSync(path), "the tree's folder").toBe(true);
	expect(releasedBy(session())).toEqual([]);
});
