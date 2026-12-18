/**
 * A cloud machine's layout said on one line, over real folders: what
 * a config that takes the fences' hold off a machine's work folder is
 * told of it, and that one which takes nothing off is told nothing.
 */

import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { roomWorkFolder } from "../../../../lib/internal/room/place.ts";
import { roomSaid } from "../../../../lib/internal/room/said.ts";

const made: string[] = [];

afterEach(() => {
	for (const folder of made.splice(0)) {
		rmSync(folder, { recursive: true, force: true });
	}
});

/** A cloud machine's disk laid under a fresh folder, marked by `store`. */
function machine(store = "reef.git") {
	const top = mkdtempSync(join(tmpdir(), "room-said-"));
	made.push(top);
	const root = join(top, "atoll");
	mkdirSync(join(root, store, "objects"), { recursive: true });
	mkdirSync(join(root, "trees"), { recursive: true });
	return { top, root, layout: { root, store, repositories: [] } };
}

const UNKEPT = "no fence keeps the work folder there";

describe("a cloud machine's layout, said on a machine laid out as one", () => {
	it("says nothing more of a config that tells the layout the machine has", () => {
		const { layout } = machine();
		expect(roomSaid(layout, undefined, layout)).toBe(
			`Where a cloud machine keeps what its sessions share: under ${layout.root}, marked by reef.git there, with no further folder of repositories, its trees reached from no home, and no cloud machine known by its name`,
		);
	});

	it("says a told store the machine doesn't have leaves its work folder unkept, and what to tell", () => {
		const { layout } = machine();
		const said = roomSaid({ ...layout, store: "shoal.git" }, undefined, layout);
		expect(said).toContain(UNKEPT);
		expect(said).toContain(
			`tell ${layout.root} as the root and reef.git as the store, or move what the machine's sessions share`,
		);
	});

	it("says so of a told root the machine doesn't have", () => {
		const { top, layout } = machine();
		const said = roomSaid(
			{ ...layout, root: join(top, "holm") },
			undefined,
			layout,
		);
		expect(said).toContain(UNKEPT);
	});

	it("says nothing more where neither layout marks the machine", () => {
		const { top, layout } = machine();
		const elsewhere = { ...layout, root: join(top, "holm") };
		expect(
			roomSaid(layout, undefined, elsewhere),
			"told the machine's own",
		).not.toContain("fence");
		expect(
			roomSaid(elsewhere, undefined, { ...layout, root: join(top, "ebb") }),
			"neither marks it",
		).not.toContain("fence");
	});
});

describe("a cloud machine's layout whose root is a link", () => {
	it("marks no cloud machine on the real disk, and the line says what to tell", () => {
		const { top, root, layout } = machine();
		const linked = { ...layout, root: join(top, "link") };
		symlinkSync(root, linked.root);

		expect(roomWorkFolder(undefined, linked), "by the link").toBeUndefined();
		expect(roomWorkFolder(undefined, layout), "by the folder").toBe(
			join(root, "trees", ".pi-work"),
		);
		const told = roomSaid(linked, undefined, linked);
		expect(told).toContain(
			`${linked.root} is a link on this machine, and a root is read as the folder itself, so the machine is read as no cloud machine and no fence keeps a work folder under it: tell the folder the link leads to as the root`,
		);
		expect(roomSaid(undefined, undefined, linked), "untold").toContain(
			"tell the folder the link leads to as the root",
		);
	});
});
