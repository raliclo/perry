- **The methods of a web stream's source, sink and transformer get that object as
  `this`.** They got `globalThis`, so a class instance that keeps state in a field
  could not be used, and ended the program when a method wrote one.
