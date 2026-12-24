export const dynamic = "force-dynamic";
export async function GET(req) { return Response.json({ q: req.nextUrl.searchParams.get("q"), list: [1, 2, 3] }, { headers: { "set-cookie": "a=1; Path=/" } }); }
export async function POST(req) { try { const b = await req.json(); return Response.json({ got: b }); } catch { return Response.json({ error: "bad json" }, { status: 400 }); } }
