-- The turns of rowids ?1 to ?2 older than ?3, rolled to one row a day,
-- session, model, kind and quest: their tokens and cost summed, and
-- `rolled` saying how many turns the row stands for. The day is the
-- machine's own, as spend by day reads it, and the row is stamped at
-- its noon, which every clock within twelve hours of UTC reads as that
-- day. A row already rolled for the same day takes the sums in. A cost
-- stays unknown only where every turn's was.
INSERT INTO turns (
	digest, entry_id, session_id, timestamp, kind, model,
	tokens_input, tokens_output, tokens_cache_read, tokens_cache_write,
	tokens_total, cache_write_1h,
	cost_input, cost_output, cost_cache_read, cost_cache_write, cost_total,
	quest, rolled
)
SELECT
	'rolled ' || date(timestamp, 'localtime') || ' ' || session_id || ' '
		|| model || ' ' || kind || ' ' || COALESCE(quest, '-'),
	'', session_id, date(timestamp, 'localtime') || 'T12:00:00.000Z',
	kind, model,
	SUM(tokens_input), SUM(tokens_output), SUM(tokens_cache_read),
	SUM(tokens_cache_write), SUM(tokens_total), SUM(cache_write_1h),
	SUM(cost_input), SUM(cost_output), SUM(cost_cache_read),
	SUM(cost_cache_write), SUM(cost_total),
	quest, COUNT(*)
FROM turns
WHERE rowid >= ?1 AND rowid <= ?2 AND timestamp < ?3 AND rolled IS NULL
GROUP BY date(timestamp, 'localtime'), session_id, model, kind, quest
ON CONFLICT (digest) DO UPDATE SET
	tokens_input = tokens_input + excluded.tokens_input,
	tokens_output = tokens_output + excluded.tokens_output,
	tokens_cache_read = tokens_cache_read + excluded.tokens_cache_read,
	tokens_cache_write = tokens_cache_write + excluded.tokens_cache_write,
	tokens_total = tokens_total + excluded.tokens_total,
	cache_write_1h = cache_write_1h + excluded.cache_write_1h,
	cost_input = COALESCE(cost_input + excluded.cost_input,
		cost_input, excluded.cost_input),
	cost_output = COALESCE(cost_output + excluded.cost_output,
		cost_output, excluded.cost_output),
	cost_cache_read = COALESCE(cost_cache_read + excluded.cost_cache_read,
		cost_cache_read, excluded.cost_cache_read),
	cost_cache_write = COALESCE(cost_cache_write + excluded.cost_cache_write,
		cost_cache_write, excluded.cost_cache_write),
	cost_total = COALESCE(cost_total + excluded.cost_total,
		cost_total, excluded.cost_total),
	rolled = rolled + excluded.rolled;
