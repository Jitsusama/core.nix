// One read of the node, asked once over the sites' server and held by
// nothing after: a kind listed whole, or the records a few keys name. A
// watch is kept told for as long as the page is up; what the node only
// folds when it is asked, as it does the day's talk (talked.ts), is read
// this way, so neither the node nor the page holds anything between asks.
//
// Nothing read off the socket is trusted: an answer that isn't the read's
// own is passed over, and a refusal, a feed whose daemon doesn't answer, a
// socket that closes first or no answer in time each end the read with
// why, in words the page can say.

import {
  browserClock,
  browserSocket,
  type Clock,
  feedAddress,
  type Socket,
} from "../../local-sites/kit/feed.ts";
import { type Fields, isObject, isRecord } from "../../local-sites/kit/records.ts";

const HELLO = 1;
const READ = 2;

/** How long a read waits for its answer: a fold of a busy day is well inside it. */
const PATIENCE_MS = 20_000;

/** What a page reads once: a feed's kind whole, or of it only the records `keys` name. */
interface Reading {
  readonly feed: string;
  readonly kind: string;
  readonly keys?: readonly string[];
}

/** How a read reaches its feed. Every part has the browser's default. */
interface Reaching {
  readonly connect?: (url: string) => Socket;
  readonly clock?: Clock;
  readonly page?: string;
}

/** The read's ask: a list of its kind, or a get of its keys. */
function asked(reading: Reading): string {
  return JSON.stringify(
    reading.keys === undefined
      ? { id: READ, ask: "list", kind: reading.kind }
      : { id: READ, ask: "get", keys: reading.keys },
  );
}

/** A line off the feed as the read's own answer, or nothing where it is another's or none. */
function answerIn(data: unknown): Fields | undefined {
  if (typeof data !== "string") {
    return undefined;
  }
  try {
    const line: unknown = JSON.parse(data);
    return isObject(line) && line["id"] === READ ? line : undefined;
  } catch {
    return undefined;
  }
}

/** Why the feed didn't answer the read, as `answer` says it. */
function whyNot(answer: Fields): string {
  const error = answer["error"];
  const said = isObject(error) ? error["message"] : answer["reason"];
  return typeof said === "string" && said !== "" ? said : "the node didn't answer";
}

/**
 * Reads `reading` once: the records the node answers with, or why it gave
 * none. The socket is closed as the read ends, however it ends.
 */
function readOnce(reading: Reading, reaching: Reaching = {}): Promise<readonly Fields[]> {
  const clock = reaching.clock ?? browserClock;
  const connect = reaching.connect ?? browserSocket;
  const socket = connect(feedAddress(reaching.page ?? location.href, reading.feed));
  return new Promise((resolve, reject) => {
    let ended = false;
    const end = (how: () => void): void => {
      if (ended) {
        return;
      }
      ended = true;
      cancel();
      socket.close();
      how();
    };
    const fail = (why: string): void => end(() => reject(new Error(why)));
    const cancel = clock.later(PATIENCE_MS, () => fail("the node took too long to answer"));
    socket.onopen = () => {
      socket.send(JSON.stringify({ id: HELLO, ask: "hello" }));
      socket.send(asked(reading));
    };
    socket.onmessage = (event) => {
      const answer = answerIn(event.data);
      const records = answer?.["records"];
      if (answer === undefined || answer["state"] === "connecting" || answer["state"] === "live") {
        return;
      }
      if (Array.isArray(records)) {
        end(() => resolve(records.filter(isRecord)));
      } else {
        fail(whyNot(answer));
      }
    };
    socket.onclose = () => fail("the sites' server can't be reached");
  });
}

export type { Reaching, Reading };
export { readOnce };
