/**
 * Every source file that holds code is loaded by some unit or process
 * test through its imports, save the few named here.
 *
 * A merged run passes a source file main and a head both moved on the
 * word of the tests that reach it (`scripts/both-moved-by-tests.txt`,
 * hgate-run.sh). It hands every such path to one `vitest related` run,
 * which takes each test that reaches any of them, so a file no test
 * reaches passes beside one that a test does, judged by none. This
 * holds how many such files there are: each is named below, and a new
 * one reds here until a test imports it or it is named with the rest.
 *
 * The walk is the host's own (`scripts/host-reach.ts`): a static
 * import or re-export that isn't type-only, a side-effect import and a
 * dynamic import of a literal, which is what the runner follows too.
 * It starts at every test of the unit and process lanes, so not at the
 * browser's, which a merged run doesn't run.
 *
 * A file that declares no function, constant, class or enum holds
 * types alone and is left out: nothing loads a type, and the merged
 * run's rules run the type check over what git made of the two.
 *
 * Each file named below is an extension's entry, or a module only that
 * entry imports. The merged run's rules load every extension (`pnpm
 * load-check`), so these are loaded over the join and run by nothing:
 * what a host's test would find in one is given up, as the list's
 * header says of every source file.
 *
 * What this doesn't hold: that a test which reaches a file runs the
 * lines two changes wrote in it.
 */

import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { relativeImports } from "../../../scripts/host-reach.ts";
import { sourceFiles } from "../../../scripts/ts-import-specifiers.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** Source files with code that no unit or process test reaches. */
const LOADED_ALONE = [
	"extensions/budget-file-provider/index.ts",
	"extensions/compaction-selection-provider/index.ts",
	"extensions/content-viewer-widget/index.ts",
	"extensions/image-budget-workflow/index.ts",
	"extensions/install-check-workflow/index.ts",
	"extensions/install-check-workflow/notice.ts",
	"extensions/issue-guardian/index.ts",
	"extensions/mermaid-widget/index.ts",
	"extensions/model-roles-workflow/index.ts",
	"extensions/panel-zoom-widget/index.ts",
	"extensions/production-cloud-guardian/index.ts",
	"extensions/stray-output-workflow/index.ts",
];

/** A declaration that runs or is called, at the start of a line. */
const CODE =
	/^\s*(?:export\s+)?(?:default\s+)?(?:async\s+)?(?:function|const|let|var|class|enum)\b/m;

/** Every file the tests of the two lanes load, by the host's walk. */
function reachedByTests(): Set<string> {
	const seen = new Set<string>();
	const waiting = sourceFiles(ROOT, ["tests"]).filter(
		(file) =>
			file.endsWith(".test.ts") &&
			!relative(ROOT, file).startsWith("tests/core/browser/"),
	);
	for (let file = waiting.pop(); file !== undefined; file = waiting.pop()) {
		if (seen.has(file) || !existsSync(file)) continue;
		seen.add(file);
		for (const specifier of relativeImports(readFileSync(file, "utf8")))
			waiting.push(resolve(dirname(file), specifier));
	}
	return seen;
}

describe("the source's files that hold code", () => {
	it("are each reached by a test, save those named as loaded alone", () => {
		const reached = reachedByTests();
		const unreached = sourceFiles(ROOT, ["extensions", "lib"])
			.filter(
				(file) =>
					!/\.d\.m?ts$/.test(file) &&
					!reached.has(file) &&
					CODE.test(readFileSync(file, "utf8")),
			)
			.map((file) => relative(ROOT, file))
			.sort();
		expect(unreached).toEqual(LOADED_ALONE);
	});
});
