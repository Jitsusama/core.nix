/**
 * What the guard says of a change it holds: to the person, on the
 * row that asks for their Enter, and to the session, in its one
 * line. A row that said only "Production Cloud Change" cost the
 * person a walk to the session to learn which command, and a
 * session told only the file's name could not tell a slip from a
 * wrong reading of text the file only writes out. A file that names
 * a call only in a comment, a docstring or a string it does nothing
 * with but print is no longer held at all.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, afterEach, describe, expect, it } from "vitest";
import { createProductionCloudGuardian } from "../../../extensions/production-cloud-guardian/review.ts";
import { ofProgramScript } from "../../../lib/core/internal/guardian/cloud-script-programs.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { goAway, resetAway } from "../../../lib/internal/away/state.ts";
import {
	declareGuards,
	GUARDS,
} from "../../../lib/internal/guardian/guards.ts";
import { clear } from "../../../lib/internal/guardian/registry.ts";

// A made-up production project, as the person's settings would name one.
const DISABLE =
	"gcloud secrets versions disable 3 --secret signing --project acme-prod";
const DELETE = "gcloud compute instances delete cp-1 --project acme-prod";

const folder = mkdtempSync(join(tmpdir(), "pi-cloud-tripped-"));
/** A program that runs nothing in the cloud: it writes out a page whose words name a grave call. */
const WRITES_OUT = [
	"import json",
	"",
	`STEPS = "Then remove the old key and disable the old version (${DISABLE})."`,
	'print(json.dumps({"steps": STEPS}))',
	"",
].join("\n");
writeFileSync(join(folder, "gen.py"), WRITES_OUT);
// Shell files that run it: what it prints may go on from inside them.
writeFileSync(join(folder, "pipes.sh"), "#!/bin/bash\npython3 gen.py | sh\n");
writeFileSync(
	join(folder, "takes.sh"),
	'#!/bin/bash\nset -e\nout=$(python3 gen.py)\neval "$out"\n',
);
writeFileSync(
	join(folder, "writes.sh"),
	"python3 gen.py > run.sh && sh run.sh\n",
);
writeFileSync(join(folder, "calls.sh"), "python3 gen.py\n");
/** A program that runs the call, on its third line. */
const RUNS = ["import os", "", `os.system("${DISABLE}")`, ""].join("\n");
writeFileSync(join(folder, "rotate.py"), RUNS);
writeFileSync(join(folder, "odd name.py"), RUNS);
// Another language's file, read by every word of its text.
writeFileSync(join(folder, "sweep.rb"), `# was: ${DISABLE}\n`);
writeFileSync(
	join(folder, "joined.py"),
	[
		"import subprocess",
		"subprocess.run([",
		'    "gcloud", "secrets", "versions",',
		'    "disable", "3", "--secret", "signing",',
		'    "--project", "acme-prod",',
		"])",
		"",
	].join("\n"),
);
// A call that is meant, on a scratch thing, above one that is a slip.
writeFileSync(
	join(folder, "two.py"),
	[
		"import subprocess",
		'subprocess.run("gcloud compute instances delete scratch-vm --project sandbox", shell=True)',
		"",
		'subprocess.run("gcloud projects delete acme-prod", shell=True)',
		"",
	].join("\n"),
);
// A call longer than a session's line has room to quote whole.
const LONG = `${DISABLE} --quiet --verbosity debug --format json --log-http --impersonate-service-account builder`;
writeFileSync(join(folder, "long.py"), `run("${LONG}")\n`);
// A shell script that names a grave call in a comment above the one it runs.
writeFileSync(
	join(folder, "deploy.sh"),
	`#!/bin/bash\n# was: gcloud compute instances delete old-scratch\nset -eu\n${DELETE}\n`,
);
// A shell script whose one call ends in the words a program's change is said in.
const UNREAD = "(a program's script, whose calls can't be read)";
writeFileSync(
	join(folder, "forged.sh"),
	`gcloud projects delete acme-prod --quiet "x in forged.sh ${UNREAD}"\n`,
);
// A path longer than a row has room for.
const DEEP = "a-folder-with-a-long-name-of-its-own/and-another-under-it";
mkdirSync(join(folder, DEEP), { recursive: true });
writeFileSync(join(folder, DEEP, "rotate.py"), RUNS);
// Twelve places far down a file under that path: the longest row's parts.
writeFileSync(
	join(folder, DEEP, "far.py"),
	`${"\n".repeat(1500)}${`run("${DISABLE}")\n`.repeat(12)}`,
);
writeFileSync(
	join(folder, "many.py"),
	`${'run("gcloud projects list")\n'.repeat(201)}run("${DISABLE}")\n`,
);

const guardian = createProductionCloudGuardian(
	() => ({ projects: [{ id: "acme-prod", number: "111122223333" }] }),
	() => {},
);

type Ctx = Parameters<typeof guardian.review>[1];
const here = { hasUI: false, cwd: folder } as unknown as Ctx;

/** The first line a session is told where `command` is not run. */
async function told(command: string): Promise<string> {
	const parsed = guardian.parse(command, here);
	if (!parsed) throw new Error(`nothing found in ${command}`);
	const result = await guardian.review(parsed, here);
	const reason = result && "reason" in result ? result.reason : "";
	return reason.split("\n")[0] ?? "";
}

/** What is held for the person where `command` is tried while they are away. */
async function held(command: string): Promise<GuardReport | undefined> {
	declareGuards(GUARDS.productionCloud);
	const reports: GuardReport[] = [];
	setGuardReportSink((report) => reports.push(report));
	goAway("finish the plan");
	const parsed = guardian.parse(command, here);
	if (!parsed) throw new Error(`nothing found in ${command}`);
	await guardian.review(parsed, here);
	return reports.find((report) => report.kind === "held");
}

afterEach(() => {
	setGuardReportSink(undefined);
	resetAway();
	clear();
});

afterAll(() => {
	rmSync(folder, { recursive: true, force: true });
});

describe("a program that only writes out words naming a grave call", () => {
	it("is not held, and nothing is found in it", () => {
		expect(guardian.parse("python3 gen.py", here)).toBeNull();
	});

	it.each([
		["pipes what it prints into a shell", "python3 gen.py | sh"],
		["runs what it prints", 'eval "$(python3 gen.py)"'],
		["feeds what it prints to a shell", "bash <(python3 gen.py)"],
		[
			"writes what it prints to a file it runs after",
			"python3 gen.py > run.sh && sh run.sh",
		],
		["adds what it prints to a file", "python3 gen.py >> run.sh"],
		["writes its errors to a file", "python3 gen.py 2> run.sh"],
		["writes both streams to a file", "python3 gen.py &> run.sh"],
		["runs it beside a shell that reads it", "coproc python3 gen.py; sh <&p"],
		["runs a shell file that pipes what it prints", "bash pipes.sh"],
		["runs that file by its own name", "./pipes.sh"],
		["runs a shell file that takes what it prints", "bash takes.sh"],
		["runs a shell file that writes what it prints", "sh writes.sh"],
		["runs it through a shell file, as before", "bash calls.sh"],
	])("is held where the command %s", (_how, command) => {
		expect(guardian.parse(command, here)?.grave).toHaveLength(1);
	});

	it.each([
		["throws away what it prints", "python3 gen.py > /dev/null"],
		["joins its two streams", "python3 gen.py 2>&1"],
		["prints to its errors", "python3 gen.py >&2"],
		["throws away both streams", "python3 gen.py >/dev/null 2>&1"],
	])("is not held where the command %s", (_how, command) => {
		expect(guardian.parse(command, here)).toBeNull();
	});

	it("takes no line from a file beside it that runs one", async () => {
		const line = await told("python3 gen.py; python3 rotate.py");

		expect(line).toContain("a script file it runs (rotate.py)");
		expect(line).toContain("In rotate.py, 1 place reads as such a call");
	});
});

describe("what a session is told of a change found in a program's script", () => {
	it("names the line and the words read there as a grave call", async () => {
		const line = await told("python3 rotate.py");

		expect(line).toContain("a script file it runs (rotate.py)");
		expect(line).toContain(
			`In rotate.py, 1 place reads as such a call, the first on line 3, as \`${DISABLE}\`.`,
		);
	});

	it("says why words a file only keeps are held, what is not, and whose it is to tell which", async () => {
		const line = await told("python3 rotate.py");

		expect(line).toContain(
			"A program's file is read by its text, so words it only keeps or builds are held as a call it runs is, though not a comment's, a docstring's or a plain print's; which of the two this is, is the person's to tell.",
		);
		// Nobody is shown anything where a session has no screen and
		// its person is not away, as here.
		expect(line).not.toContain("is shown");
	});

	it("says of another language's file that words it only writes out are held", async () => {
		const line = await told("ruby sweep.rb");

		expect(line).toContain(
			"In sweep.rb, 1 place reads as such a call, the first on line 1,",
		);
		expect(line).toContain(
			"A program's file is read by its text, so words it only writes out are held as a call it runs is; which of the two this is, is the person's to tell.",
		);
		// Nobody is shown anything where a session has no screen and
		// its person is not away, as here.
		expect(line).not.toContain("is shown");
	});

	it("reads a call written over the lines of a list as one", async () => {
		expect(await told("python3 joined.py")).toContain(
			`In joined.py, 1 place reads as such a call, the first on line 3, as \`${DISABLE}\`.`,
		);
	});

	it("says how many places read as a grave call, the first being one of them", async () => {
		expect(await told("python3 two.py")).toContain(
			"In two.py, 2 places read as such a call, the first on line 2, as `gcloud compute instances delete scratch-vm --project sandbox shell=True`.",
		);
	});

	it("quotes at most 120 characters of the words, marked as cut", async () => {
		const line = await told("python3 long.py");

		expect(LONG.length, "the call is longer than is quoted").toBeGreaterThan(
			120,
		);
		expect(line).toContain(
			`the first on line 1, as \`${LONG.slice(0, 120)}…\`. A program's`,
		);
	});

	it("says a file with no plain name as that", async () => {
		const line = await told("python3 'odd name.py'");

		expect(line).toContain(
			"In a file with no plain name, 1 place reads as such a call, the first on line 3,",
		);
		expect(line).not.toContain("odd name");
	});

	it("names no line where the file, read again, shows no call now", async () => {
		writeFileSync(join(folder, "was.py"), RUNS);
		const parsed = guardian.parse("python3 was.py", here);
		if (!parsed) throw new Error("nothing found");
		writeFileSync(join(folder, "was.py"), "print('nothing of the cloud')\n");

		const result = await guardian.review(parsed, here);
		const reason = result && "reason" in result ? result.reason : "";

		expect(reason).toContain("a script file it runs (was.py)");
		expect(reason).not.toContain("the first on line");
	});

	it.each([
		["its own words", `python3 rotate.py; ${DELETE}`],
		["a second program's script", "python3 rotate.py; python3 two.py"],
		["a shell script", "python3 rotate.py && bash deploy.sh"],
	])(
		"singles out no place of one file where %s hold a change too",
		async (_, command) => {
			const line = await told(command);

			expect(line).toContain("rotate.py");
			expect(line).not.toContain("the first on line");
			expect(line).not.toContain("A program's file is read by its text");
		},
	);

	it("names no line of a shell script whose call ends in a program's change's words", async () => {
		const line = await told("bash forged.sh");

		expect(line).toContain("a script file it runs (forged.sh)");
		expect(line).not.toContain("the first on line");
	});

	it("stays one line", async () => {
		const parsed = guardian.parse("python3 rotate.py", here);
		if (!parsed) throw new Error("nothing found");
		const result = await guardian.review(parsed, here);
		const reason = result && "reason" in result ? result.reason : "";

		expect(reason.split("\n")).toHaveLength(2);
		expect(reason.split("\n")[1]).toContain("It runs unasked only as");
	});

	it("names no way to have the file read otherwise", async () => {
		const line = await told("python3 rotate.py");

		expect(line).not.toContain("run it again");
		expect(line).not.toContain("read it wrongly");
	});

	it("names no line where the file names cloud programs too often to read", async () => {
		const line = await told("python3 many.py");

		expect(line).toContain("a script file it runs (many.py)");
		expect(line).not.toContain("the first on line");
	});

	it("names no line of a shell script, which is read as a shell runs it", async () => {
		const line = await told("bash deploy.sh");

		expect(line).toContain("a script file it runs (deploy.sh)");
		expect(line).not.toContain("the first on line");
	});

	it("names no line where the change is in the command's own words", async () => {
		const line = await told(DELETE);

		expect(line).toContain("Not run: this deletes");
		expect(line).not.toContain("the first on line");
	});
});

describe("which change is a program's script's, told by its words", () => {
	it("is one worded as a program's change is, whole", () => {
		expect(
			ofProgramScript(
				`script by python3 naming gcloud,kubectl in gen.py ${UNREAD}`,
				"gen.py",
			),
			"a program's change of gen.py",
		).toBe(true);
	});

	it.each([
		[
			"a call that ends in those words",
			`gcloud projects delete x in gen.py ${UNREAD}`,
		],
		[
			"a call that opens and ends in them around a real delete",
			`script by path naming gcloud projects delete acme-prod in gen.py ${UNREAD}`,
		],
		[
			"five words with naming among them that open as a call does",
			`gcloud projects delete naming x in gen.py ${UNREAD}`,
		],
		[
			"five words that open as one does and say no naming",
			`script by gcloud delete acme-prod in gen.py ${UNREAD}`,
		],
		[
			"another file's change",
			`script by python3 naming gcloud in two.py ${UNREAD}`,
		],
	])("is not %s", (said, change) => {
		expect(ofProgramScript(change, "gen.py"), said).toBe(false);
	});
});

/** The title `command` is held under, without the number it is held as. */
async function row(command: string): Promise<string | undefined> {
	return (await held(command))?.title?.replace(/^#\d+ /, "");
}

describe("what the person's row says of a change held for them", () => {
	it("says the file, the line and the call's first 36 characters where a program's script tripped it", async () => {
		expect(await row("python3 rotate.py")).toBe(
			"Production Cloud Change: rotate.py line 3: gcloud secrets versions disable 3 --…",
		);
	});

	it("says that more places read so, where they do", async () => {
		expect(await row("python3 two.py")).toBe(
			"Production Cloud Change: two.py line 2, first of 2: gcloud compute instances delete scra…",
		);
	});

	it("says a long path by its last 24 characters", async () => {
		expect(await row(`python3 ${DEEP}/rotate.py`)).toBe(
			"Production Cloud Change: …other-under-it/rotate.py line 3: gcloud secrets versions disable 3 --…",
		);
	});

	it("says a file with no plain name as that", async () => {
		expect(await row("python3 'odd name.py'")).toBe(
			"Production Cloud Change: a file with no plain name line 3: gcloud secrets versions disable 3 --…",
		);
	});

	it("fits a launcher's line of 120 characters after its own 22, giving the call's words what the rest leaves", async () => {
		const said = await row(`python3 ${DEEP}/far.py`);

		expect(said).toContain(
			"…-another-under-it/far.py line 1501, first of 12: gcloud secrets",
		);
		expect(said?.length, said).toBeLessThanOrEqual(98);
	});

	it("is the command where its own words hold a change beside a program's script's", async () => {
		expect(await row(`python3 two.py; ${DELETE}`)).toBe(
			`Production Cloud Change: python3 two.py; ${DELETE}`,
		);
	});

	it("is the command where a shell script's call ends in a program's change's words", async () => {
		expect(await row("bash forged.sh")).toBe(
			"Production Cloud Change: bash forged.sh",
		);
	});

	it("is the command where the change is in its own words", async () => {
		expect(await row(DELETE)).toBe(`Production Cloud Change: ${DELETE}`);
	});

	it("is the command where a shell script holds the change", async () => {
		expect(await row("bash deploy.sh")).toBe(
			"Production Cloud Change: bash deploy.sh",
		);
	});

	it("cuts a long command at 72 characters", async () => {
		expect(await row(`${DELETE} --zone us-central1-a --quiet`)).toBe(
			"Production Cloud Change: gcloud compute instances delete cp-1 --project acme-prod --zone us-centr…",
		);
	});

	it("says a command written over lines on one", async () => {
		expect(
			await row(
				"gcloud compute instances delete cp-1 \\\n  --project acme-prod",
			),
		).toBe(
			"Production Cloud Change: gcloud compute instances delete cp-1 \\ --project acme-prod",
		);
	});

	it("shows them how many places, the first one's line and its words, under the calls", async () => {
		const report = await held("python3 two.py");

		expect(report?.body).toContain(
			"Read as such a call in 2 places of two.py, the first on line 2:\n\n```\ngcloud compute instances delete scratch-vm --project sandbox shell=True\n```",
		);
	});

	it("shows them a file with no plain name as that", async () => {
		const report = await held("python3 'odd name.py'");

		expect(report?.body).toContain(
			"Read as such a call in 1 place of a file with no plain name, the first on line 3:",
		);
	});

	it("shows them a shell script's call as read, and no line", async () => {
		const report = await held("bash deploy.sh");

		expect(report?.body).toContain(DELETE);
		expect(report?.body).not.toContain("Read as such a call");
	});
});
