# Rules the Code's Layout Keeps

How the code is laid out: a domain owns its seams, a helper lives once, a
relative import names its `.ts` file, a program lives in its own file,
a long file says why it is long, an empty catch says why its error can
go, each catch in the cloud guard is counted for its file, a linter is turned off no more often
than before, a test is skipped where it is written no more often than
before, a test imports each shell script it runs, a host case
marked as one platform's alone names Linux, one script alone runs ssh
itself, no code asks for the hypha tool by the name it had, no code runs
mycelium by its bare name past the program its machine's node runs, and googleapis' types come from each API's own module, so a
typecheck reads six APIs rather than 328, and the model providers'
SDKs stay out of it. Every Chrome the package starts keeps to the
pipe, importing the web analysis starts no browser and loads no
decoder, and the cutover's programs import none of pi's packages.
That no file names what builds on the package (a
machine, an employer, a machine repository or the work's own) is
core.nix's to hold, by its `stands-alone` and `stands-alone-waits`
checks over this folder.

Five lists wait here and only shrink: `long-files-waiting.txt`, the long
files not yet split, `suppressions-waiting.txt`, each file's suppression
comments not yet fixed away, `skips-waiting.txt`, each test file's skips
not yet taken off (`tests-stay-on.test.ts`), `lint-rules-off.txt`, each
lint rule Biome's config turns off or lowers beneath its preset's level
(`lint-rules-stay-on.test.ts`), and `embedded-programs.txt`,
the programs still written inside another file. `pnpm check` runs the first
four's rules as the head has them, so `scripts/merge-gate.sh` runs
main's copy of them at every merge, with main's `package-files.ts`, which lists the
package's files for them as code-health does. They judge the tree the
merge would make, so a line main took off since a branch was cut stays
off.

`the-type-check-stays-strict.test.ts` has no list, since nothing waits:
it writes down every setting `pnpm typecheck` runs with, and the gate
runs main's copy of it beside the four, so a change that loosens one,
or sets one the rule doesn't know, is refused by a rule it can't have
changed. A setting changes in two changes: one that has the rule allow
the new value beside the old, then the one that sets it.
`the-checks-stay-whole.test.ts` has none either, and the gate runs
main's copy of it the same way: it writes down what the other checks
the gates run by name run (`pnpm lint`, `knip`, `load-check` and
`test:host`), and holds whole, each by a digest of its text, the
three files that set which tests a lane runs and how a failure
counts: vitest's two configs and the plugin they load. So a change
to those scripts or files that has a name run something else, takes a
test the digest holds out of the process lane or has a failed case
asked again is refused, wherever in them it is written. One more test
named at the end of the process lane's list is refused too, and told
to name itself `NAME.process.test.ts`, which no list holds, so no two
changes meet at that list's end; any change
to a line the digest takes in lands in two changes, the first putting
in the rule the entry the refusal names. Its header says what it
leaves free, the setup files, a test's own retry, a test's file
emptied or made a link, and the browser lane among them.
`lint-rules-stay-on.test.ts` does the same for Biome's config, which
judges a head by the head's own copy: every setting but the rules'
levels is written in it, and a rule turned off, or lowered beneath the
level the preset gives it, is a line of its list. That list never
gains a line: one that must come takes a change to the gate first.
Its header says what it leaves free, the preset's own levels, a
rule's options and the plugin's own file among them.

`package-files.test.ts` holds that list to what git keeps of the package
whether it is a repository's top or a folder of one, and the package's
ignore file to keeping its own `result` and `target` folders where the
repository around it ignores those names.

`the-gate-lists-what-main-judges.test.ts` holds
`scripts/judged-by-main.txt`, the paths a gate reads of main's own tree,
to the gate's scripts as they stand: the repository's own gate is to
let a pass made against an older main stand only where none of them
moved, for a head that holds all that main has of the package. Its
last case keeps, in `gate-lines-naming-main.txt`, every line of those
scripts that names main by a name the case knows, and fails where one
changes or a new one comes, so the list is weighed again: a guard
against forgetting, which a read under another name passes.

`the-gate-lists-what-decides-a-lane.test.ts` holds
`scripts/lanes-decided-by-main.txt`, the files of main whose move
alone voids a pass begun before it, to the gate's scripts as they
stand: every line names a file the package holds and one
`judged-by-main.txt` names, and every script that starts tests, or
the check that picks them, is on the list or among those the case
names as weighed and left off, each with why. A script that comes
to start tests fails there until it is weighed: a guard against
forgetting, which a script that picks tests by another word passes.
Both read a list through `tests/scripts/support/gate-list.ts`, which
asks git what a line names in a repository made for the case.

`the-tests-list-names-what-a-test-imports.test.ts` holds
`scripts/both-moved-by-tests.txt`, the paths a merged run passes on
the word of the tests that reach them where main and a head both
moved one, to files a test loads by an import: each line opens with
`tests/`, where it names nothing under `tests/package` and ends as
a file a test can import ends, or with one of the source's two
folders, `extensions/` and `lib/`, where it ends `.ts`, so the list
can't hand the tests a script, a page or a module run by its path.
The source stands there by a ruling the list's header tells, with
what it gives up. A list with no line passes. Its header says what
it leaves to a reader, a file no test imports among them.

`a-test-reaches-every-source-file-with-code.test.ts` holds how many
files of the source that list hands to tests none of which load
them: every file under `extensions/` and `lib/` that declares a
function, constant, class or enum is reached from a unit or process
test by the walk a host's fingerprint uses
(`scripts/host-reach.ts`), save the few it names, each an
extension's entry or a module only an entry imports, which a merged
run's rules load and nothing runs. A new such file fails it until a
test imports the file or it is named with the rest.

`hidden-declarations-are-kept-by-session.test.ts` holds a tool that
hides a declaration to the names its session kept
(`hiddenAtHead` in `lib/internal/cache/head-hidden.ts`): a name the
code starts or stops hiding moves every tool after it in the list
that leads a running session's request, and the session's next call
reads no cache. It reads the file only, so a name hidden beside the
call is not found; `pnpm lay-cost` asks pi itself.
