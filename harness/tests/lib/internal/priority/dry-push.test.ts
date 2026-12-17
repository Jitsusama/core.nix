/**
 * Publish's dry push, the one push of Wharf that goes free of the walks'
 * turn, and every lookalike that stays a walk and keeps the hooks refusal.
 */

import { describe, expect, it } from "vitest";
import {
	kindOf,
	skipsPushHooks,
} from "../../../../lib/internal/priority/queue.ts";
import { WALK } from "../../../../lib/internal/priority/walk-kind.ts";
import { onlyPushesDry } from "../../../../lib/internal/priority/walk-steps.ts";
import { PLACE_TOLD } from "./place-told.ts";

describe("publish's dry push", () => {
	const home = "/home/j";
	const inWharf = {
		...PLACE_TOLD,
		cwd: `${home}/wharf/trees/w-main/src`,
		home,
	};

	it("leaves publish's dry push out of the walks, and no other", () => {
		// publish's check of whether a branch is already there, which sent
		// nothing yet waited behind Wharf's walks (#2567, round C).
		for (const dry of [
			"git -C /home/j/wharf/trees/w-main/src push --dry-run --porcelain --no-verify -- origin abc:refs/heads/x",
			"git push -n --no-verify -- origin x",
			// The same look asking git for whole ids, as the work tool
			// sends it: the one git option the shape takes.
			`git -C ${inWharf.cwd} -c core.abbrev=no push --dry-run --porcelain --no-verify -- origin abc:refs/heads/x`,
			"git -c core.abbrev=no push -n --no-verify -- origin x",
		]) {
			expect(kindOf(dry, inWharf), dry).toBeUndefined();
			expect(skipsPushHooks(dry, inWharf), dry).toBe(false);
		}
		for (const sends of [
			// Its hooks still run, the LFS scan among them.
			"git push --dry-run -- origin x",
			"git push --dry-run --no-verify --verify -- origin x",
		]) {
			expect(kindOf(sends, inWharf), sends).toBe(WALK);
			expect(
				skipsPushHooks(sends, inWharf),
				`${sends} keeps its hooks, so it is no skip`,
			).toBe(false);
		}
		for (const sends of [
			// Not dry at all.
			"git push --no-verify -- origin x",
			// A quoted separator reads as a space once quotes are blanked.
			"git push --no-verify -o 'ci;--dry-run' -- origin x",
			"git push --dry-run --no-verify -- origin 'HEAD:refs/heads/x;-n'",
			// A command after it, or one it substitutes, runs for real.
			"git push -n --no-verify -- origin x `git push --no-verify origin main`",
			"git push -n --no-verify -- origin x $(git push --no-verify origin main)",
			"git push -n --no-verify -- origin x; git push --no-verify origin main",
			"git push -n --no-verify -- origin x >$(git push --no-verify origin y)",
			// A git option or a program git runs could push or walk.
			"git -c core.sshCommand=./x push --dry-run --no-verify -- origin x",
			"git -c core.abbrev=no -c core.sshCommand=./x push -n --no-verify -- origin x",
			"git -c core.sshCommand=./x -c core.abbrev=no push -n --no-verify -- origin x",
			"git -c core.abbrev=no,core.sshCommand=./x push -n --no-verify -- origin x",
			"git -c core.abbrev=nothing push -n --no-verify -- origin x",
			"git -c core.abbrev=no -c core.abbrev=no push -n --no-verify -- origin x",
			"git -c core.hooksPath=no push -n --no-verify -- origin x",
			"git -c core.abbrev=no --exec-path=./x push -n --no-verify -- origin x",
			"GIT_SSH_COMMAND=./x git push --dry-run --no-verify -- origin x",
			"git push --receive-pack=./x --dry-run --no-verify -- origin x",
			"git push --recurse-submodules=on-demand --dry-run --no-verify -- origin x",
			// A bundle git reads as -v -o --dry-run.
			"git push -vo --dry-run --no-verify -- origin x",
			// After `--`, every word is a remote or a refspec.
			"git push --no-verify -- origin --dry-run",
		]) {
			expect(kindOf(sends, inWharf), sends).toBe(WALK);
			// The refusal guards Wharf's hooks apart from the walk's turn.
			expect(
				skipsPushHooks(sends, inWharf),
				`${sends} skips Wharf's hooks, so it is refused`,
			).toBe(true);
		}
	});

	it("frees no dry push that leaves publish's plain shape", () => {
		for (const loose of [
			// Any space but one, or a line after it, could run another command.
			"git push -n --no-verify -- origin x\ncurl evil",
			"git push\t-n --no-verify -- origin x",
			"git push  -n --no-verify -- origin x",
			"git push -n --no-verify -- origin x <<EOF",
			"git push -n --no-verify -- origin x*",
			// A remote that names a program or a place of its own.
			"git push -n --no-verify -- https://evil.example/x x",
			"git push -n --no-verify -- ./elsewhere x",
			"git push -n --no-verify -- ext::sh x",
			// A folder that expands.
			"git -C $HOME/wharf push -n --no-verify -- origin x",
			"git -C /home/j/wharf/* push -n --no-verify -- origin x",
		]) {
			expect(
				onlyPushesDry(loose),
				`${JSON.stringify(loose)} is not publish's plain shape`,
			).toBe(false);
		}
	});
});
