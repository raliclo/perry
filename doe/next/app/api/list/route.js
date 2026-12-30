import { rows } from "../../../rows.js";
export const dynamic = "force-dynamic";
// GET /api/list?cs=a|z&n=BYTES: a JSON list of about that size, ASCII or Chinese.
export async function GET(req) { const p = req.nextUrl.searchParams; return Response.json(rows(p.get("cs"), +p.get("n"))); }
