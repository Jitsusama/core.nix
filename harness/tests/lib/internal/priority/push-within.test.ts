/**
 * A push read in a checkout the caller names, by the folder each step
 * of a command runs in: the reading a walk of Wharf gets, for any
 * checkout.
 */

import { describe, expect, it } from "vitest";
import {
	pushesHeavy,
	pushesWithin,
} from "../../../../lib/internal/priority/queue.ts";
import { PLACE_TOLD } from "./place-told.ts";

describe("a push in a checkout the caller names", () => {
	const home = "/home/someone";
	const named = (path: string) =>
		path === "/srv/repo" || path.startsWith("/srv/repo/");

	it("is read by the folder each step runs in, as a walk of Wharf is", () => {
		for (const [command, cwd] of [
			["git push origin x", "/srv/repo/src"],
			["git -C /srv/repo push", "/tmp"],
			["cd /srv/repo && git push origin HEAD:refs/heads/x", "/tmp"],
			["git fetch origin && git push --dry-run origin x", "/srv/repo"],
			["git --git-dir=/srv/repo/.git push origin x", "/tmp"],
		] as const) {
			expect(pushesWithin(command, { cwd, home }, named), command).toBe(true);
		}
	});

	it("is not read in another checkout, or of a step that isn't a push", () => {
		for (const [command, cwd] of [
			["git push origin x", "/srv/other"],
			["cd /tmp && git push", "/srv/repo"],
			["git status && git log -1", "/srv/repo"],
			["echo git push", "/srv/repo"],
			// A path named by position is the remote pushed to.
			["git push /srv/repo main", "/srv/other"],
			["git push /srv/repo/.git HEAD:refs/heads/x", "/tmp"],
		] as const) {
			expect(pushesWithin(command, { cwd, home }, named), command).toBe(false);
		}
	});

	it("leaves Wharf's own reading as it was where no checkout is named", () => {
		// For Wharf a path named by position still counts: only a caller
		// that names its own checkout reads it as the remote.
		expect(
			pushesHeavy("git push ~/wharf/git main", {
				...PLACE_TOLD,
				cwd: "/srv/other",
				home,
			}),
			"a Wharf path named by position",
		).toBe(true);
		expect(
			pushesHeavy("git push", { ...PLACE_TOLD, cwd: "/srv/repo", home }),
			"a named checkout is no Wharf",
		).toBe(false);
	});
});
