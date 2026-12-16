/**
 * Moving a tree's files out of it walks through no link: what stands
 * on the way to a file by the time it is moved is looked at again, since
 * the read that listed it is older than the move.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, expect, it } from "vitest";
import { moveOut } from "../../../../lib/core/work/set-aside/move-out.ts";
import { disposeRepo } from "../../../support/git-fixture.ts";
import {
	aside,
	type Bench,
	bench,
	cutTree,
	writtenLater,
} from "./support/cut-aside.ts";

const made: Bench[] = [];
afterEach(() => {
	for (const at of made.splice(0)) {
		disposeRepo(at.repo);
		rmSync(at.root, { recursive: true, force: true });
	}
});

/** A tree set aside holding `notes/late.md`, and where its files go. */
async function setAside(): Promise<{ at: Bench; tree: string; out: string }> {
	const at = await bench();
	made.push(at);
	const cut = await cutTree(at, "snapshot-a");
	writtenLater(join(cut, "notes/late.md"), "written by a reader\n");
	const tree = aside(at, cut);
	return { at, tree, out: join(at.keptOut, basename(tree)) };
}

/** Whether anything stands at `path`, in a word a failure can say. */
function there(path: string): "there" | "gone" {
	return existsSync(path) ? "there" : "gone";
}

it("moves a file out under its own path, beside a copy of the tree's `.git-was`", async () => {
	const { tree, out } = await setAside();

	const went = await moveOut(tree, ["notes/late.md"], out);

	expect(went).toMatchObject({ moved: ["notes/late.md"] });
	expect(went.bytes).toBeGreaterThan(0);
	expect(readFileSync(join(out, "notes/late.md"), "utf8")).toBe(
		"written by a reader\n",
	);
	expect(readFileSync(join(out, ".git-was"), "utf8")).toBe(
		readFileSync(join(tree, ".git-was"), "utf8"),
	);
	expect(there(join(tree, "notes/late.md"))).toBe("gone");
});

it("moves nothing through a link put on the way to a file after it was read", async () => {
	const { at, tree, out } = await setAside();
	const elsewhere = join(at.root, "elsewhere");
	mkdirSync(elsewhere);
	writeFileSync(join(elsewhere, "late.md"), "somebody else's\n");
	// What ran in the tree swaps its folder for a link once it was listed.
	renameSync(join(tree, "notes"), join(tree, "notes-was"));
	symlinkSync(elsewhere, join(tree, "notes"));

	const went = await moveOut(tree, ["notes/late.md"], out);

	expect(went).toEqual({
		moved: [],
		bytes: 0,
		stuck: "notes/late.md",
		why: "a link stands on the way to it",
	});
	expect(readdirSync(elsewhere)).toEqual(["late.md"]);
	expect(there(join(out, "notes"))).toBe("gone");
});

it("writes again a copy of `.git-was` an earlier move left short", async () => {
	const { tree, out } = await setAside();
	mkdirSync(out, { recursive: true });
	// As a disk that filled leaves one: made, and never written.
	writeFileSync(join(out, ".git-was"), "");

	await moveOut(tree, ["notes/late.md"], out);

	expect(readFileSync(join(out, ".git-was"), "utf8")).toBe(
		readFileSync(join(tree, ".git-was"), "utf8"),
	);
});

it("stops where it is told to, saying which file it had come to", async () => {
	const { tree, out } = await setAside();
	const paths: string[] = [];
	for (let file = 0; file < 300; file++) {
		paths.push(`many/f${String(file).padStart(3, "0")}.md`);
		writtenLater(join(tree, paths[file] ?? ""), "late\n");
	}

	const went = await moveOut(tree, paths, out, () => "a switch");

	expect(went).toMatchObject({
		stuck: "many/f256.md",
		why: "the run stopped for a switch",
	});
	expect(went.moved).toHaveLength(256);
	expect(there(join(tree, "many/f256.md"))).toBe("there");
});

it("moves no file whose path climbs out of the tree", async () => {
	const { at, tree, out } = await setAside();
	writeFileSync(join(at.stranded, "beside.md"), "another tree's\n");

	const went = await moveOut(tree, ["../beside.md"], out);

	expect(went).toMatchObject({ moved: [], stuck: "../beside.md" });
	expect(there(join(at.stranded, "beside.md"))).toBe("there");
});

it("stops at the first file that won't go, saying which went before it", async () => {
	const { tree, out } = await setAside();
	writeFileSync(join(tree, "first.md"), "one\n");
	mkdirSync(join(out, "notes"), { recursive: true });
	writeFileSync(join(out, "notes/late.md"), "kept by an earlier run\n");

	const went = await moveOut(tree, ["first.md", "notes/late.md"], out);

	expect(went).toMatchObject({
		moved: ["first.md"],
		stuck: "notes/late.md",
		why: `something already stands at ${join(out, "notes/late.md")}`,
	});
	expect(readFileSync(join(out, "notes/late.md"), "utf8")).toBe(
		"kept by an earlier run\n",
	);
	expect(there(join(tree, "notes/late.md"))).toBe("there");
});
