/**
 * A host that refuses this machine by its address, as its own
 * programs say it: read from their words, and said to whoever asked
 * with what it means, since nothing in "HTTP 403" tells a session
 * that asking again from the same machine can't help.
 */

import { describe, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { run } from "../../../lib/core/exec/index.ts";
import {
	machineRefusedMeans,
	saidMachineRefused,
} from "../../../lib/core/exec/machine-refused.ts";

/** What `gh` writes of a call the owner's list of addresses refuses. */
const API_SAID =
	"gh: Although you appear to have the correct authorization credentials, the `harbour` organization has an IP allow list enabled, and your IP address is not permitted to access this resource. (HTTP 403)";

/** What `git` writes of a fetch refused the same way. */
const GIT_SAID =
	"remote: The repository owner has an IP allow list enabled, and 192.0.2.7 is not permitted to access this repository.\nfatal: unable to access 'https://github.com/harbour/world/': The requested URL returned error: 403";

describe("a host refusing this machine by its address", () => {
	it("is read from what its API says of a refused call", () => {
		expect(saidMachineRefused(API_SAID), "the API's refusal is read").toBe(
			true,
		);
		expect(machineRefusedMeans(API_SAID)).toContain(
			"the host refusing this machine by its address",
		);
	});

	it("is read from what git says of a refused fetch", () => {
		expect(saidMachineRefused(GIT_SAID), "git's refusal is read").toBe(true);
	});

	it.each([
		["a sign-in that lacks a scope", "gh: Resource not accessible (HTTP 403)"],
		["a change that is not there", "gh: Not Found (HTTP 404)"],
		["a list that is named and refuses nothing", "IP allow list enabled"],
	])("is not read from %s", (_what, said) => {
		expect(saidMachineRefused(said), `read as a refusal: ${said}`).toBe(false);
		expect(machineRefusedMeans(said)).toBeUndefined();
	});

	it("is said with what it means where a command of the host's fails so", async () => {
		const exec: Exec = async () => ({ code: 1, stdout: "", stderr: API_SAID });

		const failed = run(exec, "gh", ["api"], "reading pull request 7");

		await expect(failed).rejects.toThrow(/reading pull request 7 failed/);
		await expect(failed).rejects.toThrow(/IP allow list enabled/);
		await expect(failed).rejects.toThrow(
			/asking again from this machine, or another way with the same program, is refused the same/,
		);
	});
});
