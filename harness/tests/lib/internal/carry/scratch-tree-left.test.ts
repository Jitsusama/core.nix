/**
 * A tree a carry was given and left, lying in its quest's scratch,
 * through real git: the carry takes nothing of it as a tree, so its
 * done file names it among what stayed of the scratch, as it names
 * any git checkout there, and passes over only the tree it took.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	detach,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { wrote } from "./support/scratch-archive.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261216-LEFT01";
const SESSION = "01a25000-left-in-scratch";

/** What a done file says stayed of a git checkout in a scratch. */
const CHECKOUT = "a git checkout";

/**
 * A session's carry from a home whose quest's scratch holds notes,
 * a tree on a branch with a commit no remote has, and whatever
 * `others` puts beside it there: what the carry answers, and what
 * its done file says of the scratch. Asked `whole`, it goes all or
 * nothing, but without those others where they are refused.
 */
async function carriedWith(
	others: (
		origin: string,
		scratch: string,
	) => Promise<readonly string[]> = async () => [],
	whole = false,
) {
	const home = folder(made, "home");
	const scratch = join(home, "scratch", QUEST);
	const origin = await bareOrigin(made);
	wrote(scratch, "notes.md", "what was read\n");
	const taken = await cloneAhead(origin, join(scratch, "taken"), "taken");
	const beside = await others(origin, scratch);
	const away = await carryAway({
		exec,
		into: join(scratch, "handover", "kestrel"),
		home,
		quest: QUEST,
		session: { id: SESSION, cwd: home },
		trees: [taken, ...beside],
		...(whole ? { whole, optional: beside } : {}),
		scratch,
	});
	const said = JSON.parse(readFileSync(away.file, "utf8")).scratch;
	return { kinds: away.trees.map((one) => one.kind), said };
}

describe("a tree a carry leaves that lies in its quest's scratch", () => {
	it("is named as staying there where it is on no branch, and the tree taken is passed over", async () => {
		const { kinds, said } = await carriedWith(async (origin, scratch) => {
			const left = await cloneAt(origin, join(scratch, "left"));
			await detach(left);
			return [left];
		});

		expect(kinds).toEqual(["carried", "skipped"]);
		expect(said.stayed).toEqual([
			{ path: "left/", why: CHECKOUT, needed: true },
		]);
		expect(said.stayedNeeded).toBe(1);
		expect(said.files, "the notes went").toBe(1);
	});

	it("is named so too where the carry goes without it for having no origin", async () => {
		const { kinds, said } = await carriedWith(async (origin, scratch) => {
			const alone = await cloneAt(origin, join(scratch, "own"));
			await git(alone, "remote", "remove", "origin");
			return [alone];
		}, true);

		expect(kinds).toEqual(["carried", "refused"]);
		expect(said.stayed).toEqual([
			{ path: "own/", why: CHECKOUT, needed: true },
		]);
	});

	it("is said nowhere where it is gone from the machine, and nothing stays of a scratch whose every tree went", async () => {
		const gone = await carriedWith(async (_, scratch) => [
			join(scratch, "gone"),
		]);
		const all = await carriedWith();

		expect(gone.kinds).toEqual(["carried", "skipped"]);
		expect(gone.said.stayed).toEqual([]);
		expect(all.said.stayed).toEqual([]);
	});
});
