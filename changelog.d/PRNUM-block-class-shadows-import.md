### Fixed

- A class declared in a block, function or `switch` with the name of an imported `node:` class is its own class: `new Name()` builds it inside that scope and the imported class outside (#17725).
