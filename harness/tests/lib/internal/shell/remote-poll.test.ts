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

/** The loop one cell ran in the background for two hours, word for word. */
const A_CELLS_OWN = `cd ~/.local/state/pi/agentic-harness.pi/work/trees/worktree-github-Jitsusama-core.nix-jitsusama-seal-gives-back-carried-trees && H=674a6ad16b2d1f251186a318ee40c9ff8502e4ad; last=""; for i in $(seq 1 96); do m=$(git ls-remote origin refs/heads/main | cut -f1); if [ -n "$m" ] && [ "$m" != "$last" ]; then last=$m; git fetch -q origin main; if git merge-base --is-ancestor $H origin/main; then echo "MERGED: main $m holds $H"; git log --first-parent --format='%H %P %cI %s' origin/main | grep -m1 "$H"; exit 0; fi; fi; sleep 300; done; echo "NOT MERGED after 8 hours; main at $last"`;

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
