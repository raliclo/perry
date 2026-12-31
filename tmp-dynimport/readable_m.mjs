const t=(X)=>typeof new X({read(){}}).read;
import('./readable.mjs').then(m=>{console.log('  outside', t(m.A), t(m.C), t(m.D), t(m.K), t(m.default)); return import('./readable_r.mjs')}).then(m=>console.log('  reexport', t(m.RA), t(m.default)));
