/**
 * A machine's copy of a hypha sealed as home sealed it: its status,
 * and what its Journey says still stands here.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type CopyHere,
	sealCopyAsHome,
	sealedAs,
} from "../../../../extensions/quest-workflow/sessions/home-seal.ts";

const ID = "QEST-20261101-AAAAA1";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "home-seal-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Write the copy of hypha {@link ID}, active, with `scratch` and `trees`. */
function copy(trees: readonly string[], scratch?: string): CopyHere {
	const dir = join(root, ID);
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "README.md"),
		`---\nid: ${ID}\nkind: quest\nstatus: active\npriority: active\n` +
			"rank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\nsessions: []\n" +
			"---\n\n# A hypha\n\n## Summary\n\nA hypha a worker holds a copy of.\n",
	);
	return { dir, trees, ...(scratch === undefined ? {} : { scratch }) };
}

/** Every folder under `/held` stands on this machine, and no other. */
const stands = (path: string) => path.startsWith("/held");

/** Everything the copy's Journey holds, whichever file an entry went to. */
function journey(dir: string): string {
	const folder = join(dir, "attachments", "journey");
	return readdirSync(folder, { recursive: true, withFileTypes: true })
		.filter((entry) => entry.isFile())
		.map((entry) => readFileSync(join(entry.parentPath, entry.name), "utf8"))
		.join("\n");
}

describe("a status home reads", () => {
	it("seals only where it says the hypha ended", () => {
		expect(sealedAs("concluded")).toBe("concluded");
		expect(sealedAs("retired")).toBe("retired");
		expect(sealedAs("paused")).toBeUndefined();
		expect(sealedAs("active")).toBeUndefined();
		expect(sealedAs(undefined)).toBeUndefined();
	});
});

describe("a copy sealed as home sealed it", () => {
	it("takes home's status and a seal's priority", async () => {
		const here = copy([]);

		const said = await sealCopyAsHome(here, "concluded", stands);

		const readme = readFileSync(join(here.dir, "README.md"), "utf8");
		expect(readme).toContain("status: concluded");
		expect(readme).toContain("priority: someday");
		expect(said).toContain("home's record reads concluded");
		expect(said).toContain("holds no scratch folder or tree of it");
	});

	it("names in its Journey the scratch and each tree that stands here", async () => {
		const here = copy(
			["/held/one", "/gone/two", "/held/three"],
			"/held/scratch",
		);

		await sealCopyAsHome(here, "retired", stands);

		const told = journey(here.dir);
		expect(told).toContain("home's record reads retired");
		expect(told).toContain("Nothing was removed");
		expect(told).toContain("its scratch folder /held/scratch");
		expect(told).toContain("its trees /held/one, /held/three");
		expect(told).not.toContain("/gone/two");
	});

	it("names no scratch that doesn't stand here", async () => {
		const here = copy(["/held/one"], "/gone/scratch");

		const said = await sealCopyAsHome(here, "concluded", stands);

		expect(said).toContain("its tree /held/one");
		expect(said).not.toContain("scratch folder");
	});

	it("says nothing where the README takes no write", async () => {
		const gone: CopyHere = { dir: join(root, "none"), trees: [] };

		expect(await sealCopyAsHome(gone, "concluded", stands)).toBeUndefined();
	});
});
