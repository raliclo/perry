`charCodeAt` in a forward loop over a string that holds some non-ASCII text
advances by one byte inside its ASCII runs instead of decoding each character
(#14973).
