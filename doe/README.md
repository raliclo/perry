# Experiment: a server that is idle for seconds (temporary)

One build with a mask (`PERRY_DOE_IDLE_MINOR`) that takes parts of the change out: 1 = record the survival of a minor that saw survivors only, 2 = resize the nursery after an untraced promotion, 4 = keep the cached closures in a full collection, 8 = keep them in a minor.
base 15, note 14, tune 13, both 12, full 8, all 0. `summary.py DIR` prints a downloaded run.
