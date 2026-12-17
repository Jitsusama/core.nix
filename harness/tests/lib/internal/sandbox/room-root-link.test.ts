/**
 * A cloud room's root is the folder itself. One that is a link leads
 * wherever whoever can write beside it points it, so pi's git accepts
 * no repository under a root reached by one, though the same room by
 * its own path is accepted.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	renameSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { gitRun } from "../../../../lib/internal/sandbox/tree-git.ts";
import { freshRepo } from "../../../support/git-fixture.ts";
import { roomAt } from "../../../support/room-disk.ts";

describe("a room whose root is reached by a link", () => {
	let scratch: string;
	let real: string;
	let linked: string;

	beforeAll(async () => {
		scratch = realpathSync(mkdtempSync(join(tmpdir(), "room-root-link-")));
		real = join(scratch, "atoll");
		linked = join(scratch, "by-link");
		mkdirSync(join(real, "reef.git", "objects"), { recursive: true });
		mkdirSync(join(real, "src"), { recursive: true });
		renameSync(await freshRepo(), join(real, "src", "skiff"));
		symlinkSync(real, linked);
	});

	afterAll(() => {
		rmSync(scratch, { recursive: true, force: true });
	});

	/** Whether pi's git is refused in the room's checkout, the room told as at `root`. */
	const refusedAt = (root: string): boolean => {
		const rules = {
			home: join(scratch, "home"),
			fenced: true,
			trees: join(scratch, "home", "trees"),
			room: roomAt(root),
		};
		return "refused" in gitRun(join(root, "src", "skiff"), ["status"], rules);
	};

	it("is accepted by its own path", () => {
		expect(refusedAt(real), "the room's checkout by the folder itself").toBe(
			false,
		);
	});

	it("is refused by the link", () => {
		expect(refusedAt(linked), "the same checkout by the link").toBe(true);
	});
});
