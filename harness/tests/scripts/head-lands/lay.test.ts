/**
 * scripts/head-lands/lay.sh, which a writer runs to land its own
 * head: it reads origin, refuses a head that can't land with the step
 * that mends it, lays one run folder in the machine's run road, waits
 * for the run's end and ends as the run did. Run as a writer runs it,
 * its text coming down a pipe, in a clone of an origin whose main
 * holds a stand-in for the run.
 */

import { execFileSync, spawn } from "node:child_process";
import {
	appendFileSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../../support/git-fixture.ts";
import { until } from "../../support/until.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs changes alone.
import "../../../scripts/head-lands/lay.sh";
import { keptGone, landed, pushed, SLOW } from "../support/hgate-run.ts";
import { refused, refusing } from "../support/refusing-git.ts";
import {
	bash,
	type Ended,
	endedWith,
	LAY,
	PACKAGE,
	type Road,
	RUN_ON_MAIN,
	tagOf,
	WRITER,
	withRoad,
} from "./support/road.ts";

afterEach(keptGone);

/** The run main holds, which a lay writes under its settings. */
const RUN_TEXT = "#!/usr/bin/env bash\necho the run main holds\n";
const MINE = { [`${PACKAGE}/mine.txt`]: "a change\n" };

const holding = () => withRoad({ [RUN_ON_MAIN]: RUN_TEXT });

/**
 * Runs the lay for `head` on `on`, waiting no time for the run's end
 * unless `given` says how long, with whatever else it sets.
 */
function lay(
	on: Road,
	head: string,
	given: { branch?: string; again?: string; env?: NodeJS.ProcessEnv } = {},
): Promise<Ended> {
	const words = [WRITER, head, given.branch ?? "work"];
	if (given.again !== undefined) words.push(given.again);
	return bash(
		["-s", "--", ...words],
		on.checkout,
		{
			PATH: process.env.PATH ?? "",
			HOME: on.state,
			XDG_STATE_HOME: on.state,
			// None of this machine's own word of a road.
			XDG_CONFIG_DIRS: join(on.state, "etc"),
			GIT_CONFIG_GLOBAL: "/dev/null",
			HEAD_LANDS_ROAD: on.road,
			HEAD_LANDS_CARRIED: on.carried,
			HEAD_LANDS_WAIT: "0",
			...given.env,
		},
		LAY,
	);
}

/** Has the lay wait for a run whose end is already laid. */
const WAITING = { env: { HEAD_LANDS_WAIT: "30" } };

/** What lies in `on`'s inbox. */
const laid = (on: Road): string[] => readdirSync(join(on.road, "inbox"));

/** The run.sh laid for `head` on `on`. */
const runLaid = (on: Road, head: string): string =>
	readFileSync(join(on.road, "inbox", tagOf(head), "run.sh"), "utf8");

describe("a writer's lay of its own head", SLOW, () => {
	it("lays main's run under the head's settings, in a folder named for the writer and the head", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const ended = await lay(on, head);
		expect(laid(on)).toEqual([tagOf(head)]);
		expect(runLaid(on, head)).toBe(
			`# needs pi-host-runtime\n# cores 48\n# asker ${WRITER}\nexport HEAD_SHA=${head} BRANCH=work\n${RUN_TEXT}`,
		);
		expect(ended.out).toContain(`laid ${tagOf(head)} for ${head}`);
		// The run has no end yet, and the wait given was none.
		expect(ended.code).toBe(3);
	});

	it("lays nothing a second time for the same head, and another run where a fourth word names one", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		await lay(on, head);
		const twice = await lay(on, head);
		expect(twice.out).toContain("was laid before");
		expect(laid(on)).toEqual([tagOf(head)]);
		await lay(on, head, { again: "2" });
		expect(laid(on).sort()).toEqual([tagOf(head), tagOf(head, "2")].sort());
	});

	it("reads the run from the commit named in place of main's", async () => {
		const on = await withRoad();
		const head = await pushed(on, {
			...MINE,
			[RUN_ON_MAIN]: "echo a run the head brings\n",
		});
		const refused = await lay(on, head);
		expect(refused.code).toBe(69);
		expect(refused.err).toContain(`holds no ${RUN_ON_MAIN}`);
		const ended = await lay(on, head, { env: { HEAD_LANDS_FROM: head } });
		expect(ended.code).toBe(3);
		expect(runLaid(on, head)).toContain("echo a run the head brings");
	});

	it("takes the road from the machine's own file, and lays that file's lines ahead of the run", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const says = `# road ${on.road}\n# carried ${on.carried}\nexport MACHINE_KEEPS=tools\n`;
		mkdirSync(join(on.state, ".config", "head-lands"), { recursive: true });
		writeFileSync(join(on.state, ".config", "head-lands", "machine.sh"), says);
		const unsaid = { HEAD_LANDS_ROAD: "", HEAD_LANDS_CARRIED: "" };
		const ended = await lay(on, head, { env: unsaid });
		expect(ended.code).toBe(3);
		expect(runLaid(on, head)).toBe(
			`# needs pi-host-runtime\n# cores 48\n# asker ${WRITER}\nexport HEAD_SHA=${head} BRANCH=work\n${says}${RUN_TEXT}`,
		);
		endedWith(on, tagOf(head), 0, "GREEN: ready's yes is written\n");
		const again = await lay(on, head, {
			env: { ...unsaid, HEAD_LANDS_WAIT: "30" },
		});
		expect(again.out).toContain("GREEN: ready's yes is written");
		expect(again.code).toBe(0);
	});

	it("takes the file a machine's setup laid for every account, and the account's own ahead of it", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const env = { HEAD_LANDS_ROAD: "", HEAD_LANDS_CARRIED: "" };
		const said = (folder: string, keeps: string): void => {
			mkdirSync(join(on.state, folder, "head-lands"), { recursive: true });
			writeFileSync(
				join(on.state, folder, "head-lands", "machine.sh"),
				`# road ${on.road}\nexport MACHINE_KEEPS=${keeps}\n`,
			);
		};
		said("etc", "setup");
		expect((await lay(on, head, { env })).code).toBe(3);
		expect(runLaid(on, head)).toContain("export MACHINE_KEEPS=setup\n");
		said(".config", "account");
		expect((await lay(on, head, { env, again: "2" })).code).toBe(3);
		expect(
			readFileSync(join(on.road, "inbox", tagOf(head, "2"), "run.sh"), "utf8"),
		).toContain("export MACHINE_KEEPS=account\n");
	});

	it("reads where a run's out came back from the road's word of its end, where no setting says", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const env = { HEAD_LANDS_CARRIED: "", HEAD_LANDS_WAIT: "30" };
		const came = join(on.carried, "elsewhere");
		mkdirSync(join(came, "out"), { recursive: true });
		writeFileSync(join(came, "out", "result.txt"), "GREEN: said there\n");
		writeFileSync(
			join(on.road, "ended", tagOf(head)),
			`rc=0 END now began then\nout: carried whole, files 3 at ${came} on a-machine 00:00:00Z\n`,
		);
		const ended = await lay(on, head, { env });
		expect(ended.out).toContain("GREEN: said there");
		expect(ended.code).toBe(0);
	});

	it("lays no run bash can't read", async () => {
		const on = await withRoad({ [RUN_ON_MAIN]: "echo 'cut short\n" });
		const head = await pushed(on, MINE);
		const ended = await lay(on, head);
		expect(ended.code).toBe(69);
		expect(ended.err).toContain("is no program bash reads");
		expect(readdirSync(on.road).sort()).toEqual(["ended", "inbox"]);
		expect(laid(on)).toEqual([]);
	});
});

describe("a head his side must read, as the lay says it", SLOW, () => {
	/** Main's list: a file whole, a folder, and a line with its mark. */
	const LIST = `# what reaches the person\n${PACKAGE}/rings.ts\n${PACKAGE}/rows/\n\n${PACKAGE}/coming.ts ~\n`;
	const listing = () =>
		withRoad({
			[RUN_ON_MAIN]: RUN_TEXT,
			"tools/merge-net/his-side.txt": LIST,
		});

	it("lays the run and says to ask for the read now, naming the listed files the head moves", async () => {
		const on = await listing();
		const head = await pushed(on, {
			...MINE,
			[`${PACKAGE}/rings.ts`]: "rings\n",
			[`${PACKAGE}/rows/laid.ts`]: "a row\n",
			[`${PACKAGE}/coming.ts`]: "come\n",
			// Neither counts under a folder of the list: a README and a test.
			[`${PACKAGE}/rows/README.md`]: "rows\n",
			[`${PACKAGE}/rows/tests/laid.test.ts`]: "a case\n",
		});
		const ended = await lay(on, head);
		expect(laid(on)).toEqual([tagOf(head)]);
		expect(ended.out).toContain(
			`${head} moves 3 file(s) that main's tools/merge-net/his-side.txt lists: ${PACKAGE}/coming.ts ${PACKAGE}/rings.ts ${PACKAGE}/rows/laid.ts. The repository's gate says no yes of such a head until a his-side reader has read it.`,
		);
		expect(ended.out).toContain(
			'ask for one NOW, while the run goes, by a need put to the mesh about "his-side read"',
		);
	});

	it("says nothing of a read for a head that moves no listed file", async () => {
		const on = await listing();
		const head = await pushed(on, {
			...MINE,
			[`${PACKAGE}/rows/README.md`]: "rows\n",
		});
		const ended = await lay(on, head);
		expect(laid(on)).toEqual([tagOf(head)]);
		expect(ended.out).not.toContain("his-side");
	});
});

describe("a head the lay refuses, laying nothing", SLOW, () => {
	it("is one origin's branch isn't at", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const next = await pushed(on, { [`${PACKAGE}/more.txt`]: "more\n" });
		const ended = await lay(on, head);
		expect(ended.code).toBe(65);
		expect(ended.err).toContain(`origin's work is at ${next}, not ${head}`);
		expect(laid(on)).toEqual([]);
	});

	it("is one that moves nothing under the package's folder", async () => {
		const on = await holding();
		const head = await pushed(on, { "elsewhere.txt": "a change\n" });
		const ended = await lay(on, head);
		expect(ended.code).toBe(65);
		expect(ended.err).toContain(`moves no path under ${PACKAGE}/`);
		expect(laid(on)).toEqual([]);
	});

	it("is one git can't join with origin's main, said with the path", async () => {
		const on = await holding();
		const list = `${PACKAGE}/list.txt`;
		const head = await pushed(on, { [list]: "the head's\n" });
		await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
		await landed(on, { [list]: "main's\n" });
		const ended = await lay(on, head);
		expect(ended.code).toBe(65);
		expect(ended.err).toContain(`1 path(s) conflict: ${list}`);
		expect(ended.err).toContain("Take origin's main in by one merge");
		expect(laid(on)).toEqual([]);
	});

	it("is one that meets origin's main at two commits", async () => {
		const on = await holding();
		// Two lines that cross: each of the head and main takes in what
		// the other was cut from, by a merge of its own.
		const left = await pushed(on, MINE, "left");
		await git(on.checkout, "checkout", "-q", "-B", "right", "origin/main");
		const right = await pushed(on, { "right.txt": "right\n" }, "right");
		await git(on.checkout, "checkout", "-q", "-B", "main", left);
		await git(on.checkout, "merge", "-q", "--no-ff", "-m", "main", right);
		await git(on.checkout, "push", "-q", "origin", "HEAD:main");
		await git(on.checkout, "checkout", "-q", "-B", "work", right);
		await git(on.checkout, "merge", "-q", "--no-ff", "-m", "work", left);
		await git(on.checkout, "push", "-q", "origin", "work");
		const head = await git(on.checkout, "rev-parse", "HEAD");
		const ended = await lay(on, head);
		expect(ended.code).toBe(65);
		expect(ended.err).toContain("meets origin's main at 2 commits");
		expect(laid(on)).toEqual([]);
	});

	it("is one named by words of no form, before anything is read", async () => {
		const on = await holding();
		const short = await lay(on, "abc123");
		expect(short.code).toBe(64);
		expect(short.err).toContain("is no commit's whole id");
		const head = "a".repeat(40);
		const dashed = await lay(on, head, { branch: "-x" });
		expect(dashed.code).toBe(64);
		const noRoad = await lay(on, head, { env: { HEAD_LANDS_ROAD: on.state } });
		expect(noRoad.code).toBe(69);
		expect(noRoad.err).toContain("has no run road");
		const unnamed = await lay(on, head, { env: { HEAD_LANDS_ROAD: "" } });
		expect(unnamed.code).toBe(69);
		expect(unnamed.err).toContain("names no run road");
		expect(readdirSync(on.state)).not.toContain("inbox");
	});
});

describe("a run's end, as the lay says it", SLOW, () => {
	it("ends 0 on a yes, and tells the writer to merge its own head", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		await lay(on, head);
		endedWith(on, tagOf(head), 0, "GREEN: ready's yes is written\n");
		const ended = await lay(on, head, WAITING);
		expect(ended.code).toBe(0);
		expect(ended.out).toContain("GREEN: ready's yes is written");
		expect(ended.out).toContain(`review_offer merge with expectedHead ${head}`);
	});

	it("ends 1 where the run found the head wanting, saying what it found", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		await lay(on, head);
		endedWith(on, tagOf(head), 1, "RED: the harness's gate ended 1\n");
		const ended = await lay(on, head, WAITING);
		expect(ended.code).toBe(1);
		expect(ended.out).toContain("RED: the harness's gate ended 1");
		expect(ended.out).toContain(`no yes was written on ${head}`);
	});

	it("ends 1 where the road ended the run 0 and its result is no yes", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		await lay(on, head);
		endedWith(on, tagOf(head), 0, "RED: said by a run that ended 0\n");
		const ended = await lay(on, head, WAITING);
		expect(ended.code).toBe(1);
	});
});

/** The words the program `pid` was started with, or nothing where none runs. */
function wordsOf(pid: string): string {
	try {
		return execFileSync("ps", ["-o", "args=", "-p", pid]).toString().trim();
	} catch {
		return "";
	}
}

/** Starts a lay of `head` on `on` that waits, and hands back the program. */
function waiting(on: Road, head: string) {
	const child = spawn("bash", ["-s", "--", WRITER, head, "work"], {
		cwd: on.checkout,
		env: {
			PATH: process.env.PATH ?? "",
			HOME: on.state,
			XDG_STATE_HOME: on.state,
			GIT_CONFIG_GLOBAL: "/dev/null",
			HEAD_LANDS_ROAD: on.road,
			HEAD_LANDS_CARRIED: on.carried,
			HEAD_LANDS_WAIT: "60",
		},
		stdio: ["pipe", "pipe", "ignore"],
	});
	let out = "";
	child.stdout.on("data", (chunk: Buffer) => {
		out += chunk.toString();
	});
	const ended = new Promise<number>((resolve) => {
		child.on("close", (code) => resolve(code ?? -1));
	});
	child.stdin.end(LAY);
	return { child, ended, printed: () => out };
}

/** Longer than a lay's reads of origin, and than the waiter's two-second look. */
const LONG = 20_000;

describe("a lay's wait, as the road reads it", SLOW, () => {
	const waitsOf = (on: Road, head: string) =>
		join(on.road, "waits", tagOf(head));

	it("says its waiter under waits/, a live program named for the run, until the run's end", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const { ended } = waiting(on, head);
		const waits = waitsOf(on, head);
		await until("the lay to say its waiter", () => existsSync(waits), LONG);
		const said = readFileSync(waits, "utf8");
		expect(said).toMatch(/^[0-9]+\n$/);
		expect(wordsOf(said.trim())).toContain(tagOf(head));
		endedWith(on, tagOf(head), 0, "GREEN: ready's yes is written\n");
		expect(await ended).toBe(0);
		expect(readdirSync(join(on.road, "waits"))).toEqual([]);
		expect(wordsOf(said.trim())).toBe("");
	});

	it("leaves no waiter living once the lay is killed", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const { child, ended } = waiting(on, head);
		const waits = waitsOf(on, head);
		await until("the lay to say its waiter", () => existsSync(waits), LONG);
		const pid = readFileSync(waits, "utf8").trim();
		expect(wordsOf(pid)).toContain(tagOf(head));
		child.kill("SIGKILL");
		await ended;
		await until("the waiter to go", () => wordsOf(pid) === "", LONG);
		expect(wordsOf(pid)).toBe("");
	});

	it("says a waiter anew where the one it said died under it", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const { ended } = waiting(on, head);
		const waits = waitsOf(on, head);
		const saidNow = () =>
			existsSync(waits) ? readFileSync(waits, "utf8").trim() : "";
		await until("the lay to say its waiter", () => saidNow() !== "", LONG);
		const first = saidNow();
		process.kill(Number(first), "SIGKILL");
		await until(
			"the lay to say another waiter",
			() => !["", first].includes(saidNow()),
			LONG,
		);
		expect(wordsOf(saidNow())).toContain(tagOf(head));
		endedWith(on, tagOf(head), 0, "GREEN: ready's yes is written\n");
		expect(await ended).toBe(0);
		expect(readdirSync(join(on.road, "waits"))).toEqual([]);
	});

	it("waits and ends as the run did where waits/ can't be written", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		writeFileSync(join(on.road, "waits"), "no folder\n");
		await lay(on, head);
		endedWith(on, tagOf(head), 0, "GREEN: ready's yes is written\n");
		const ended = await lay(on, head, WAITING);
		expect(ended.code).toBe(0);
		expect(ended.out).toContain("GREEN: ready's yes is written");
	});
});

describe("what a run says as it goes, as the lay prints it", SLOW, () => {
	/** Has the road carry `text` of what the run of `head` said to `on`. */
	const carried = (on: Road, head: string, text: string): void => {
		mkdirSync(join(on.road, "said"), { recursive: true });
		appendFileSync(join(on.road, "said", tagOf(head)), text);
	};
	const REFUSED =
		"ready1 refused for a count the head itself raises, so the run ends here: duplicated-lines counts 36959 at the merge against the held 36943, said 2026-01-02T03:04:05Z";

	it("prints each whole line the road carries while it waits, once, and a line cut short only when it is whole", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const tag = tagOf(head);
		const { ended, printed } = waiting(on, head);
		await until(
			"the lay to say its waiter",
			() => existsSync(join(on.road, "waits", tag)),
			LONG,
		);
		expect(printed()).toContain(
			`each step ${tag} says is printed here as the road carries it, and kept in ${on.road}/said/${tag}`,
		);
		carried(
			on,
			head,
			"gate1 rc=0 at what git makes of main and the head\nmerged1 rc=0, main hav",
		);
		await until(
			"the lay to print the gate's line",
			() =>
				printed().includes(
					`head-lands: ${tag} says: gate1 rc=0 at what git makes of main and the head\n`,
				),
			LONG,
		);
		expect(printed()).not.toContain("merged1");
		carried(on, head, `ing moved\n${REFUSED}\n`);
		await until(
			"the lay to print the refusal",
			() => printed().includes(`head-lands: ${tag} says: ${REFUSED}\n`),
			LONG,
		);
		expect(printed()).toContain(
			`head-lands: ${tag} says: merged1 rc=0, main having moved\n`,
		);
		// Not yet ended: the refusal was read while the run went.
		expect(printed()).not.toContain(`${tag} ended`);
		endedWith(on, tag, 1, "RED: a count the head itself raises\n");
		expect(await ended).toBe(1);
		expect(printed().match(/says: gate1 rc=0/g)).toHaveLength(1);
		expect(printed().match(/says: ready1 refused/g)).toHaveLength(1);
	});

	it("prints what the road carried before a lay begun again, and with the run's end, ahead of the result", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const tag = tagOf(head);
		await lay(on, head);
		carried(on, head, `gate1 rc=0\n\u001b[31m${REFUSED}\n`);
		endedWith(on, tag, 1, "RED: a count the head itself raises\n");
		const ended = await lay(on, head, WAITING);
		expect(ended.code).toBe(1);
		// A line is another program's to write: no escape of its own is printed.
		expect(ended.out).toContain(
			`head-lands: ${tag} says: gate1 rc=0\nhead-lands: ${tag} says: [31m${REFUSED}\nhead-lands: ${tag} ended\n`,
		);
	});

	it("waits and ends as the run did where the road carries nothing", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		await lay(on, head);
		endedWith(on, tagOf(head), 0, "GREEN: ready's yes is written\n");
		const ended = await lay(on, head, WAITING);
		expect(ended.code).toBe(0);
		expect(ended.out).not.toContain("says:");
		// Nor a word of the file the road never laid: the shell said its
		// own «No such file or directory» of it at every look.
		expect(ended.err).toBe("");
	});
});

describe("a lay under an origin that refuses connections", SLOW, () => {
	/** The settings of a lay on `on` whose origin refuses `times` reads. */
	const refuses = (on: Road, times: number) => ({
		env: {
			...refusing(on.bin, times),
			PATH: `${on.bin}:${process.env.PATH ?? ""}`,
		},
	});

	it("reads origin again, saying each try, and lays the run", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		// The first three tries at its heads, and the first three at fetching them.
		const ended = await lay(on, head, refuses(on, 3));
		expect(refused(on.bin)).toEqual([
			"ls-remote",
			"ls-remote",
			"ls-remote",
			"fetch",
			"fetch",
			"fetch",
		]);
		const tries =
			"head-lands: origin wasn't read, try 1 of 4, and is read again in 0 s\nhead-lands: origin wasn't read, try 2 of 4, and is read again in 0 s\nhead-lands: origin wasn't read, try 3 of 4, and is read again in 0 s\n";
		expect(ended.err).toBe(tries + tries);
		expect(laid(on)).toEqual([tagOf(head)]);
	});

	it("ends 69 as it did, laying nothing, where origin refuses every try", async () => {
		const on = await holding();
		const head = await pushed(on, MINE);
		const ended = await lay(on, head, refuses(on, 99));
		expect(ended.code).toBe(69);
		expect(refused(on.bin)).toEqual(new Array(4).fill("ls-remote"));
		expect(ended.err).toMatch(
			/try 3 of 4, and is read again in 0 s\nhead-lands: origin, .*, couldn't be read, so nothing was laid\n$/,
		);
		expect(laid(on)).toEqual([]);
	});
});
