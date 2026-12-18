/**
 * Pieces of work done several at a time, each ended by the test: how
 * many go together, which wait, the order their answers are handed
 * on, and what a throw leaves.
 */

import { describe, expect, it } from "vitest";
import {
	aloneOrBeside,
	inTurnByName,
	oneAfterAnother,
	type Piece,
	severalAtOnce,
} from "../../../../lib/internal/carry/several-at-once.ts";

/** A piece's work, ended by whoever holds it. */
interface Held {
	readonly piece: Piece<string>;
	readonly end: (answer: string) => void;
	readonly fail: (error: Error) => void;
}

/** How a piece is shaped; one left bare goes with any. */
interface Shape {
	readonly together?: boolean;
	/** How many of those that name a number go at once. */
	readonly atMost?: number;
}

/** Resolves once everything the last end set off has run. */
function settled(): Promise<void> {
	return new Promise((resolve) => setImmediate(resolve));
}

/**
 * Pieces shaped as `shapes` say, done at most `most` together: which
 * began, in the order they did, what was heard, and how it all ended.
 * The answer of the piece `deafAt` names throws as it is heard.
 */
function doing(shapes: readonly Shape[], most: number, deafAt?: number) {
	const began: number[] = [];
	const heard: string[] = [];
	const held = shapes.map((shape, index): Held => {
		let end: (answer: string) => void = () => {};
		let fail: (error: Error) => void = () => {};
		const ended = new Promise<string>((resolve, reject) => {
			end = resolve;
			fail = reject;
		});
		return {
			piece: {
				together: shape.together ?? true,
				atMost: shape.atMost,
				work: () => {
					began.push(index);
					return ended;
				},
			},
			end: (answer) => end(answer),
			fail: (error) => fail(error),
		};
	});
	const done = severalAtOnce(
		held.map((one) => one.piece),
		most,
		(answer, index) => {
			if (index === deafAt) throw new Error(`no line for ${index}`);
			heard.push(`${index} ${answer}`);
		},
	);
	const at = (index: number): Held => {
		const one = held[index];
		if (one === undefined) throw new Error(`no piece ${index}`);
		return one;
	};
	return {
		began,
		heard,
		done,
		end: async (index: number, answer = "ok") => {
			at(index).end(answer);
			await settled();
		},
		fail: async (index: number, why: string) => {
			at(index).fail(new Error(why));
			await settled();
		},
	};
}

describe("pieces of work done several at a time", () => {
	it("starts no more than the most together, and the next as one ends", async () => {
		const work = doing([{}, {}, {}, {}], 2);
		await settled();
		expect(work.began, "begun at first").toEqual([0, 1]);

		await work.end(1);
		expect(work.began, "begun once one ended").toEqual([0, 1, 2]);

		await work.end(0);
		await work.end(2);
		await work.end(3);
		await work.done;
		expect(work.began).toEqual([0, 1, 2, 3]);
	});

	it("starts no more of those held to fewer than they name, and those after that name none", async () => {
		const few = { atMost: 2 };
		const work = doing([few, few, few, {}, few, {}], 5);
		await settled();
		expect(work.began, "begun at first").toEqual([0, 1, 3, 5]);

		await work.end(3);
		expect(work.began, "begun once one that names none ended").toEqual([
			0, 1, 3, 5,
		]);

		await work.end(0);
		expect(work.began, "begun once one held to fewer ended").toEqual([
			0, 1, 3, 5, 2,
		]);

		for (const index of [1, 2, 5]) await work.end(index);
		await work.end(4);
		await work.done;
		expect(work.heard.map((line) => line.split(" ")[0])).toEqual([
			"0",
			"1",
			"2",
			"3",
			"4",
			"5",
		]);
	});

	it("starts none past one that goes alone, though a piece held to fewer waits before it", async () => {
		const few = { atMost: 1 };
		const work = doing([few, few, { together: false }, {}], 4);
		await settled();
		expect(work.began, "begun at first").toEqual([0]);

		await work.end(0);
		await work.end(1);
		expect(work.began, "begun once those before it ended").toEqual([0, 1, 2]);

		await work.end(2);
		await work.end(3);
		await work.done;
		expect(work.began).toEqual([0, 1, 2, 3]);
	});

	it("hands each answer on in the order given, once every one before it answered", async () => {
		const work = doing([{}, {}, {}], 3);
		await work.end(2, "last");
		await work.end(1, "middle");
		expect(work.heard, "heard before the first answered").toEqual([]);

		await work.end(0, "first");
		await work.done;

		expect(work.heard).toEqual(["0 first", "1 middle", "2 last"]);
	});

	it("starts a piece that goes alone only once all before it ended, and none after it until it has", async () => {
		const work = doing([{}, {}, { together: false }, {}, {}], 4);
		await settled();
		expect(work.began, "begun at first").toEqual([0, 1]);

		await work.end(0);
		expect(work.began, "begun with one before it going").toEqual([0, 1]);

		await work.end(1);
		expect(work.began, "begun once all before it ended").toEqual([0, 1, 2]);

		await work.end(2);
		expect(work.began, "begun once it ended").toEqual([0, 1, 2, 3, 4]);
		await work.end(3);
		await work.end(4);
		await work.done;
	});

	it("does pieces that all go alone one after another, in the order given", async () => {
		const alone = { together: false };
		const work = doing([alone, alone, alone], 8);
		await settled();
		expect(work.began, "begun at first").toEqual([0]);

		await work.end(0);
		expect(work.began, "begun once the first ended").toEqual([0, 1]);
		await work.end(1);
		await work.end(2);
		await work.done;

		expect(work.heard).toEqual(["0 ok", "1 ok", "2 ok"]);
	});

	it("still hands on the answers given before one that threw, and none from it on", async () => {
		const work = doing([{}, {}, {}], 3);
		const done = work.done.catch(String);

		await work.fail(1, "the disk is full");
		await work.end(2, "last");
		await work.end(0, "first");

		expect(await done).toBe("Error: the disk is full");
		expect(work.heard).toEqual(["0 first"]);
	});

	it("hands on nothing more once hearing an answer threw, and throws what that threw", async () => {
		const work = doing([{}, {}, {}], 3, 0);
		const done = work.done.catch(String);

		await work.end(1, "middle");
		await work.end(0, "first");
		await work.end(2, "last");

		expect(await done).toBe("Error: no line for 0");
		expect(work.heard).toEqual([]);
	});

	it("starts none after one that threw, waits for those going, and throws what it threw", async () => {
		const work = doing([{}, {}, {}], 2);
		let ended = "going";
		const done = work.done.then(
			() => {
				ended = "answered";
			},
			(error: unknown) => {
				ended = `threw ${String(error)}`;
			},
		);

		await work.fail(0, "the disk is full");
		expect(ended, "with one still going").toBe("going");
		expect(work.began, "begun after the throw").toEqual([0, 1]);

		await work.end(1);
		await done;
		expect(ended).toBe("threw Error: the disk is full");
		expect(work.heard, "heard").toEqual([]);
	});

	it("answers at once where there is nothing to do", async () => {
		const work = doing([], 8);

		await work.done;

		expect(work.began).toEqual([]);
	});
});

describe("work done one after another", () => {
	it("starts each once the one asked before it ended, however that ended", async () => {
		const inTurn = oneAfterAnother();
		const went: string[] = [];
		let fail: (error: Error) => void = () => {};
		const first = inTurn(
			() =>
				new Promise<string>((_resolve, reject) => {
					went.push("first began");
					fail = reject;
				}),
		);
		const second = inTurn(async () => {
			went.push("second began");
			return "second";
		});
		await settled();
		expect(went, "begun with the first going").toEqual(["first began"]);

		fail(new Error("the first failed"));

		await expect(first).rejects.toThrow("the first failed");
		await expect(second).resolves.toBe("second");
		expect(went).toEqual(["first began", "second began"]);
	});
});

/**
 * Work asked of one gate, alone or beside, each piece ended by the
 * test: which began, in the order they did.
 */
function gated() {
	const gate = aloneOrBeside();
	const began: string[] = [];
	const ends = new Map<string, () => void>();
	const fails = new Map<string, () => void>();
	const ask = (how: "alone" | "beside", name: string) =>
		gate[how](
			() =>
				new Promise<string>((resolve, reject) => {
					began.push(name);
					ends.set(name, () => resolve(name));
					fails.set(name, () => reject(new Error(`${name} threw`)));
				}),
		);
	const end = async (name: string) => {
		ends.get(name)?.();
		await settled();
	};
	const fail = async (name: string) => {
		fails.get(name)?.();
		await settled();
	};
	return { began, ask, end, fail };
}

describe("work done alone or beside", () => {
	it("does work asked beside while other such work goes", async () => {
		const { began, ask, end } = gated();
		const both = [ask("beside", "a"), ask("beside", "b")];
		await settled();
		expect(began).toEqual(["a", "b"]);
		await end("b");
		await end("a");
		expect(await Promise.all(both)).toEqual(["a", "b"]);
	});

	it("does work asked alone once all that goes has ended, one at a time", async () => {
		const { began, ask, end } = gated();
		const all = [
			ask("beside", "a"),
			ask("beside", "b"),
			ask("alone", "c"),
			ask("alone", "d"),
		];
		await settled();
		await end("a");
		expect(began, "with one beside still going").toEqual(["a", "b"]);
		await end("b");
		expect(began, "the first asked alone, alone").toEqual(["a", "b", "c"]);
		await end("c");
		expect(began).toEqual(["a", "b", "c", "d"]);
		await end("d");
		expect(await Promise.all(all)).toEqual(["a", "b", "c", "d"]);
	});

	it("holds work asked beside until every one asked alone before it has ended", async () => {
		const { began, ask, end } = gated();
		void ask("alone", "cut one");
		void ask("alone", "cut two");
		void ask("beside", "settle one");
		await settled();
		expect(began).toEqual(["cut one"]);
		await end("cut one");
		// Asked after the first ended and before the second: it still waits.
		void ask("beside", "settle two");
		await settled();
		expect(began).toEqual(["cut one", "cut two"]);
		await end("cut two");
		expect(began, "both beside, once no cut goes or waits").toEqual([
			"cut one",
			"cut two",
			"settle one",
			"settle two",
		]);
	});

	it("starts nothing asked later ahead of work that waits alone", async () => {
		const { began, ask, end } = gated();
		void ask("beside", "a");
		void ask("alone", "b");
		void ask("beside", "c");
		await settled();
		expect(began, "the one asked beside last waits its turn").toEqual(["a"]);
		await end("a");
		await end("b");
		expect(began).toEqual(["a", "b", "c"]);
	});

	it("goes on once work throws, which answers as it would by itself", async () => {
		const { began, ask, end, fail } = gated();
		const first = expect(ask("alone", "a")).rejects.toThrow("a threw");
		const second = expect(ask("beside", "b")).rejects.toThrow("b threw");
		await settled();
		await fail("a");
		await first;
		expect(began).toEqual(["a", "b"]);
		await fail("b");
		await second;
		const third = ask("alone", "c");
		await settled();
		expect(began, "the gate is free again").toEqual(["a", "b", "c"]);
		await end("c");
		expect(await third).toBe("c");
	});
});

describe("work done in turn by name", () => {
	it("starts work under one name once the one asked before it under that name ended, and work under another at once", async () => {
		const inTurn = inTurnByName();
		const went: string[] = [];
		let end: () => void = () => {};
		const first = inTurn(
			"main",
			() =>
				new Promise<void>((resolve) => {
					went.push("first");
					end = resolve;
				}),
		);
		const second = inTurn("main", async () => {
			went.push("second");
		});
		const other = inTurn("topic", async () => {
			went.push("other");
		});
		await settled();
		expect(went, "begun with the first going").toEqual(["first", "other"]);

		end();
		await Promise.all([first, second, other]);

		expect(went).toEqual(["first", "other", "second"]);
	});
});
