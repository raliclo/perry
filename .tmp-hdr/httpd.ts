// Seven headers with setHeader, then end: the response most frameworks send.
import { createServer } from "node:http";
const body = JSON.stringify({ list: Array.from({ length: 40 }, (_, i) => ({ id: i, name: "item " + i })) });
createServer((req, res) => {
  res.statusCode = 200;
  res.setHeader("Content-Type", "application/json; charset=utf-8");
  res.setHeader("Cache-Control", "no-store");
  res.setHeader("X-Frame-Options", "DENY");
  res.setHeader("X-Content-Type-Options", "nosniff");
  res.setHeader("Referrer-Policy", "no-referrer");
  res.setHeader("Vary", "Accept-Encoding");
  res.setHeader("X-Request-Path", req.url!);
  res.end(body);
}).listen(Number(process.env.PORT), "127.0.0.1");
