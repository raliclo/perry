Fixed generic async functions called with a type argument, such as `run<number>(5)`: the variable they return could be taken for `undefined` by the caller.
