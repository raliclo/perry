import { z } from "zod";
const S = z.object({ name: z.string().min(1), age: z.number().int() });
const r = S.safeParse({ name: "a", age: 3 });
console.log(JSON.stringify(r));
