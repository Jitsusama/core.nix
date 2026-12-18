/**
 * Pieces of work done several at a time where they may be, and one
 * after another, in the order given, where they may not.
 *
 * An arrival brings a session's trees so. One made in a worker
 * machine's shared trees is a repository of its own, so eight are made
 * together, where one after another each waited out every tree before
 * it. So are those cut as worktrees of one checkout, each cut alone
 * and then given its commits and its files beside the others
 * (cut-beside.ts). Any other tree may be cloned from, or fetched
 * into, a repository that another of the session's trees shares, so
 * it goes alone, as it always did.
 */

/** One piece of work, and how it may go beside the others. */
export interface Piece<T> {
	/**
	 * Whether it may go while others do. One that may not starts only
	 * once every piece before it has ended, and no piece after it
	 * starts until it has.
	 */
	readonly together: boolean;
	readonly work: () => Promise<T>;
}

/**
 * Does each of `pieces`, at most `most` together, and hands `heard`
 * each one's answer in the order the pieces were given, as soon as
 * every piece before it has answered. Where a piece throws, those
 * given before it are still heard and none from it on; where `heard`
 * throws, it hears no more. Either way none is started after, those
 * going are waited for, and the first throw goes on.
 */
export function severalAtOnce<T>(
	pieces: readonly Piece<T>[],
	most: number,
	heard: (answer: T, index: number) => void,
): Promise<void> {
	const answers: ({ readonly answer: T } | undefined)[] = [];
	const waiting = [...pieces.entries()];
	let going = 0;
	let alone = false;
	let told = 0;
	let deaf = false;
	let thrown: { readonly error: unknown } | undefined;
	const tell = (): void => {
		while (!deaf) {
			const got = answers[told];
			if (got === undefined) return;
			told += 1;
			try {
				heard(got.answer, told - 1);
			} catch (error) {
				deaf = true;
				throw error;
			}
		}
	};
	return new Promise((resolve, reject) => {
		const go = async (index: number, piece: Piece<T>): Promise<void> => {
			going += 1;
			alone = !piece.together;
			try {
				answers[index] = { answer: await piece.work() };
				tell();
			} catch (error) {
				thrown ??= { error };
			}
			going -= 1;
			alone = false;
			start();
		};
		const start = (): void => {
			if (thrown !== undefined) waiting.length = 0;
			while (!alone && going < most) {
				const [next] = waiting;
				if (next === undefined) break;
				const [index, piece] = next;
				if (!piece.together && going > 0) break;
				waiting.shift();
				void go(index, piece);
			}
			if (going > 0) return;
			if (thrown === undefined) resolve();
			else reject(thrown.error);
		};
		start();
	});
}

/**
 * A way to do pieces of work one after another, however many ask at
 * once: each starts once the one asked before it has ended, however
 * that ended, and answers as it would alone.
 */
export function oneAfterAnother(): <T>(work: () => Promise<T>) => Promise<T> {
	let last: Promise<unknown> = Promise.resolve();
	return (work) => {
		const mine = last.then(work, work);
		last = mine;
		return mine;
	};
}

/** Work done alone, or beside other work asked to go so. */
export interface AloneOrBeside {
	/**
	 * Does `work` once nothing asked here goes, and holds back all
	 * asked after it until it has ended.
	 */
	alone<T>(work: () => Promise<T>): Promise<T>;
	/**
	 * Does `work` while other work asked beside goes, once all asked
	 * alone before it has ended.
	 */
	beside<T>(work: () => Promise<T>): Promise<T>;
}

/**
 * A way to do some work alone and the rest beside one another, each
 * piece starting in the order it was asked: one asked alone waits out
 * all that goes, and one asked beside waits out every one asked alone
 * before it, so nothing asked later ever starts ahead of it. Each
 * answers as it would by itself, however it ends.
 */
export function aloneOrBeside(): AloneOrBeside {
	const waiting: { readonly alone: boolean; readonly start: () => void }[] = [];
	let going = 0;
	let alone = false;
	const startNext = (): void => {
		for (;;) {
			const [first] = waiting;
			if (first === undefined || alone) return;
			if (first.alone && going > 0) return;
			waiting.shift();
			going += 1;
			alone = first.alone;
			first.start();
		}
	};
	const asked =
		(asAlone: boolean) =>
		async <T>(work: () => Promise<T>): Promise<T> => {
			await new Promise<void>((start) => {
				waiting.push({ alone: asAlone, start });
				startNext();
			});
			try {
				return await work();
			} finally {
				going -= 1;
				alone = false;
				startNext();
			}
		};
	return { alone: asked(true), beside: asked(false) };
}

/** Does `work` in its turn among the work asked under `name`. */
export type InTurn = <T>(name: string, work: () => Promise<T>) => Promise<T>;

/**
 * A way to do the pieces of work asked under one name one after
 * another ({@link oneAfterAnother}), while work under another name
 * waits for none of them.
 */
export function inTurnByName(): InTurn {
	const turns = new Map<string, ReturnType<typeof oneAfterAnother>>();
	return (name, work) => {
		const turn = turns.get(name) ?? oneAfterAnother();
		turns.set(name, turn);
		return turn(work);
	};
}
