/**
 * Which steps of a command run a VM here: each read alone, in the
 * folder it runs in, so a step that stays here speaks for itself and
 * never for VM work beside it (council 000033, F70; council 000034).
 */

import { describe, expect, it } from "vitest";
import { vmStepsHere } from "../../../../lib/internal/priority/vm-here.ts";

const HOME = "/home/someone";
const PUBLIC = `${HOME}/src/public`;
const PROJECT = `${HOME}/src/tideline`;
const VM = "nix build --no-link -L .#checks.x86_64-linux.vm-a";
const LOOP_STEP = 'do nix build --no-link -L ".#checks.x86_64-linux.vm-$c"';
const LOOP = `for c in a b; ${LOOP_STEP}; done`;
/** A timed run known by its wrapper's path, and one named from inside its project. */
const TIMED = "node /src/tideline/tools/timed.mjs boot --";
const INSIDE = "node tools/timed.mjs boot --";
/** A VM test under a wrapper whose last quoted word reads as a shell's. */
const LOCKED = "flock /tmp/lock run-subtests vm-a 'boots and logs in'";

/** The VM steps of each command, run from `cwd` on a machine told `words`. */
function vmsOf(
	commands: Readonly<Record<string, string>>,
	cwd = PUBLIC,
	words: readonly string[] = ["tideline"],
): Record<string, string[] | undefined> {
	return Object.fromEntries(
		Object.entries(commands).map(([name, command]) => [
			name,
			vmStepsHere(command, cwd, { timedProjects: words }, HOME)?.map(
				({ text }) => text.trim(),
			),
		]),
	);
}

describe("the steps of a command that run a VM here", () => {
	it("names VM work in a step beside one that stays here", () => {
		expect(
			vmsOf({
				timedBefore: `${TIMED} true && ${LOOP}`,
				timedAfter: `${LOOP}; ${TIMED} true`,
				timedWrappingAnother: `${TIMED} ${VM} && ${VM}`,
				needsThisMachine: `run-subtests -I vm-a && ${LOOP}`,
				dryRun: `nix build --dry-run .#checks.x86_64-linux.vm-a && ${LOOP}`,
				driver: `nix build .#checks.x86_64-linux.vm-a.driver && ${LOOP}`,
				// A function's body speaks for itself too, never for its call.
				timedByAFunction: `t() { ${TIMED} "$@"; }; t ${VM}`,
			}),
		).toEqual({
			timedBefore: [LOOP_STEP],
			timedAfter: [LOOP_STEP],
			timedWrappingAnother: [VM],
			needsThisMachine: [LOOP_STEP],
			dryRun: [LOOP_STEP],
			driver: [LOOP_STEP],
			timedByAFunction: [`t ${VM}`],
		});
	});

	it("leaves a timed run with what it wraps, by the words it is told", () => {
		const wrapped = {
			alone: `${TIMED} ${VM}`,
			piped: `${TIMED} ${VM} | tee log`,
			aShell: `${TIMED} bash -c 'true; ${VM}'`,
			aShellUnderTimeout: `timeout 600 ${TIMED} bash -c 'true; ${VM}'`,
			aShellUnderDirenv: `direnv exec . ${TIMED} bash -c '${VM}'`,
			aShellUnderEnv: `env A=1 ${TIMED} sh -c "${VM}"`,
			inAGroup: `( ${TIMED} ${VM} )`,
		};

		expect({
			told: vmsOf(wrapped),
			untold: vmsOf({ alone: wrapped.alone }, PUBLIC, []),
		}).toEqual({
			told: {
				alone: [],
				piped: [],
				aShell: [],
				aShellUnderTimeout: [],
				aShellUnderDirenv: [],
				aShellUnderEnv: [],
				inAGroup: [],
			},
			untold: { alone: [wrapped.alone] },
		});
	});

	it("knows a timed run by the folder its own step runs in", () => {
		const wrapped = `${INSIDE} ${VM}`;

		expect({
			inTheProject: vmsOf({ run: wrapped }, PROJECT).run,
			...vmsOf({
				afterItsCd: `cd ${PROJECT} && ${wrapped}`,
				afterLeavingIt: `cd ${PROJECT} && npm test; cd ${PUBLIC} && ${wrapped}`,
				inAGroupThatMoves: `(cd ${PROJECT} && ${wrapped})`,
				inBracesThatMove: `{ cd ${PROJECT} && ${wrapped}; } | tee log`,
				inAShellThatMoves: `bash -c 'cd ${PROJECT} && ${wrapped}'`,
			}),
		}).toEqual({
			inTheProject: [],
			afterItsCd: [],
			afterLeavingIt: [wrapped],
			inAGroupThatMoves: [],
			inBracesThatMove: [],
			inAShellThatMoves: [],
		});
	});

	// Read whole, a `cd` written anywhere named the project. A step whose
	// folder can't be followed is read after every move before it, so
	// such a timed run still stays and VM work there is still named; a
	// move gives where it goes and no other word on its line.
	it("reads a step whose folder can't be followed after the moves before it", () => {
		expect(
			vmsOf({
				aVariable: `cd $W/tideline && ${INSIDE} ${VM}`,
				aRedirection: `cd ${PROJECT} 2>/dev/null && ${INSIDE} ${VM}`,
				knownThenLost: `cd ${PROJECT} && pushd x && popd && ${INSIDE} ${VM}`,
				besideIt: `cd $W/tideline && ${INSIDE} true && ${LOOP}`,
				nowhereKnown: `cd "$(mktemp -d)" && ${LOOP}`,
				aWordOnTheMove: `cd "$W" ${TIMED} true; ${LOOP}`,
				aShellAfterIt: `cd $W/tideline && ${INSIDE} bash -c '${VM}'`,
				aGroupAfterIt: `cd $W/tideline && ( ${INSIDE} ${VM} )`,
			}),
		).toEqual({
			aVariable: [],
			aRedirection: [],
			knownThenLost: [],
			besideIt: [LOOP_STEP],
			nowhereKnown: [LOOP_STEP],
			aWordOnTheMove: [LOOP_STEP],
			aShellAfterIt: [],
			aGroupAfterIt: [],
		});
	});

	it("reads the steps of a group and of a shell's quoted word", () => {
		expect(
			vmsOf({
				braces: `{ ${TIMED} true; ${LOOP}; } 2>&1 | tee log`,
				subshell: `( ${TIMED} true; ${LOOP} )`,
				loopBody: `for c in a b; do { ${TIMED} true; ${VM}; }; done`,
				shell: `bash -c '${TIMED} true; ${VM}'`,
				shellInAGroup: `( run-subtests -I vm-a; bash -c '${TIMED} true; ${VM}' )`,
				shellUnderTimeout: `timeout 600 bash -c '${TIMED} true; ${VM}'`,
				redirected: `( ${TIMED} true; ${VM} ) > log 2>&1`,
				holdingACloser: `( echo ")"; ${TIMED} true; ${VM} )`,
				threeDeep: `{ { { ${TIMED} true; ${VM}; }; }; }`,
				vmWordsOfItsOwn: LOCKED,
			}),
		).toEqual({
			braces: [LOOP_STEP],
			subshell: [LOOP_STEP],
			loopBody: [VM],
			shell: [VM],
			shellInAGroup: [VM],
			shellUnderTimeout: [VM],
			redirected: [VM],
			holdingACloser: [VM],
			threeDeep: [VM],
			vmWordsOfItsOwn: [LOCKED],
		});
	});

	it("reads a group past each word a compound command puts before one", () => {
		const group = `{ ${TIMED} true; ${VM}; }`;

		expect(
			vmsOf({
				afterIf: `if ${group}; then :; fi`,
				afterWhile: `while ${group}; do :; done`,
				afterUntil: `until ${group}; do :; done`,
				afterThen: `if true; then ${group}; fi`,
				afterElse: `if true; then :; else ${group}; fi`,
				afterElif: `if false; then :; elif ${group}; then :; fi`,
				afterNot: `! ${group}`,
				afterTime: `time ${group}`,
				aFunction: `f() ${group}; f`,
				aFunctionByKeyword: `function f ${group}; f`,
			}),
		).toEqual({
			afterIf: [VM],
			afterWhile: [VM],
			afterUntil: [VM],
			afterThen: [VM],
			afterElse: [VM],
			afterElif: [VM],
			afterNot: [VM],
			afterTime: [VM],
			aFunction: [VM],
			aFunctionByKeyword: [VM],
		});
	});

	// The closer that matches ends a group, so a `case` arm's `)` ends
	// one early and what follows it is read as it stands, never dropped.
	it("reads what follows a group's closer", () => {
		expect(
			vmsOf({
				aCaseArm: `case $x in\n(a) ${VM} ;;\nesac\n${TIMED} true`,
				anIfsTest: `if (true) then ${VM}; fi; ${TIMED} true`,
				aCaseInASubshell: `( case $x in a) ${VM} ;; esac; ${TIMED} true )`,
				aPipe: `{ ${TIMED} true; } | ${VM}`,
			}),
		).toEqual({
			aCaseArm: [VM],
			anIfsTest: [`then ${VM}`],
			aCaseInASubshell: [VM],
			aPipe: [VM],
		});
	});

	// Past the groups it follows, where a word runs commands of its own
	// and where a shell's word can't be read, a step is read as the whole
	// command once was: all at once and from no folder, so a timed run by
	// its path speaks and a folder doesn't.
	it("reads a step whole and from no folder where it can't read inside it", () => {
		const tooDeep = (steps: string) => `{ { { { ${steps}; }; }; }; }`;
		const unread = `bash -c $'cat <\\<\\<x; ${VM}'`;

		expect({
			...vmsOf({ besideATimedRun: tooDeep(`${TIMED} true; ${VM}`) }),
			...vmsOf({ inTheProject: tooDeep(`npm test; ${VM}`) }, PROJECT),
			...vmsOf({ aShellsWord: unread }),
			...vmsOf(
				{
					aWordThatRuns: `x=$(npm test; ${VM})`,
					aBacktickThatRuns: `x=\`npm test; ${VM}\``,
					aShellTooDeep: `{ { { bash -c 'npm test; ${VM}'; }; }; }`,
					aShellsOwnTestRun: `npm test -- bash -c '${VM}'`,
					aTimedRunWithOne: `${INSIDE} ${VM} --cores "$(nproc)"`,
					aTimedRunByItsPath: `${TIMED} ${VM} --cores "$(nproc)"`,
					aTimedRunAfterItsCd: `cd ${PROJECT} && ${INSIDE} ${VM} --cores \`nproc\``,
				},
				PROJECT,
			),
		}).toEqual({
			besideATimedRun: [],
			inTheProject: [`{ npm test; ${VM}; }`],
			aShellsWord: [unread],
			aWordThatRuns: [`x=$(npm test; ${VM})`],
			aBacktickThatRuns: [`${VM}\``],
			aShellTooDeep: [`bash -c 'npm test; ${VM}'`],
			aShellsOwnTestRun: [],
			aTimedRunWithOne: [`${INSIDE} ${VM} --cores "$(nproc)"`],
			aTimedRunByItsPath: [],
			aTimedRunAfterItsCd: [],
		});
	});

	it("names the folder each VM step runs in, or none where it can't be followed", () => {
		const command = `cd ${HOME}/src/other && ${VM}; ( cd ${HOME}/src/third && ${VM} ); bash -c 'cd ${HOME}/src/fourth && ${VM}'; cd "$W" && ${VM}`;

		expect(
			vmStepsHere(command, PUBLIC, {}, HOME)?.map(({ cwd }) => cwd),
		).toEqual([
			`${HOME}/src/other`,
			`${HOME}/src/third`,
			`${HOME}/src/fourth`,
			undefined,
		]);
	});

	it("reads no step from a comment or a heredoc's body", () => {
		expect(
			vmsOf({
				commentNamingOne: `# was: cd repo && ${VM}\ngit status`,
				commentWithAQuote: `# don't wait for this\n${TIMED} true\n${LOOP}`,
				commentInAShell: `bash -c 'make lint # was; ${VM}'`,
				commentThatAsksToStay: `bash -c '${TIMED} true # --here\n${VM}'`,
				heredoc: `cat > note <<EOF\nwords; ${VM}\nEOF\n${TIMED} true\n${LOOP}`,
			}),
		).toEqual({
			commentNamingOne: [],
			commentWithAQuote: [LOOP_STEP],
			commentInAShell: [],
			commentThatAsksToStay: [VM],
			heredoc: [LOOP_STEP],
		});
	});

	it("says nothing of a command whose steps it can't read", () => {
		expect(vmsOf({ hereString: `cat <<<x; ${LOOP}` })).toEqual({
			hereString: undefined,
		});
	});
});
