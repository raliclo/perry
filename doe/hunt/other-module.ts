// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
import { D, change } from "./other-module-dep.ts";
const l: any[] = [new D(1), new D(2)]; const read = () => { for (const o of l) show(o.DB, o.$u); };
read(); change(3); read();
