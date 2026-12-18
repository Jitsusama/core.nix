# The Sealed Runs

## pre

| Step | What | Model after | Notice shown |
|---|---|---|---|
| 1.-1 | start 1 of the pi | openai/gpt-6.3-astra at high |  |
| 1.0 | ask `build-1`, 24.9 s |  |  |
| 1.1 | ask `build-2`, 25.0 s |  |  |
| 1.2 | ask `build-3`, 27.6 s |  |  |
| 1.3 | compaction, ok True |  |  |
| 1.4 | state read | openai/gpt-6.3-astra at high |  |
| 1.5 | set by hand to anthropic/claude-fable-5-2, ok True |  |  |
| 1.6 | ask `after-move`, 92.8 s |  |  |
| 1.7 | state read | anthropic/claude-fable-5-2 at high |  |
| 1.8 | state at the end | anthropic/claude-fable-5-2 at high |  |

The session's log, whole, less every answer:

- model_change to openai/gpt-6.3-astra
- thinking_level_change to high
- answers: 20 by openai/gpt-6.3-astra
- compaction 49de331b: written by `pi`, kept null, 4725 characters, a kind line left in it: False; asked: conversation declined (the openai-responses API is not supported)
- model_change to anthropic/claude-fable-5-2
- answers: 3 by anthropic/claude-fable-5-2

| Model | Calls | Failed | Cost |
|---|---|---|---|
| openai/gpt-6.3-astra | 20 | 0 | $0.68 |
| anthropic/claude-fable-5-2 | 3 | 0 | $0.92 |

## full

| Step | What | Model after | Notice shown |
|---|---|---|---|
| 1.-1 | start 1 of the pi | openai/gpt-6.3-astra at high |  |
| 1.0 | ask `build-1`, 56.4 s |  |  |
| 1.1 | ask `build-2`, 35.1 s |  |  |
| 1.2 | ask `build-3`, 50.5 s |  |  |
| 1.3 | compaction, ok True |  |  |
| 1.4 | state read | anthropic/claude-fable-5-2 at high | This session was started for role/find and its work has turned to building, so it now runs on anthropic/claude-fable-5-2 at high, which role/build runs on here. It is moved once, and stays there. |
| 1.5 | the pi ended |  |  |
| 1.6 | state at the end | anthropic/claude-fable-5-2 at high | This session was started for role/find and its work has turned to building, so it now runs on anthropic/claude-fable-5-2 at high, which role/build runs on here. It is moved once, and stays there. |
| 2.-1 | start 2 of the pi | anthropic/claude-fable-5-2 at high |  |
| 2.0 | state read | anthropic/claude-fable-5-2 at high |  |
| 2.1 | the pi ended |  |  |
| 2.2 | state at the end | anthropic/claude-fable-5-2 at high |  |
| 3.-1 | start 3 of the pi | anthropic/claude-fable-5-2 at high |  |
| 3.0 | state read | anthropic/claude-fable-5-2 at high |  |
| 3.1 | ask `after-move`, 102.4 s |  |  |
| 3.2 | state read | anthropic/claude-fable-5-2 at high |  |
| 3.3 | the pi ended |  |  |
| 3.4 | state at the end | anthropic/claude-fable-5-2 at high |  |
| 4.-1 | start 4 of the pi | anthropic/claude-fable-5-2 at high |  |
| 4.0 | state read | anthropic/claude-fable-5-2 at high |  |
| 4.1 | ask `after-bring-back`, 33.5 s |  |  |
| 4.2 | compaction, ok True |  |  |
| 4.3 | state read | anthropic/claude-fable-5-2 at high |  |
| 4.4 | the pi ended |  |  |
| 4.5 | state at the end | anthropic/claude-fable-5-2 at high |  |

The session's log, whole, less every answer:

- model_change to role/find
- thinking_level_change to high
- model_change to openai/gpt-6.3-astra
- `started-on-role` {"role": "find", "model": "openai/gpt-6.3-astra:high", "rank": 0, "passed": []}
- answers: 21 by openai/gpt-6.3-astra
- compaction 4b616bfe: written by `pi`, kept {"kind": "build"}, 5185 characters, a kind line left in it: False; asked: conversation declined (the openai-responses API is not supported)
- model_change to anthropic/claude-fable-5-2
- `moved-on-drift` {"from": "find", "to": "build", "kind": "build", "model": "anthropic/claude-fable-5-2", "effort": "high", "compaction": "4b616bfe"}
- model_change to anthropic/claude-fable-5-2
- model_change to anthropic/claude-fable-5-2
- answers: 5 by anthropic/claude-fable-5-2
- model_change to anthropic/claude-fable-5-2
- answers: 3 by anthropic/claude-fable-5-2
- compaction 7fc58e60: written by `conversation`, kept null, 14871 characters, a kind line left in it: False; asked: 

| Model | Calls | Failed | Cost |
|---|---|---|---|
| openai/gpt-6.3-astra | 21 | 0 | $0.87 |
| anthropic/claude-fable-5-2 | 8 | 0 | $1.26 |

## full-2

| Step | What | Model after | Notice shown |
|---|---|---|---|
| 1.-1 | start 1 of the pi | openai/gpt-6.3-astra at high |  |
| 1.0 | ask `build-1`, 25.1 s |  |  |
| 1.1 | ask `build-2`, 40.5 s |  |  |
| 1.2 | ask `build-3`, 32.7 s |  |  |
| 1.3 | compaction, ok True |  |  |
| 1.4 | state read | anthropic/claude-fable-5-2 at high | This session was started for role/find and its work has turned to building, so it now runs on anthropic/claude-fable-5-2 at high, which role/build runs on here. It is moved once, and stays there. |
| 1.5 | the pi ended |  |  |
| 1.6 | state at the end | anthropic/claude-fable-5-2 at high | This session was started for role/find and its work has turned to building, so it now runs on anthropic/claude-fable-5-2 at high, which role/build runs on here. It is moved once, and stays there. |
| 2.-1 | start 2 of the pi | anthropic/claude-fable-5-2 at high |  |
| 2.0 | state read | anthropic/claude-fable-5-2 at high |  |
| 2.1 | the pi ended |  |  |
| 2.2 | state at the end | anthropic/claude-fable-5-2 at high |  |
| 3.-1 | start 3 of the pi | anthropic/claude-fable-5-2 at high |  |
| 3.0 | state read | anthropic/claude-fable-5-2 at high |  |
| 3.1 | ask `after-move`, 90.1 s |  |  |
| 3.2 | state read | anthropic/claude-fable-5-2 at high |  |
| 3.3 | the pi ended |  |  |
| 3.4 | state at the end | anthropic/claude-fable-5-2 at high |  |
| 4.-1 | start 4 of the pi | anthropic/claude-fable-5-2 at high |  |
| 4.0 | state read | anthropic/claude-fable-5-2 at high |  |
| 4.1 | ask `after-bring-back`, 28.9 s |  |  |
| 4.2 | compaction, ok True |  |  |
| 4.3 | state read | anthropic/claude-fable-5-2 at high |  |
| 4.4 | the pi ended |  |  |
| 4.5 | state at the end | anthropic/claude-fable-5-2 at high |  |

The session's log, whole, less every answer:

- model_change to role/find
- thinking_level_change to high
- model_change to openai/gpt-6.3-astra
- `started-on-role` {"role": "find", "model": "openai/gpt-6.3-astra:high", "rank": 0, "passed": []}
- answers: 20 by openai/gpt-6.3-astra
- compaction 469b4f51: written by `pi`, kept {"kind": "build"}, 3702 characters, a kind line left in it: False; asked: conversation declined (the openai-responses API is not supported)
- model_change to anthropic/claude-fable-5-2
- `moved-on-drift` {"from": "find", "to": "build", "kind": "build", "model": "anthropic/claude-fable-5-2", "effort": "high", "compaction": "469b4f51"}
- model_change to anthropic/claude-fable-5-2
- model_change to anthropic/claude-fable-5-2
- answers: 4 by anthropic/claude-fable-5-2
- model_change to anthropic/claude-fable-5-2
- answers: 4 by anthropic/claude-fable-5-2
- compaction a2b53128: written by `conversation`, kept null, 14319 characters, a kind line left in it: False; asked: 

| Model | Calls | Failed | Cost |
|---|---|---|---|
| openai/gpt-6.3-astra | 20 | 0 | $0.74 |
| anthropic/claude-fable-5-2 | 8 | 0 | $1.04 |

## off

| Step | What | Model after | Notice shown |
|---|---|---|---|
| 1.-1 | start 1 of the pi | openai/gpt-6.3-astra at high |  |
| 1.0 | ask `build-1`, 37.3 s |  |  |
| 1.1 | ask `build-2`, 35.9 s |  |  |
| 1.2 | ask `build-3`, 33.5 s |  |  |
| 1.3 | compaction, ok True |  |  |
| 1.4 | state read | openai/gpt-6.3-astra at high |  |
| 1.5 | the pi ended |  |  |
| 1.6 | state at the end | openai/gpt-6.3-astra at high |  |
| 2.-1 | start 2 of the pi | openai/gpt-6.3-astra at high |  |
| 2.0 | state read | openai/gpt-6.3-astra at high |  |
| 2.1 | the pi ended |  |  |
| 2.2 | state at the end | openai/gpt-6.3-astra at high |  |
| 3.-1 | start 3 of the pi | openai/gpt-6.3-astra at high |  |
| 3.0 | state read | openai/gpt-6.3-astra at high |  |
| 3.1 | ask `after-move`, 45.1 s |  |  |
| 3.2 | state read | openai/gpt-6.3-astra at high |  |
| 3.3 | the pi ended |  |  |
| 3.4 | state at the end | openai/gpt-6.3-astra at high |  |
| 4.-1 | start 4 of the pi | openai/gpt-6.3-astra at high |  |
| 4.0 | state read | openai/gpt-6.3-astra at high |  |
| 4.1 | ask `after-bring-back`, 16.8 s |  |  |
| 4.2 | compaction, ok True |  |  |
| 4.3 | state read | openai/gpt-6.3-astra at high |  |
| 4.4 | the pi ended |  |  |
| 4.5 | state at the end | openai/gpt-6.3-astra at high |  |

The session's log, whole, less every answer:

- model_change to role/find
- thinking_level_change to high
- model_change to openai/gpt-6.3-astra
- `started-on-role` {"role": "find", "model": "openai/gpt-6.3-astra:high", "rank": 0, "passed": []}
- answers: 28 by openai/gpt-6.3-astra
- compaction 156e1452: written by `pi`, kept null, 5937 characters, a kind line left in it: False; asked: conversation declined (the openai-responses API is not supported)
- model_change to openai/gpt-6.3-astra
- model_change to openai/gpt-6.3-astra
- answers: 8 by openai/gpt-6.3-astra
- model_change to openai/gpt-6.3-astra
- answers: 5 by openai/gpt-6.3-astra
- compaction 449db5f5: written by `pi`, kept null, 8917 characters, a kind line left in it: False; asked: conversation declined (the openai-responses API is not supported)

| Model | Calls | Failed | Cost |
|---|---|---|---|
| openai/gpt-6.3-astra | 41 | 0 | $1.79 |

