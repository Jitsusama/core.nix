/**
 * A loop that waits beside a read of a remote is a poll of it, and is
 * turned toward a sense; a fetch with no loop, a retry of a fetch that
 * failed and a loop that waits on something local are left alone.
 *
 * One loop here is a cell's own line of 17 December 2026, as it sent
 * it. The others are the shapes the day's finding names (a fetch or a
 * listing of a remote's main every 20 to 120 s until a pull request
 * lands), written here, not quoted from any session.
 */

import { describe, expect, it } from "vitest";
import { remotePollRefusal } from "../../../../lib/internal/shell/remote-poll.ts";

/**
 * A loop a cell was refused for on the day the guard reached its
 * machine, as it sent it but for a machine's and a hypha's name: it
 * reads a file on its own machine each minute, and asks the remote
 * only where that file names a commit its checkout lacks.
 */
const A_LOCAL_WATCH = `cd ~/src/core.nix && M=a8934aa8b7f8fd2c770fce28055575b35837729c; for i in $(seq 1 100); do H=$(cat /nix/var/nix/profiles/node-harness/share/agentic-harness/commit 2>/dev/null); if [ -n "$H" ]; then git cat-file -e "$H^{commit}" 2>/dev/null || git fetch --no-tags -q origin "$H" 2>/dev/null; if git merge-base --is-ancestor "$M" "$H" 2>/dev/null; then echo "HELD: harness $H at $(date -u +%H:%M:%SZ)"; exit 0; fi; fi; sleep 60; done; echo "not held after 100 min: harness $H"; exit 1`;

/** The loop one cell ran in the background for two hours, word for word. */
const A_CELLS_OWN = `cd ~/.local/state/pi/agentic-harness.pi/work/trees/worktree-github-Jitsusama-core.nix-jitsusama-seal-gives-back-carried-trees && H=674a6ad16b2d1f251186a318ee40c9ff8502e4ad; last=""; for i in $(seq 1 96); do m=$(git ls-remote origin refs/heads/main | cut -f1); if [ -n "$m" ] && [ "$m" != "$last" ]; then last=$m; git fetch -q origin main; if git merge-base --is-ancestor $H origin/main; then echo "MERGED: main $m holds $H"; git log --first-parent --format='%H %P %cI %s' origin/main | grep -m1 "$H"; exit 0; fi; fi; sleep 300; done; echo "NOT MERGED after 8 hours; main at $last"`;

/**
 * A watch a cell was refused for three times on 17 December 2026, as
 * it sent it but for the folder its merge wrote its steps in: each
 * round waits on a sense of main's head, fetches only once that sense
 * moved, and sleeps only where the wait itself failed.
 */
const A_SENSED_WATCH = `cd /home/worker/src/core.nix && seq=3242; bad=0; end=$(( $(date +%s) + 5400 )); while [ $(date +%s) -lt $end ]; do out=$(mycelium sensed --cell 0CXXPH --after $seq --wait 120 2>/dev/null) || { bad=$((bad+1)); if [ $bad -gt 20 ]; then echo "sensed failed 20 times, $(date -u +%H:%M:%SZ)"; exit 4; fi; sleep 30; }; if grep -q "^ended rc=" $TMPDIR/road/out/steps.txt 2>/dev/null; then echo "ROAD ENDED $(date -u +%H:%M:%SZ)"; cat $TMPDIR/road/out/steps.txt; exit 0; fi; [ -z "$out" ] && continue; new=$(printf '%s\\n' "$out" | jq -r '.seq' | sort -n | tail -1); [ -n "$new" ] && seq=$new; git fetch -q origin main; if ! git diff --quiet 47b063162b2c origin/main -- modules/agents/src/wants.rs modules/agents/src/wants/own_words.rs modules/agents/src/wants/gave_way.rs modules/quickshell/launcher/TalkAnswers.js; then echo "MAIN MOVED A LISTED FILE at $(date -u +%H:%M:%SZ), main $(git rev-parse origin/main)"; git log --format='%h %s' 47b063162b2c..origin/main -- modules/agents/src/wants.rs modules/agents/src/wants/own_words.rs modules/agents/src/wants/gave_way.rs modules/quickshell/launcher/TalkAnswers.js | cat; exit 3; fi; done; echo "time passed $(date -u +%H:%M:%SZ)"`;

describe("a loop that polls a remote", () => {
	it.each([
		["a cell's own loop of 17 December", A_CELLS_OWN],
		[
			"until a fetched main holds a commit",
			"until git fetch -q origin main && git merge-base --is-ancestor $SHA origin/main; do sleep 60; done; echo landed",
		],
		[
			"while a fetched main lacks a commit",
			"while ! (git fetch -q origin main; git merge-base --is-ancestor abc123 origin/main); do sleep 20; done",
		],
		[
			"a listing read inside a quoted test",
			'until [ "$(git ls-remote origin refs/heads/main | cut -f1)" != "$OLD" ]; do sleep 120; done',
		],
		[
			"a listing piped to grep as the test",
			"until git ls-remote origin main | grep -q $SHA; do sleep 30; done",
		],
		[
			"a counted loop in another folder",
			"for i in $(seq 1 90); do git -C ~/src/core fetch --quiet origin main; git -C ~/src/core log --oneline origin/main | grep -q 'Merge pull request #13000' && break; sleep 45; done",
		],
		[
			"an endless loop over several lines",
			"while true; do\n  git fetch origin\n  git branch -r --contains $SHA | grep -q origin/main && break\n  sleep 90\ndone",
		],
		[
			"a fetch that names no remote",
			"while sleep 60; do git fetch; git log -1 --format=%H origin/main; done",
		],
		[
			"a pull in the loop's place",
			"while sleep 60; do git pull --ff-only; test -f flake.lock.new && break; done",
		],
		[
			"a wait written as a timed read",
			"until git ls-remote origin main | grep -q $SHA; do read -t 60 _ < <(tail -f /dev/null); done",
		],
		[
			"a pull request's head listed each round",
			'until [ "$(git ls-remote origin refs/pull/12/head | cut -f1)" = "$SHA" ]; do sleep 60; done',
		],
		[
			"a ref no sense watches listed beside a branch",
			"while sleep 120; do git ls-remote origin refs/judged/main refs/heads/main | grep -q $SHA && break; done",
		],
		[
			"a ref no sense watches fetched beside a branch",
			"while sleep 120; do git fetch -q origin main refs/judged/main; git merge-base --is-ancestor $SHA FETCH_HEAD && break; done",
		],
		[
			"a wait for a branch to appear",
			"until git ls-remote --exit-code origin refs/heads/topic; do sleep 30; done",
		],
		[
			"a loop handed to a shell of its own",
			"nohup bash -c 'until git fetch -q origin main && git merge-base --is-ancestor abc origin/main; do sleep 60; done' > watch.log 2>&1 &",
		],
		[
			"a loop a transient service runs",
			'systemd-run --user --unit=watch-main --collect -- bash -c "while ! git ls-remote origin main | grep -q abc; do sleep 120; done > log 2>&1"',
		],
		[
			"a fetch each round whose failure skips the round",
			"for i in $(seq 1 24); do sleep 110; git fetch -q --no-tags origin main 2>/dev/null || continue; git merge-tree --write-tree HEAD origin/main > /dev/null || exit 3; done",
		],
		[
			"a fetch each round after a change of folder",
			"while true; do cd ~/src/core && git fetch -q origin main; git merge-base --is-ancestor $SHA origin/main && break; sleep 60; done",
		],
		[
			"a fetch each round in an if's own test",
			"while sleep 60; do if git fetch -q origin main && git merge-base --is-ancestor $SHA origin/main; then break; fi; done",
		],
		[
			"a sense read with no wait, beside a sleep",
			"while sleep 60; do mycelium sensed --cell 5GV2AH --after $seq > $TMPDIR/sensed; git fetch -q origin main; git merge-base --is-ancestor $SHA origin/main && break; done",
		],
		[
			"a sleep and a fetch in a loop inside one that waits on a sense",
			"while mycelium sensed --cell 5GV2AH --after $seq --wait 600 > /dev/null; do until git fetch -q origin main && git merge-base --is-ancestor $SHA origin/main; do sleep 60; done; done",
		],
		[
			"a sense waited on once, before the loop",
			"mycelium sensed --cell 5GV2AH --after 12 --wait 600; until git fetch -q origin main && git merge-base --is-ancestor $SHA origin/main; do sleep 60; done",
		],
		[
			"a wait on a sense that only a message names",
			"while sleep 60; do echo 'next: mycelium sensed --cell 5GV2AH --wait 120'; git fetch -q origin main; git merge-base --is-ancestor $SHA origin/main && break; done",
		],
		[
			"a listing each round, though its fetch waits on a test",
			'while sleep 120; do j=$(git ls-remote origin refs/heads/main | cut -f1); [ "$j" != "$last" ] && git fetch -q origin "$j"; last=$j; done',
		],
	])("is turned toward a sense: %s", (_, command) => {
		const reason = remotePollRefusal(command);

		expect(reason).toContain("A sense watches");
		expect(reason).toContain("mesh_sense");
	});

	it("names the want for a pull request and for core's main, and the command a script blocks on", () => {
		const reason = remotePollRefusal(A_CELLS_OWN);

		expect(reason).toContain("changes/github.com/OWNER/NAME/NUMBER on=state");
		expect(reason).toContain("refs/core/main on=head");
		expect(reason, "and what serves another repository's branch").toContain(
			"wait on its pull request's state",
		);
		expect(reason).toContain(
			"mycelium sensed --cell ADDRESS --after SEQ --wait SECONDS",
		);
	});
});

describe("what is no poll of a remote", () => {
	it.each([
		["one plain fetch", "git fetch origin main"],
		[
			"a fetch and a listing with no loop",
			"git fetch -q origin main && git ls-remote origin main && git log --oneline -3 origin/main",
		],
		[
			"a fetch in a build script with no loop",
			"git fetch origin main && pnpm install --frozen-lockfile && pnpm check",
		],
		[
			"a fetch beside a short settle, with no loop",
			"git push origin HEAD && sleep 5 && git fetch origin && git status -sb",
		],
		[
			"a loop that waits on a local file",
			"until test -f $TMPDIR/run.done; do sleep 30; done; cat $TMPDIR/run.log",
		],
		[
			"a loop that waits on a local process",
			"while kill -0 $PID 2>/dev/null; do sleep 15; done; echo ended",
		],
		[
			"a loop that waits on a local file, then one fetch",
			"while [ ! -f build.ok ]; do sleep 10; done; git fetch origin main",
		],
		[
			"a fetch, then a loop that waits on a local file",
			"git fetch origin main; until grep -q rc= run.log; do sleep 20; done",
		],
		["a cell's own watch of a file on its machine", A_LOCAL_WATCH],
		[
			"a fetch only where a local test failed",
			"while true; do c=$(cat $TMPDIR/commit); git cat-file -e $c 2>/dev/null || git fetch -q origin $c; git merge-base --is-ancestor $M $c && break; sleep 60; done",
		],
		[
			"a fetch only inside an if a local test opens",
			"until [ -f $TMPDIR/stop ]; do if ! git cat-file -e $(cat $TMPDIR/commit); then\n  git fetch -q origin main\nelse\n  echo held\nfi; sleep 30; done",
		],
		[
			"a listing of a ref no sense watches",
			'M=abc123; for i in $(seq 1 96); do j=$(git ls-remote origin refs/judged/main 2>/dev/null | cut -f1); [ -n "$j" ] && git fetch -q --no-tags origin refs/judged/main 2>/dev/null; git merge-base --is-ancestor $M FETCH_HEAD && break; sleep 300; done',
		],
		[
			"a fetch of a ref no sense watches",
			"while sleep 120; do git fetch -q --no-tags origin +refs/mycelium/green:refs/remotes/origin/green > /dev/null; git merge-base --is-ancestor $SHA origin/green && break; done",
		],
		[
			"a fetch only where a test in brackets passes",
			"for i in $(seq 1 100); do [ -s $TMPDIR/wants-main ] && git fetch -q origin main; test -f $TMPDIR/done && break; sleep 30; done",
		],
		["a cell's own watch that waits on a sense", A_SENSED_WATCH],
		[
			"a fetch, then a wait on a sense, with a pause where the wait failed",
			"until git fetch -q origin main && git merge-base --is-ancestor $SHA origin/main; do mycelium sensed --cell 5GV2AH --after $seq --wait 600 > /dev/null || sleep 30; done",
		],
		[
			"a wait on a sense read inside double quotes",
			'while true; do out="$(mycelium sensed --cell 5GV2AH --after $(cat $TMPDIR/seq) --wait 120)"; git fetch -q origin main; git merge-base --is-ancestor $SHA origin/main && break; sleep 2; done',
		],
		[
			"a wait on a sense in a loop inside the one that fetches",
			'while true; do until out=$(mycelium sensed --cell 5GV2AH --after $seq --wait 300) && [ -n "$out" ]; do sleep 5; done; git fetch -q origin main; git merge-base --is-ancestor $SHA origin/main && break; done',
		],
		[
			"a wait on a sense handed to a shell of its own",
			"nohup bash -c 'while out=$(mycelium sensed --cell 5GV2AH --after 12 --wait=900) || sleep 30; do git fetch -q origin main; git merge-base --is-ancestor abc origin/main && break; done' > watch.log 2>&1 &",
		],
		[
			"a retry of a fetch that failed",
			"until git fetch -q origin main; do sleep 5; done; git log -1 origin/main",
		],
		[
			"a counted retry of a fetch that failed",
			"for try in 1 2 3; do git fetch origin main && break; sleep 5; done",
		],
		[
			"a retry that tests the fetch with if",
			"for try in 1 2 3; do if timeout 60 git fetch origin main; then break; fi; sleep 5; done",
		],
		[
			"a retry written with while and a bang",
			"while ! git fetch --quiet origin; do sleep 3; done",
		],
		[
			"a fetch of each branch a list names",
			"for branch in main release; do git fetch origin $branch; sleep 1; done",
		],
		[
			"a loop that fetches from a folder on disk",
			"until git fetch -q /srv/mirror/core.git main && test -s FETCH_HEAD; do sleep 10; done",
		],
		[
			"a loop with a fetch and no wait",
			"for remote in origin upstream; do git fetch $remote; done",
		],
		[
			"a loop only a message names",
			"git commit -m 'drop the loop: until git fetch origin main; do sleep 60; done'",
		],
		[
			"a loop only a heredoc holds",
			"cat > $TMPDIR/note.txt <<'EOF'\nuntil git ls-remote origin main | grep -q abc; do sleep 60; done\nEOF",
		],
		[
			"a word that only looks like a loop",
			"echo waiting for main; sleep 2; git fetch origin main; echo done",
		],
	])("is left alone: %s", (_, command) => {
		expect(remotePollRefusal(command)).toBeUndefined();
	});
});
