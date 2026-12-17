import { mkdtempSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { describe, expect, it } from "vitest";
import { copiedAside } from "../../../../lib/core/web/cookies/extract.ts";

/**
 * A reader that runs with the person's home hidden, as the one the
 * person's own machine runs for another's, names the folder its copy
 * of Chrome's cookie file is made in.
 */
describe("a copy of Chrome's cookie file made in a folder its reader names", () => {
	it("is made there, the reader's alone, and goes when it is done with", () => {
		const folder = mkdtempSync(join(tmpdir(), "copied-into-"));
		const cookies = join(folder, "Cookies");
		writeFileSync(cookies, "sealed\n");
		const into = join(folder, "copies");

		const copy = copiedAside(cookies, into);

		expect(dirname(dirname(copy?.db ?? ""))).toBe(into);
		expect(statSync(into).mode & 0o777).toBe(0o700);
		copy?.remove();
		expect(readdirSync(into)).toEqual([]);
	});
});
