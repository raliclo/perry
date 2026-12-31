import { monitorEventLoopDelay } from "node:perf_hooks";
const h: any = monitorEventLoopDelay(); console.log(typeof h.percentiles.size, h.percentiles.has(-1));
