// The guards the disk's page reads a record's sizes and lists through: a
// record is untyped JSON from another program, so each answers the field
// when it is what it should be and nothing when it isn't.

import type { Fields } from "../../local-sites/kit/records.ts";
import { isObject, number } from "../../local-sites/kit/records.ts";

/** A count of bytes, paths or hours: a whole amount, never under nothing. */
function count(fields: Fields, field: string): number | undefined {
  const value = number(fields, field);
  return value === undefined || value < 0 ? undefined : value;
}

/** The objects in the list `fields` holds as `field`, or none where it's no list. */
function listed(fields: Fields, field: string): readonly Fields[] {
  const value = fields[field];
  return Array.isArray(value) ? value.filter(isObject) : [];
}

export { count, listed };
