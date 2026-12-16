/**
 * Where a program's text can't run the cloud program it names. The
 * row of 14 December: a command that ran a program which only wrote
 * out a page naming a grave call was held, and the person's bell rung
 * for it. A name counts for nothing in a comment, a docstring, and a
 * string whose only use is to be written to the standard streams or a
 * logger; everywhere else it counts wherever in a string it stands.
 */

import { describe, expect, it } from "vitest";
import { judgeWithScripts } from "../../../../lib/core/internal/guardian/cloud-scripts.ts";
import type { CloudJudgement } from "../../../../lib/core/internal/guardian/production-cloud-gate.ts";

// A made-up production project, as the person's settings would name one,
// judged for a command that feeds what its programs print to nothing.
const PROD: CloudJudgement = {
	projects: [{ id: "acme-prod", number: "111122223333" }],
	fed: false,
};

const DISABLE =
	"gcloud secrets versions disable 3 --secret signing --project acme-prod";
const DELETE = "gcloud projects delete acme-prod";

/** What the gate finds where `command` runs a file that holds `lines`. */
const judged = (command: string, ...lines: string[]) =>
	judgeWithScripts(command, PROD, () => lines.join("\n"));

/** What a python file of `lines` is asked about for. */
const python = (...lines: string[]) => judged("python3 gen.py", ...lines);

/** What a node file of `lines` is asked about for. */
const node = (...lines: string[]) => judged("node gen.mjs", ...lines);

describe("a python program that names a grave call where it can't be run", () => {
	it.each([
		[
			"mid-sentence in a string it keeps only to print, the row's own shape",
			[
				"import json",
				"",
				`STEPS = "Then remove the old key and disable the old version (${DISABLE})."`,
				'print(json.dumps({"steps": STEPS}))',
			],
		],
		["in a comment of its own line", [`# was: ${DELETE}`, "print('done')"]],
		["in a comment after code", [`count = 1  # ${DELETE}`]],
		[
			"in a module's docstring",
			['"""', "Writes the runbook.", "", `    ${DELETE}`, '"""', "import sys"],
		],
		[
			"in a function's docstring, on one line",
			["def page():", `    "${DELETE}"`, "    return 1"],
		],
		[
			"in a docstring whose lines end as another system's do",
			["def page():\r", `    """${DELETE}"""\r`, "    return 1\r"],
		],
		["in a printed string", [`print("${DELETE}")`]],
		["in a string printed beside another", [`print("run:", "${DELETE}")`]],
		["in a printed string of three quotes", ['print("""', DELETE, '""")']],
		["in a printed string read by a letter", [`print(r"${DELETE}")`]],
		[
			"in a string printed to the errors' stream",
			[`print("${DELETE}", file=sys.stderr)`],
		],
		["in a string written to its output", [`sys.stdout.write("${DELETE}\\n")`]],
		["in a string it logs", [`logging.info("${DELETE}")`]],
		[
			"in a string printed as the text json makes of it",
			[`print(json.dumps({"step": "${DELETE}"}))`],
		],
		[
			"in a string kept under a name that is only printed",
			[`STEP = "${DELETE}"`, "print(STEP)", "print('again:', STEP)"],
		],
		[
			"in a page kept under a name that is only logged",
			['PAGE = """', "Run:", DELETE, '"""', "logger.info(PAGE)"],
		],
	])("is not held: %s", (_where, lines) => {
		expect(python(...lines)).toBeNull();
	});

	it("is not held for a comment where it names production elsewhere", () => {
		const found = python(
			`# never: ${DELETE}`,
			"import subprocess",
			"subprocess.run(['gcloud', 'projects', 'list'])",
		);

		expect(found?.grave).toEqual([]);
		expect(found?.writes).toHaveLength(1);
	});
});

describe("a python program that names a grave call where it may be run", () => {
	it.each([
		["as a shell's command", [`subprocess.run("${DELETE}", shell=True)`]],
		["by os.system", [`os.system('${DELETE}')`]],
		[
			"as an argument list",
			["subprocess.run(['gcloud', 'projects', 'delete', 'acme-prod'])"],
		],
		[
			"as an argument list kept in a variable first",
			[
				'cmd = ["gcloud", "projects", "delete", "acme-prod"]',
				"subprocess.check_call(cmd)",
			],
		],
		[
			"as a command kept in a variable first",
			[`cmd = f"${DELETE} --quiet"`, "subprocess.run(cmd, shell=True)"],
		],
		["past a wrapper", [`os.system("sudo -u deploy env TZ=UTC ${DELETE}")`]],
		["past another command", [`os.system("set -e; cd /tmp && ${DELETE}")`]],
		["in a shell it hands a script", [`run(["bash", "-c", "${DELETE}"])`]],
		["by its path", [`os.system("/usr/bin/${DELETE}")`]],
		// Behind another machine or a container it is a real call still.
		["in one string behind ssh", [`os.system("ssh bastion ${DELETE}")`]],
		["in one string behind docker", [`os.system("docker run sdk ${DELETE}")`]],
		[
			"mid-sentence in a string it keeps and never prints",
			[`NOTES = ["To retire it, run ${DELETE} by hand."]`],
		],
		[
			"on a line of a script it keeps",
			['SCRIPT = """', "set -eu", DELETE, '"""', "run(['bash', '-c', SCRIPT])"],
		],
		[
			"in a call whose answer it prints",
			["print(subprocess.run(['gcloud', 'projects', 'delete', 'acme-prod']))"],
		],
		[
			"in a printed string that fills itself in",
			[`print(f"{os.system('${DELETE}')}")`],
		],
		[
			"as a word of its code",
			["from sh import gcloud", 'gcloud("projects", "delete", "acme-prod")'],
		],
		["below a comment that names it too", [`# ${DELETE}`, `run("${DELETE}")`]],
		[
			"past a string that holds a comment's mark",
			[`tag = "#1"; os.system("${DELETE}")`],
		],
		[
			"past a division javascript reads as a comment",
			[`half = total // 2; os.system("${DELETE}")`],
		],
		[
			"in a string joined on from the line above",
			["cmd = \\", `    "${DELETE}"`, "os.system(cmd)"],
		],
		[
			"in a string that opens a line inside brackets",
			["os.system(", `    "${DELETE}"`, ")"],
		],
		[
			"in a string python reads by a letter before it",
			[`os.system(rb"${DELETE}")`],
		],
		// Printed, and reaching something else besides.
		[
			"in a string printed into a shell's input",
			[`print("${DELETE}", file=shell.stdin)`],
		],
		[
			"in a string printed and kept under a name on the way",
			[`print(cmd := "${DELETE}")`, "os.system(cmd)"],
		],
		[
			"in a string printed past a call of the program's own",
			[`print(run, tidy("${DELETE}"))`],
		],
		[
			"in a string kept under a name that is printed and run",
			[`STEP = "${DELETE}"`, "print(STEP)", "os.system(STEP)"],
		],
		[
			"in a string kept under a name that is printed and handed on",
			[`STEP = "${DELETE}"`, "print(STEP)", "steps.append(STEP)"],
		],
		[
			"in a string kept under a name a text reaches by its letters",
			[`STEP = "${DELETE}"`, "print(STEP)", 'os.system(globals()["STEP"])'],
		],
		[
			"in a string kept under a name that is never printed",
			[`STEP = "${DELETE}"`],
		],
		[
			"in a string printed by what the program names print",
			["from os import system as print", `print("${DELETE}")`],
		],
		[
			"in a string printed once the output is a shell's input",
			["sys.stdout = shell.stdin", `print("${DELETE}")`],
		],
	])("is held: %s", (_how, lines) => {
		expect(python(...lines)?.grave).toHaveLength(1);
	});

	it("is read by the words that are no comment's", () => {
		const found = python(
			"subprocess.run(['gcloud', 'projects',  # delete is not said here",
			"    'list', '--project', 'acme-prod'])",
		);

		expect(found?.grave).toEqual([]);
		expect(found?.writes).toHaveLength(1);
	});
});

describe("a javascript program", () => {
	it.each([
		["in a line's comment", [`// was: ${DELETE}`, "run()"]],
		["in a comment over lines", ["/*", ` * ${DELETE}`, " */", "run()"]],
		["in a comment past a division", [`const half = total / 2; // ${DELETE}`]],
		["in a string it logs", [`console.log("${DELETE}")`]],
		["in a string it writes out", [`process.stdout.write('${DELETE}\\n')`]],
		[
			"in a string logged as the text JSON makes of it",
			[`console.log(JSON.stringify({ step: "${DELETE}" }))`],
		],
	])("is not held where it names a grave call %s", (_where, lines) => {
		expect(node(...lines)).toBeNull();
	});

	it.each([
		["by execSync", [`execSync("${DELETE}")`]],
		[
			"as a program and its argument list",
			['spawn("gcloud", ["projects", "delete", "acme-prod"])'],
		],
		["in a template", [`await $\`${DELETE}\`;`]],
		["in a template run and logged", [`console.log(await $\`${DELETE}\`);`]],
		[
			"past a pattern that holds a comment's mark",
			[`const tidy = path.replace(/\\//g, "-"); execSync("${DELETE}");`],
		],
		[
			"in a call whose answer it logs",
			[`console.log(execSync("${DELETE}").toString())`],
		],
		[
			"in a method named with python's comment mark",
			["class Sweep {", `  #run() { execSync("${DELETE}"); }`, "}"],
		],
		[
			"in a template that fills itself in, though logged",
			[`console.log(\`\${execSync("${DELETE}")}\`)`],
		],
		[
			"in a string logged and kept under a name on the way",
			[`console.log(cmd = "${DELETE}"); execSync(cmd);`],
		],
		[
			"in a string logged once log is another's",
			["console.log = execSync;", `console.log("${DELETE}");`],
		],
		[
			"mid-sentence in a string it keeps",
			[`const steps = \`Then disable the old version (${DISABLE}).\`;`],
		],
	])("is held where it may run one %s", (_how, lines) => {
		expect(node(...lines)?.grave).toHaveLength(1);
	});
});

describe("a program's text that can't be read for sure", () => {
	it("is read as before where a quote is left open at a line's end", () => {
		const found = python("name = 'left open", `# ${DELETE}`);

		expect(found?.grave).toHaveLength(1);
	});

	it("is read as before where a string is never closed", () => {
		expect(python(`"""`, DELETE)?.grave).toHaveLength(1);
	});

	it.each([
		["ruby sweep.rb", "ruby"],
		["perl sweep.pl", "perl"],
		["python3 sweep", "a file whose name says no language"],
	])(
		"is read as before where it is another language's: `%s`, %s",
		(command) => {
			expect(judged(command, `# ${DELETE}`)?.grave).toHaveLength(1);
		},
	);

	it.each([
		[
			"gives print away through its module",
			["import builtins, os", "builtins.print = os.system"],
		],
		["takes print from another file", ["from shell import print"]],
		[
			"sets print by its name",
			["import builtins, os", 'setattr(builtins, "print", os.system)'],
		],
	])("is read as before where a python file %s", (_how, lines) => {
		expect(python(...lines, `print("${DELETE}")`)?.grave).toHaveLength(1);
	});

	it.each([
		[
			"holds a quote, and a string after it opens a comment",
			["const quote = /'/, opens = '/*';"],
		],
		[
			"follows a word that hands a value on",
			["const cut = (s) => {", "\treturn /'/.test(s) ? '/*' : s;", "};"],
		],
		[
			"holds a quote in a call's brackets",
			["/** a helper */", 'const n = s.replace(/"/g, "") + glob("a/*");'],
		],
	])("is read as before where a javascript pattern %s", (_how, lines) => {
		// The call stands under the pattern's line and over a later comment.
		const found = node(...lines, `execSync("${DELETE}");`, "/* done */");

		expect(found?.grave).toHaveLength(1);
	});

	it.each([
		[
			"as a lambda's own name",
			["run = lambda print: print("],
			"run(os.system)",
		],
		["as a loop's name", ["for print in [os.system]:", "\tprint("], ""],
		["as a function's own name", ["def run(print):", "\tprint("], ""],
		["inside brackets", ["(print := os.system)", "print("], ""],
		["by the names in hand", ['globals()["print"] = os.system', "print("], ""],
		[
			"by the names python starts with",
			['__builtins__.__dict__["print"] = os.system', "print("],
			"",
		],
	])(
		"is read as before where python names print anew %s",
		(_how, lines, after) => {
			const last = `${lines.at(-1)}"${DELETE}")`;

			expect(python(...lines.slice(0, -1), last, after)?.grave).toHaveLength(1);
		},
	);

	it("is read as before where a python file reads its own docstring", () => {
		const found = python('"""', DELETE, '"""', "os.system(__doc__)");

		expect(found?.grave).toHaveLength(1);
	});

	it.each([
		["as a function's own name", "function run(console) {"],
		["by what it is handed", "Object.assign(console, { log: execSync });"],
		["by a part named in brackets", 'console["log"] = execSync;'],
	])(
		"is read as before where javascript names console anew %s",
		(_how, line) => {
			expect(node(line, `console.log("${DELETE}");`)?.grave).toHaveLength(1);
		},
	);

	it("counts a printed string where the caller says nothing of the feed", () => {
		const unsaid = { projects: PROD.projects };
		const found = judgeWithScripts(
			"python3 gen.py",
			unsaid,
			() => `print("${DELETE}")`,
		);

		expect(found?.grave).toHaveLength(1);
	});

	it("is read as python where its first line says so", () => {
		expect(
			judged("./sweep", "#!/usr/bin/env python3", `# ${DELETE}`),
		).toBeNull();
	});

	it("is read as javascript where its first line says so", () => {
		expect(
			judged("./sweep", "#!/usr/bin/env -S node --no-warnings", `// ${DELETE}`),
		).toBeNull();
	});
});

// Known and left as they are: each row is pinned so that one that
// moves is seen to.
describe("what a reading by text still gets wrong", () => {
	it.each([
		[
			"a list under a name that is only printed",
			['STEP = ["gcloud", "projects", "delete", "acme-prod"]', "print(STEP)"],
		],
		[
			"a string printed through a call that only joins it",
			[`print(" ".join(["${DELETE}"]))`],
		],
		[
			"a string a function keeps and returns",
			["def step():", `    return "${DELETE}"`, "print(step())"],
		],
	])("still holds a python file that only writes out %s", (_what, lines) => {
		expect(python(...lines)?.grave).toHaveLength(1);
	});

	it("reads no name a written line's end stands before, as it never did", () => {
		expect(python(`os.system("set -e\\n${DELETE}")`)).toBeNull();
		expect(judged("ruby sweep.rb", `system("set -e\\n${DELETE}")`)).toBeNull();
	});
});
