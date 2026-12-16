/**
 * A session's start ages every session's page captures: one nothing
 * wrote in for over a week goes, in a folder whose owner still runs.
 */
import {
	existsSync,
	lutimesSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it } from "vitest";
import webSearchIntegration from "../../../extensions/web-search-integration/index.ts";
import {
	agedBundlesStamp,
	countedBundlesMark,
} from "../../../lib/core/web/aging.ts";
import { BUNDLE_ROOT } from "../../../lib/core/web/envelope/sink.ts";
import { removeTree } from "../../../lib/internal/files/remove-tree.ts";
import { extensionRunner } from "../../support/extension-runner.ts";
import { until } from "../../support/until.ts";

const DAY = 24 * 60 * 60 * 1000;

/** A conversation some live owner still holds, by its folder's name. */
const HELD = "0190a6f4-7b1c-7c3e-9d2a-5f1e8b7c6d0a";

const cleanups: Array<() => void> = [];
afterEach(() => {
	for (const cleanup of cleanups.splice(0).reverse()) cleanup();
});

/** A capture in the held conversation's folder, written `days` ago. */
function capture(name: string, days: number): string {
	const dir = join(BUNDLE_ROOT, HELD, name);
	mkdirSync(dir, { recursive: true });
	cleanups.push(() => removeTree(join(BUNDLE_ROOT, HELD)));
	const file = join(dir, "dom.html");
	writeFileSync(file, "<p/>");
	const when = new Date(Date.now() - days * DAY);
	lutimesSync(file, when, when);
	lutimesSync(dir, when, when);
	return dir;
}

it("takes a capture a week unwritten at a start, and keeps one written since", async () => {
	const stale = capture("r-aaaaaa", 8);
	const fresh = capture("r-bbbbbb", 6);
	// A machine one of whose passes counted a capture and ended, which
	// a taking follows, and a pass long enough ago to hold this one
	// off no more.
	const before = Date.now() - 2 * DAY;
	writeFileSync(
		agedBundlesStamp(BUNDLE_ROOT),
		JSON.stringify({ began: before, ended: before }),
	);
	writeFileSync(
		countedBundlesMark(BUNDLE_ROOT),
		JSON.stringify({ counted: before }),
	);
	cleanups.push(() => rmSync(agedBundlesStamp(BUNDLE_ROOT), { force: true }));
	cleanups.push(() => rmSync(countedBundlesMark(BUNDLE_ROOT), { force: true }));
	const loaded = extensionRunner(webSearchIntegration, process.cwd());

	await loaded.start();

	// The pass is over once its stamp says when it ended: only then is
	// what stands what it kept.
	await until("the pass to end", () => {
		try {
			const said: unknown = JSON.parse(
				readFileSync(agedBundlesStamp(BUNDLE_ROOT), "utf8"),
			);
			return typeof said === "object" && said !== null && "folders" in said;
		} catch {
			// Not stamped yet, or half written.
			return false;
		}
	});
	expect(existsSync(stale), `${stale} is gone`).toBe(false);
	expect(existsSync(fresh), `${fresh} is kept`).toBe(true);
	expect(
		existsSync(join(BUNDLE_ROOT, HELD)),
		"the conversation's folder stands",
	).toBe(true);
	expect(loaded.errors).toEqual([]);
});
