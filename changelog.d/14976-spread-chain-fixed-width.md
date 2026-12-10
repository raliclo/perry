- **A spread reducer no longer slows down step by step (#14976).**
  `state = { ...state, [k]: v, count: state.count + 1 }` copied `state` onto
  a layout whose inline bound was the source's bound plus the literal's later
  keys. Those keys repeat keys `state` already has, so the room was never used,
  and the bound grew by the number of later keys at every step: each copy was
  wider than the one before, so the loop took quadratic time and minted a new
  layout per step. 32,000 steps took about 2 s, against 5 ms on Node, and the
  #14976 benchmark's `spread_reduce` phase took 393 s. The copy now reserves
  room for the source's keys plus the later keys, and a chain keeps one width.
  The same loop takes 3 ms, and the benchmark phase takes about 45 ms (Node:
  about 53 ms).
