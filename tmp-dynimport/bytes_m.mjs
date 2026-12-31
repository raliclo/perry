const t=(X)=>typeof new X(2).fill;
import('./bytes.mjs').then(m=>{console.log('  outside', t(m.A), t(m.C), t(m.D), t(m.K), t(m.default)); return import('./bytes_r.mjs')}).then(m=>console.log('  reexport', t(m.RA), t(m.default)));
