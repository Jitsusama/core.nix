/**
 * The signal of the call a command is being run for.
 *
 * Whatever runs commands for a tool is often built once, long before
 * any call: a review provider holds the exec it was handed at
 * registration. Nothing about one call can reach it by argument, so a
 * command it ran went on to its clock whatever the caller said. The
 * call's signal travels with the call instead, and `spawnExec` stops a
 * command started inside it when it fires.
 *
 * Kept on a global symbol rather than in this module, because the
 * call and the command are often in two packages that each install
 * their own copy of this library, and two copies of a module are two
 * stores that never see each other.
 *
 * A call's context outlives it: a promise it chained and never awaited,
 * or a listener it registered, runs later inside it. Once the call is
 * over its signal firing is no reason to stop their work, so a call
 * that has settled reads as the call it was made inside, if that is
 * still running, or none. The signal itself stays in the first store,
 * as older copies of this module read it there, and a second store
 * marks which call it belongs to and whether that has ended. A signal
 * an older copy set marks no call, so a fired one reads as over too.
 *
 * What a call asked of the person is the call's too, and a call that
 * ends fires no signal: a script ended at its limit left the panel a
 * call of its own had asked standing, with nobody to take its answer.
 * So what asks may be told of its call's end ({@link onCallEnded}).
 *
 * A call that may move to the background carries a note of what its
 * work asks the person (`call-asks.ts`), which what asks finds the
 * same way ({@link callAsks}).
 */

import { AsyncLocalStorage } from "node:async_hooks";
import type { CallAsks } from "./call-asks.ts";

/** Where every copy of this module finds the one store. */
const STORE_KEY = Symbol.for("agentic-harness.core/exec/call-signal");

/** Where every copy of this module finds which call it is in. */
const CALL_KEY = Symbol.for("agentic-harness.core/exec/call-signal/call");

/** One call made through `withCallSignal`, and whether it has settled. */
interface Call {
	readonly signal: AbortSignal | undefined;
	/** The call this one was made inside, whose signal stands once this one ends. */
	readonly outer: Call | undefined;
	ended: boolean;
	/** What is told once it ends; none on a call an older copy made. */
	told?: Set<() => void>;
	/** The note of what its work asks the person, where it may move. */
	readonly asks?: CallAsks;
}

/** Where every copy of this module keeps its two stores. */
interface Holder {
	[STORE_KEY]?: AsyncLocalStorage<AbortSignal | undefined>;
	[CALL_KEY]?: AsyncLocalStorage<Call>;
}

/** The process's one holder, shared by every copy of this module. */
const holder = globalThis as Holder;

/** The store, made by whichever copy of this module asked first. */
function store(): AsyncLocalStorage<AbortSignal | undefined> {
	holder[STORE_KEY] ??= new AsyncLocalStorage();
	return holder[STORE_KEY];
}

/** The calls' store, made by whichever copy of this module asked first. */
function calls(): AsyncLocalStorage<Call> {
	holder[CALL_KEY] ??= new AsyncLocalStorage();
	return holder[CALL_KEY];
}

/** Whether a value is a promise, or anything else awaited as one. */
function isThenable(value: unknown): value is PromiseLike<unknown> {
	return (
		(typeof value === "object" || typeof value === "function") &&
		value !== null &&
		"then" in value &&
		typeof value.then === "function"
	);
}

/**
 * Run `fn` with `signal` as the signal of every command it starts, and
 * of every command started by anything it awaits. A call that may
 * move to the background gives `asks`, the note each approval its
 * work asks the person is kept on while it stands.
 */
export function withCallSignal<T>(
	signal: AbortSignal | undefined,
	fn: () => T,
	asks?: CallAsks,
): T {
	const call: Call = {
		signal,
		outer: calls().getStore(),
		ended: false,
		...(asks ? { asks } : {}),
	};
	const end = (): void => {
		call.ended = true;
		for (const told of call.told ?? []) told();
		call.told = undefined;
	};
	let result: T;
	try {
		result = calls().run(call, () => store().run(signal, fn));
	} catch (error) {
		end();
		throw error;
	}
	if (result instanceof Promise) {
		// The caller gets the promise that ends the call, rather than the
		// call's own being handled here, so a rejection it drops is still
		// reported as unhandled.
		const ending: Promise<unknown> = result.then(
			(value: unknown) => {
				end();
				return value;
			},
			(error: unknown) => {
				end();
				throw error;
			},
		);
		// The same promise type, settling as the call's own does.
		return ending as T;
	}
	if (isThenable(result)) result.then(end, end);
	else end();
	return result;
}

/**
 * Tell `told` once the call this code is running for has ended,
 * however it ends: the innermost call still running, as its signal is
 * read. Answers what stops the telling, or nothing where no call is
 * running, or the one running was made by an older copy of this
 * module, which tells nobody.
 */
export function onCallEnded(told: () => void): (() => void) | undefined {
	let call = calls().getStore();
	while (call?.ended) call = call.outer;
	if (!call) return undefined;
	const live = call;
	live.told ??= new Set();
	live.told.add(told);
	return () => void live.told?.delete(told);
}

/**
 * The note of the call this code is running for, where that call
 * may move to the background: the innermost call still running that
 * carries one. A call's context outlives it, and what asks inside it
 * once its work is over is no ask of that work. Nor is what asks in
 * work a call let go of, run with no signal and no note of its own:
 * a stop of the call never reaches it, so a panel there is no wait
 * of the call's job, and stopping the job would not take it down.
 */
export function callAsks(): CallAsks | undefined {
	let call = calls().getStore();
	while (call && (call.ended || call.asks === undefined)) {
		if (!call.ended && call.signal === undefined) return undefined;
		call = call.outer;
	}
	return call?.asks;
}

/**
 * The signal of the call this code is running for, if it has one: the
 * innermost call still running, once the one it ran inside has settled.
 */
export function callSignal(): AbortSignal | undefined {
	const signal = store().getStore();
	let call = calls().getStore();
	// An older copy may have set a signal inside this call without
	// marking a call of its own, so it can't say whether its call ended:
	// one still live stands, and a fired one is read as its call's end,
	// since what an older copy left in a session's context outlives a
	// reload onto this one and stopped every command until a restart.
	// The cost: an older copy's call still running loses Escape for the
	// commands begun after it fires, taken since no package but this one
	// wraps calls and its older copies leave once a session reloads.
	if (call?.signal !== signal && !signal?.aborted) return signal;
	while (call?.ended) call = call.outer;
	return call?.signal;
}
