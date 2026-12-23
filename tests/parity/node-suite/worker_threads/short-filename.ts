// A Worker filename of up to five characters is a string like any other.
import { Worker } from "node:worker_threads";

for (const filename of ["", "a", "w.js", "worker.js"]) {
  try {
    new Worker(filename);
    console.log("created");
  } catch (error: any) {
    console.log(error.name, error.code, error.message);
  }
}
process.exit(0);
