/**
 * No code asks whether a tool is the hypha tool by its old name.
 *
 * The quest tool became hypha on 16 December 2026 and still answers to
 * the name it had, and it rewords a call before any guard reads it. A
 * guard that compared a tool's name with `"quest"` then missed every
 * call made under the new name, and one that matched an act by its old
 * word missed every act said by the new one. Two did, on the day: the
 * safe word's guard let a start of sessions through a stop, and the
 * bound on a cell nobody asked for let it start a session carrying no
 * bound. The second was written by another cell while the rename
 * waited at its gate, where no reading made before could find it.
 *
 * So the question has one place: `isHyphaTool` in
 * lib/core/quest/said.ts answers for both names, and `keptAction`
 * beside it reads an act by the word the workflow keeps. A line that
 * compares a tool's name with the old one is refused here, in the
 * gate of the head that writes it.
 *
 * Only a comparison written on one line is found: `tool === "quest"`
 * and its like. A `case "quest":` is passed by, since the same words
 * name a kind of reach, source and scope in a dozen switches; a set of
 * tool names holding it is not found either.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { OLD_TOOL } from "../../../lib/core/quest/said.ts";
import { packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The code read: what a session runs, and never the table itself. */
const READ = /^(?:extensions|lib|host)\/.*\.m?ts$/;
const TABLE = "lib/core/quest/said.ts";

/** A tool's name compared with the old one, either way round. */
const COMPARED = new RegExp(
	`\\b(?:tool|toolName|tool_name)\\s*[!=]==?\\s*["'\`]${OLD_TOOL}["'\`]` +
		`|["'\`]${OLD_TOOL}["'\`]\\s*[!=]==?\\s*(?:\\w+\\.)*(?:tool|toolName|tool_name)\\b`,
);

/** How long a read of the whole package may take on a busy machine. */
const WALK = { timeout: 60_000 };

describe("the hypha tool", () => {
	it("is asked for by isHyphaTool, never by the name it had", WALK, () => {
		const found = packageFiles(ROOT)
			.filter((file) => READ.test(file) && file !== TABLE)
			.flatMap((file) =>
				readFileSync(join(ROOT, file), "utf8")
					.split("\n")
					.flatMap((line, index) =>
						COMPARED.test(line)
							? [
									`${file}:${index + 1} compares a tool's name with "${OLD_TOOL}": ask isHyphaTool (${TABLE}), and read its act through keptAction`,
								]
							: [],
					),
			);

		expect(found).toEqual([]);
	});

	it("finds the comparison either way round, and no kind or path", () => {
		const compared = [
			'const starts = tool === "quest" && STARTS.test(action);',
			'if (event.toolName !== "quest") return;',
			'if ("quest" === event.toolName) return;',
		];
		const other = [
			'if (here.kind === "quest") return;',
			'case "quest":',
			'import { state } from "../quest-workflow/state.ts";',
			"if (isHyphaTool(event.toolName)) return;",
		];

		expect(
			[...compared, ...other].filter((line) => COMPARED.test(line)),
		).toEqual(compared);
	});
});
