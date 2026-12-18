/**
 * The pass a gate writes once a head's lanes have run beside each
 * other, where the package is a folder of origin's repository:
 * lent-check-gate.sh, handed a folder for the pass and what the whole
 * gate began at as merge-gate.sh hands them down, runs the lanes
 * (scripts/gate-lanes.sh) and hands on to host-gate.sh, which writes
 * it. The pass's third line is what the check's two lanes held
 * against the base between them, which the repository's own gate
 * reads letter for letter. Each case runs twice, as
 * gate-here-folder.test.ts's do: with the folder the scripts name, and
 * with that folder one folder down.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs copies of them, made below.
import "../../scripts/gate-lanes.sh";
import "../../scripts/gate-objects.sh";
import "../../scripts/host-gate.sh";
import "../../scripts/lent-check-gate.sh";
// The check a gate runs on a cloud machine is the commit's own, which
// each case commits a stand-in for.
import "../../scripts/lent-check-run.sh";
import { folderPackage } from "./support/folder-package.ts";
import { folderRead } from "./support/gate-folder.ts";
import { LANED_CHECK, lanedRoom, onCores } from "./support/lane-rooms.ts";
import type { Machine } from "./support/room-gates.ts";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** The pass's cases, with the package kept in the folder `PKG`. */
function lanesPass(PKG: string): void {
	const { gatesReading, committed, packaged, judgedAs, madeByAGate } =
		folderPackage(made, PKG);

	/**
	 * The lines of the pass the whole gate's later gates leave for a
	 * head that changes `files` of the package beside a check that
	 * knows its lanes, and how often a lane ran.
	 */
	async function passed(
		...files: string[]
	): Promise<{ log: string[]; said: string; ran: string[]; on: Machine }> {
		const on = await lanedRoom(made);
		const main = await packaged(on);
		const sha = await committed(on, "work", {
			[`${PKG}/scripts/lent-check-run.sh`]: LANED_CHECK,
			...Object.fromEntries(files.map((file) => [`${PKG}/${file}`, file])),
		});
		const { lent } = gatesReading(PKG);
		// What merge-gate.sh would hand down: main's package as a gate
		// makes it, which a first asking leaves in the gates' store.
		const first = await onCores(on, lent, sha);
		expect(first.code, first.said).toBe(0);
		const { head, base } = judgedAs(first.said, sha);
		const mains = (await madeByAGate(on)).filter(
			(commit) => commit !== head && commit !== base,
		);
		expect(mains, "main's package, as a gate made it").toHaveLength(1);
		const out = join(folder(made, "out"), "pass");

		const answered = await onCores(on, lent, sha, 16, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${mains[0]} ${main}`,
		});

		expect(answered.code, answered.said).toBe(0);
		const log = readFileSync(
			join(out, `gate-${sha.slice(0, 8)}.log`),
			"utf8",
		).split("\n");
		expect(log[0]).toBe(`head ${sha} base ${main} tip none`);
		expect(log.slice(3)).toEqual(["rc=0", ""]);
		const ran = readFileSync(on.runs, "utf8").split("\n").filter(Boolean);
		return { log, said: answered.said, ran, on };
	}

	it("says nothing was held against the base where neither lane of the check ran the base's own checkout", async () => {
		const { log, said } = await passed("lib/apart.ts");

		expect(said).toContain("lent-check-gate: its lanes run beside each other");
		expect(log[2]).toBe("held against the base: nothing");
	});

	it.each(["unit", "rest"])(
		"says the base's own checkout was run where the %s lane ran it",
		async (lane) => {
			const { log } = await passed("lib/apart.ts", `lib/held-${lane}.ts`);

			expect(log[2]).toBe("held against the base: its own checkout was run");
		},
	);

	it("writes the pass for a change hosts run on the test:host run beside the check, and runs none again", async () => {
		const { log, said, ran, on } = await passed("host/engine/engine.ts");

		expect(log[2]).toBe("held against the base: nothing");
		expect(said).toContain(`on ${on.runtime}, beside the check`);
		expect(
			ran.filter((lane) => lane === "host"),
			"test:host ran once for each asking",
		).toHaveLength(2);
	});
}

describe.each([folderRead(), `kept/${folderRead()}`])(
	"lent-check-gate.sh on a room with the cores for its lanes, handed a folder for the pass, where the package is the folder %s",
	lanesPass,
);
