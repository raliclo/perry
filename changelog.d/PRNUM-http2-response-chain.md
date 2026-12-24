fix(http2): `response.writeHead(200).end("…")` works in an HTTP/2 server whose handler types its response as `ServerResponse` of `node:http`; it ended the program with SIGSEGV.
