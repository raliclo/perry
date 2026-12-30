const re = /^(\s*)(?:(export)\s+)?([\w.-]+)(\s*)=(\s*)(?:(')([^']*)(')|(")([^"]*)(")|(`)([^`]*)(`)|([^#\r\n]*))(\s*)(?:#(.*))?$/;
const lines: string[] = [];
for (let i = 0; i < 64; i++) lines.push('  export KEY_' + i + ' = "value' + i + '" # note');
let h = 0;
for (let k = 0; k < 300000; k++) { const m = re.exec(lines[k & 63]); if (m !== null) h = (h + m.length + (m[3] ? m[3].length : 0)) | 0; }
console.log(h);
