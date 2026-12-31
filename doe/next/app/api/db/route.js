// The echo route plus one SELECT 1, over a pool of ten connections.
import pg from "pg";
export const dynamic = "force-dynamic";
const pool = new pg.Pool({ max: 10 });
export async function GET(req) {
  const r = await pool.query("SELECT 1 AS one");
  return Response.json({ q: req.nextUrl.searchParams.get("q"), list: [1, 2, 3], one: r.rows[0].one }, { headers: { "set-cookie": "a=1; Path=/" } });
}
