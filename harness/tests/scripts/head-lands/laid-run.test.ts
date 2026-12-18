/**
 * scripts/head-lands/laid-run.sh, the one run a writer lays for its head:
 * the gate at what git makes of main and the head beside the checks
 * the change moved, a merged run only where main moved the folder
 * meanwhile, the gate again where that can't weigh the move, and the
 * repository's own gate asked last, with what each left named to it.
 * Run in a run folder of the test's own against an origin whose main
 * holds a stand-in for the gate, with stand-ins on the path for the
 * checks and the repository's gate, each of which writes down what it
 * was told and ends as the case says.
 */

import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs changes alone.
import "../../../scripts/head-lands/laid-run.sh";
// The gate's stand-in, read as text for the main a machine holds.
import "./gate-stand-in.sh";
import { program } from "../support/gate-there.ts";
import { keptGone, pushed, read, SLOW } from "../support/hgate-run.ts";
import { bash, PACKAGE, type Road, RUN, withRoad } from "./support/road.ts";

afterEach(keptGone);

/** The gate's stand-in, as a machine's main holds it. */
const GATE = readFileSync(
	join(import.meta.dirname, "gate-stand-in.sh"),
	"utf8",
);
/**
 * A stand-in that writes its words and the two folders it was named,
 * says what the case has it say, stays as long as the case has it
 * stay, and ends as told.
 */
const tool = (name: string): string =>
	`#!/usr/bin/env bash\necho "$* gate=\${HARNESS_GATE_OUT:-} merged=\${HARNESS_MERGED_OUT:-}" >> "$FAKE_SAID/${name}"\n[ "$1" = needs ] && exit 0\necho "\${FAKE_SAYS:-}"\nsleep "\${FAKE_STAYS:-0}"\nexit "\${FAKE_${name.toUpperCase().replace("-", "_")}:-0}"\n`;
/**
 * merge-net's stand-in: as the one above, but for its ready, which says
 * and ends as the case has the ask of its number say and end
 * (FAKE_READY_SAYS_<n>, FAKE_READY_ENDS_<n>), and as every ask does
 * where the case names none for it.
 */
const NET = `#!/usr/bin/env bash
echo "$* gate=\${HARNESS_GATE_OUT:-} merged=\${HARNESS_MERGED_OUT:-}" >> "$FAKE_SAID/merge-net"
[ "$1" = needs ] && exit 0
count=$(grep -c '^ready ' "$FAKE_SAID/merge-net")
says=FAKE_READY_SAYS_$count
ends=FAKE_READY_ENDS_$count
echo "\${!says:-\${FAKE_SAYS:-}}"
sleep "\${FAKE_STAYS:-0}"
exit "\${!ends:-\${FAKE_MERGE_NET:-0}}"
`;
/** ready's no of a head no his-side reader has read yet, in merge-net's words. */
const UNREAD =
	"merge-net: merge-net says no yes of 0123456789ab until a his-side reader has read it: it moves 1 file of tools/merge-net/his-side.txt, where a change can reach the person (a.ts), and GitHub holds no status named his-side/read on it; ask a his-side reader";
/** nix's stand-in, which builds nothing, so the machine's own tools run. */
const NIX = "#!/usr/bin/env bash\nexit 1\n";
/** What a landing under the package does on a clone of its own, as a gate's run that main moves under. */
const lands = (on: Road, name: string): string =>
	`git clone -q file://${on.bare} "$FAKE_SAID/landing-${name}" && cd "$FAKE_SAID/landing-${name}" && echo moved > ${PACKAGE}/${name} && git add . && git -c user.name=t -c user.email=t@t commit -q -m landing && git push -q origin HEAD:main`;

const MINE = { [`${PACKAGE}/mine.txt`]: "a change\n" };

/** A machine whose main holds the gate's stand-in, and the tools' on its path. */
async function machine() {
	const on = await withRoad({ [`${PACKAGE}/scripts/hgate-run.sh`]: GATE });
	program(on.bin, "nix", NIX);
	program(on.bin, "nix-offload", tool("nix-offload"));
	program(on.bin, "merge-net", NET);
	return on;
}

/** Runs the run for `head` on `on`, and says how it ended and what it left. */
async function ran(on: Road, head: string, given: NodeJS.ProcessEnv = {}) {
	const said = join(on.state, "said");
	mkdirSync(said, { recursive: true });
	const ended = await bash([RUN], on.run, {
		PATH: `${on.bin}:${process.env.PATH ?? ""}`,
		HOME: on.state,
		GIT_CONFIG_GLOBAL: "/dev/null",
		HEAD_SHA: head,
		BRANCH: "work",
		HEAD_LANDS_ORIGIN: `file://${on.bare}`,
		FAKE_SAID: said,
		...given,
	});
	const lines = (name: string): string[] =>
		read(join(said, name)).trimEnd().split("\n").filter(Boolean);
	const result = read(join(on.run, "out", "result.txt"));
	return {
		code: ended.code,
		result,
		first: result.split("\n")[0] ?? "",
		gates: lines("gate"),
		steps: read(join(on.run, "out", "steps.txt")),
		checks: lines("nix-offload"),
		asked: lines("merge-net").filter((line) => line.startsWith("ready ")),
	};
}

describe("a head's one run", SLOW, () => {
	it("gates at what git makes of main and the head beside the checks, then asks ready with the gate's out", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head);
		expect(done.first).toMatch(/^GREEN: ready's yes is written on /);
		expect(done.code).toBe(0);
		expect(done.gates).toEqual([`main ${main} merged no`]);
		expect(done.checks).toEqual(["there --changed --here gate= merged="]);
		expect(done.asked).toEqual([`ready ${head} gate=${on.run}/g1/out merged=`]);
		expect(readFileSync(join(on.run, "out", "rc.txt"), "utf8")).toBe("rc=0\n");
		// The gate's own out comes back beside the rest.
		expect(read(join(on.run, "out", "gate1", "result.txt"))).toContain(
			"the stand-in's run 1",
		);
	});

	it("ends RED on the checks, having waited for the gate, and asks ready nothing", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_NIX_OFFLOAD: "1",
			FAKE_SAYS:
				"error: Cannot build '/nix/store/0m0bvxnffm5m33wm319ajk2hkxbiwrhn-every-folder-says.drv'.",
		});
		expect(done.first).toBe(
			"RED: the checks the change moved failed (two rc=1: every-folder-says ); the harness's gate passed",
		);
		expect(done.code).toBe(1);
		expect(done.gates).toHaveLength(1);
		expect(done.asked).toEqual([]);
	});

	it("ends RED on a gate that failed, with what its result ends on", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, { FAKE_GATE_ENDS_1: "1" });
		expect(done.first).toMatch(/^RED: the harness's gate ended 1 /);
		expect(done.result).toContain("-- the end of out/gate1/result.txt");
		expect(done.asked).toEqual([]);
	});

	it("stops the checks still building once the gate refuses the head", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const began = Date.now();
		const done = await ran(on, head, {
			FAKE_GATE_ENDS_1: "1",
			FAKE_STAYS: "600",
		});
		expect(done.first).toMatch(
			/^RED: the harness's gate ended 1 .* and the head; the checks the change moved were stopped unwaited$/,
		);
		expect(read(join(on.run, "out", "steps.txt"))).toContain(
			"two stopped unwaited, the gate having refused the head",
		);
		expect(Date.now() - began).toBeLessThan(60_000);
	});

	it("sends a head git can't join back to its writer", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, { FAKE_GATE_ENDS_1: "94" });
		expect(done.first).toMatch(/^RED: git makes no one tree of origin's main /);
		expect(done.first).toContain("take main in by one merge");
		expect(done.gates).toHaveLength(1);
	});

	it("says NOT RUN of a head no step could read", async () => {
		const on = await machine();
		const done = await ran(on, "abc");
		expect(done.first).toMatch(/^NOT RUN: HEAD_SHA is 'abc'/);
		expect(done.code).toBe(1);
		expect(done.gates).toEqual([]);
	});
});

describe("a run main moves under", SLOW, () => {
	it("gates again on main as it then is where a gate judged nothing", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head, {
			FAKE_GATE_ENDS_1: "96",
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.gates).toHaveLength(2);
		expect(done.gates[0]).toBe(`main ${main} merged no`);
		expect(done.gates[1]).not.toBe(done.gates[0]);
		expect(done.gates[1]).toMatch(/^main [0-9a-f]{40} merged no$/);
		expect(done.asked).toEqual([`ready ${head} gate=${on.run}/g2/out merged=`]);
	});

	it("gives up as NOT RUN after three gates that judged nothing", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_GATE_ENDS_1: "96",
			FAKE_GATE_ENDS_2: "96",
			FAKE_GATE_ENDS_3: "96",
		});
		expect(done.first).toMatch(
			/^NOT RUN: the gate judged nothing of the head in 3 run\(s\): stopped: the stand-in's run 3/,
		);
		expect(done.gates).toHaveLength(3);
		expect(done.asked).toEqual([]);
	});

	it("weighs the merged folder where main moved it since the gate's main, and names that run to ready", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.gates).toEqual([
			`main ${main} merged no`,
			`main ${main} merged 1`,
		]);
		expect(done.asked).toEqual([
			`ready ${head} gate=${on.run}/g1/out merged=${on.run}/m1/out`,
		]);
	});

	it("gates again at the main that moved where no merged run can weigh the move", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
			FAKE_GATE_ENDS_2: "96",
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.gates).toHaveLength(3);
		expect(done.gates[1]).toBe(`main ${main} merged 1`);
		expect(done.gates[2]).toMatch(/^main [0-9a-f]{40} merged no$/);
		expect(done.gates[2]).not.toBe(done.gates[0]);
		expect(done.asked).toEqual([`ready ${head} gate=${on.run}/g2/out merged=`]);
	});

	it("says the merged run that judged nothing is no red, and that the gate judges again", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
			FAKE_GATE_ENDS_2: "96",
		});
		expect(done.steps).toMatch(
			/^merged1 rc=96, which is no red: main's rules couldn't weigh what main [0-9a-f]{40} moved in harness\/ since the gate's main [0-9a-f]{40}, so the gate judges the head again at that main, said /m,
		);
	});

	it("ends NOT RUN, asking ready nothing, where main holds the head already", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: `git -C ${on.checkout} push -q origin ${head}:main`,
		});
		expect(done.first).toMatch(
			/^NOT RUN: origin's main [0-9a-f]{40} holds the head already, merged by another road as this run went/,
		);
		expect(done.gates).toHaveLength(1);
		expect(done.asked).toEqual([]);
	});

	it("ends RED where ready refuses and main moved nothing more", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, { FAKE_MERGE_NET: "1" });
		expect(done.first).toBe(
			"RED: merge-net ready refused the head, and out/ready1.log says why",
		);
		expect(done.asked).toHaveLength(1);
		expect(done.code).toBe(1);
	});
});

describe("a run whose head his side must read", SLOW, () => {
	it("asks ready again where its one no is a read nobody wrote yet, and ends GREEN once one is written", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			HEAD_LANDS_OWED: "30",
			FAKE_READY_SAYS_1: UNREAD,
			FAKE_READY_ENDS_1: "1",
			FAKE_READY_SAYS_2: UNREAD,
			FAKE_READY_ENDS_2: "1",
		});
		expect(done.first).toMatch(/^GREEN: ready's yes is written on /);
		expect(done.asked).toHaveLength(3);
		expect(done.steps).toContain(
			"ready1 said no yes only for want of a his-side reader's read, so ready is asked again each 2 s for 30 s, for one written meanwhile",
		);
		// Said once, however many asks the read took.
		expect(
			done.steps.match(/for want of a his-side reader's read/g),
		).toHaveLength(1);
	});

	it("ends RED naming the read where nobody wrote one in the time it asks again", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			HEAD_LANDS_OWED: "1",
			FAKE_SAYS: UNREAD,
			FAKE_MERGE_NET: "1",
		});
		expect(done.first).toMatch(
			/^RED: the gate and the checks passed, and ready's one no is that no his-side reader has read the head, in the 1 s this run asked again too: ask one to read [0-9a-f]{40}, .* lay a run at the same head with a fourth word, as 2$/,
		);
		expect(done.code).toBe(1);
		expect(done.asked.length).toBeGreaterThan(1);
	});

	it("ends RED at once, weighing nothing again, on a no of his side that no read mends", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_READY_SAYS_1:
				"merge-net: merge-net says no yes of 0123456789ab until a his-side reader has read what it and origin's main make together: it moves 1 file",
			FAKE_MERGE_NET: "1",
		});
		expect(done.first).toBe(
			"RED: the gate and the checks passed, and ready's no is his side's, which no run laid again mends: merge-net: merge-net says no yes of 0123456789ab until a his-side reader has read what it and origin's main make together: it moves 1 file",
		);
		expect(done.asked).toHaveLength(1);
	});
});
