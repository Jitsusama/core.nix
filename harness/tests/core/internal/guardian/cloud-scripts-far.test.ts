import { afterEach, describe, expect, it, vi } from "vitest";
import {
	LONGEST_PATH,
	Spellings,
} from "../../../../lib/core/internal/guardian/cloud-script-steps.ts";
import { judgeWithScripts } from "../../../../lib/core/internal/guardian/cloud-scripts.ts";
import type { CloudJudgement } from "../../../../lib/core/internal/guardian/production-cloud-gate.ts";

// What a text runs as it stands is placed for nothing, so it must do
// no more than the text is long (cloud-scripts-once.test.ts has the
// rest of that round). Past the longest path each `cd` made its folder
// anew, as long as all before it: 28,000 of them wrote three thousand
// million characters of folder for one file, and sixteen such files held
// a command a quarter of a minute and more. This was a bound in seconds
// until four lent rooms under load failed it with no fault in the
// code. It counts the work now, which no machine's load moves:
// the folders the `cd`s lead to, and how long each is written.

// A made-up production project, as the person's settings would name one.
const PROD: CloudJudgement = {
	projects: [{ id: "acme-prod", number: "111122223333" }],
};

/** How many files one command is read through. */
const FILES = 16;

/** How many `cd`s each file makes past the longest path. */
const MOVES = 28_000;

// A name past the longest path.
const PAST = "l".repeat(LONGEST_PATH + 1);

/**
 * How long the folder is written that stands for every one past the
 * longest path: four characters before a path's length of steps.
 */
const FARTHEST = LONGEST_PATH + 4;

/** File `file`: a `cd` past the longest path, then `MOVES` more, each to a folder no other names. */
const far = (file: number) =>
	`cd ${PAST}\n${Array.from({ length: MOVES }, (_, at) => `cd f${file}n${at}\n`).join("")}`;

/** The paths asked for, in order. */
const asked: string[] = [];

const read = (path: string) => {
	asked.push(path);
	const file = /^far(\d+)\.sh$/.exec(path)?.[1];
	return file === undefined ? undefined : far(Number(file));
};

afterEach(() => {
	vi.restoreAllMocks();
	asked.length = 0;
});

describe("files of `cd`s past the longest path, placed for nothing", () => {
	it("leads each `cd` of sixteen full files once, to a folder no longer than the farthest", () => {
		const place = Spellings.prototype.place;
		let led = 0;
		vi.spyOn(Spellings.prototype, "place").mockImplementation(function (
			this: Spellings,
			as,
			at,
		) {
			led += 1;
			// Said here and not after: grown without end, the folders of
			// one file alone are three thousand million characters.
			if (at.length > FARTHEST)
				throw new Error(
					`\`cd\` ${led} led to a folder written ${at.length} characters long, past the ${FARTHEST} that stand for every folder too far to follow`,
				);
			return place.call(this, as, at);
		});
		const command = Array.from(
			{ length: FILES },
			(_, file) => `bash far${file}.sh`,
		).join("; ");

		judgeWithScripts(command, PROD, read);

		expect(asked).toEqual(
			Array.from({ length: FILES }, (_, file) => `far${file}.sh`),
		);
		// Each file's `cd`s in main's reading and in the one beside it.
		expect(led).toBe(2 * FILES * (MOVES + 1));
	}, 30_000);
});
