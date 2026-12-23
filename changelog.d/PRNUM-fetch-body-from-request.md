`new Response(request)` over a `node:http` server request carries the whole body when it arrives after the head. Only the part that came with the head was used, without an error.
