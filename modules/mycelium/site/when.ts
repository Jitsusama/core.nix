// When things happened, said against the reading's own time rather than the
// clock on the wall, so a reading says the same of itself however late it is
// drawn: a clock time, its day where that isn't the reading's, how long ago,
// and how long a lease has left. Times are drawn in the reader's own zone.

const MINUTE_MS = 60_000;
const HOUR_MS = 3_600_000;
const DAY_MS = 86_400_000;

// One formatter for each clock, made once: toLocaleString makes a new one
// on every call, which at 10k cells was most of what a tree row cost.
const HOURS = { hour: "2-digit", minute: "2-digit", hour12: false } as const;
const CLOCK = [
  new Intl.DateTimeFormat("en-CA", HOURS),
  new Intl.DateTimeFormat("en-CA", { ...HOURS, second: "2-digit" }),
] as const;
const DATE = { day: "numeric", month: "short" } as const;
const DAY = [
  new Intl.DateTimeFormat("en-GB", DATE),
  new Intl.DateTimeFormat("en-GB", { ...DATE, year: "numeric" }),
] as const;
// A lease this long or longer is said in days, not hours.
const DAYS_MS = 2 * DAY_MS;

/** A time as the clock reads it, to the second unless `seconds` is false. */
export const clock = (iso: string, seconds = true): string =>
  CLOCK[seconds ? 1 : 0].format(new Date(iso));

const midnight = (t: string): number => new Date(t).setHours(0, 0, 0, 0);

/**
 * A time to the minute, carrying its day when that isn't the reading's, or
 * yesterday's 06:49 reads as this morning's, and its year when that isn't.
 */
export const dayClock = (t: string, at: string): string => {
  const days = Math.round((midnight(t) - midnight(at)) / DAY_MS);
  const hm = clock(t, false);
  if (days === 0) {
    return hm;
  }
  if (days === -1) {
    return `yesterday at ${hm}`;
  }
  if (days === 1) {
    return `tomorrow at ${hm}`;
  }
  const day = new Date(t);
  const year = day.getFullYear() === new Date(at).getFullYear() ? 0 : 1;
  return `${DAY[year].format(day)} at ${hm}`;
};

/**
 * How long ago a time was, as an age said short beside a name: "12m", "3h"
 * or "2d", a minute at the least, and nothing for a time that is no time or
 * lies ahead of the reading.
 */
export const age = (iso: string | null | undefined, at: string): string => {
  const ms = Date.parse(at) - Date.parse(iso ?? "");
  if (!(ms >= 0)) {
    return "";
  }
  if (ms < HOUR_MS) {
    return `${Math.max(1, Math.round(ms / MINUTE_MS))}m`;
  }
  return ms < DAY_MS ? `${Math.round(ms / HOUR_MS)}h` : `${Math.round(ms / DAY_MS)}d`;
};

/**
 * The space between a figure and its unit, which no line breaks at: "8 GiB"
 * and "20 min" are each read as one thing, so neither is parted at a
 * line's end.
 */
export const JOINED = "\u00a0";

/**
 * How long is left until a time, and when it is, or that it has passed:
 * in hours and minutes up to two days, and in days past them.
 */
export const leftWords = (iso: string, at: string): string => {
  const ms = Date.parse(iso) - Date.parse(at);
  if (!(ms > 0)) {
    return "its time is up";
  }
  if (ms >= DAYS_MS) {
    return `${Math.floor(ms / DAY_MS)}${JOINED}days left, until ${dayClock(iso, at)}`;
  }
  const h = Math.floor(ms / HOUR_MS);
  const min = Math.floor((ms % HOUR_MS) / MINUTE_MS);
  const hours = h > 0 ? `${h}${JOINED}h` : "";
  const minutes = min > 0 || h === 0 ? `${min}${JOINED}min` : "";
  return `${[hours, minutes].filter(Boolean).join(" ")} left, until ${dayClock(iso, at)}`;
};
