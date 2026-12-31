const t=(X)=>typeof new X('a').test;
import('./regexp.mjs').then(m=>{console.log('  outside', t(m.A), t(m.C), t(m.D), t(m.K), t(m.default)); return import('./regexp_r.mjs')}).then(m=>console.log('  reexport', t(m.RA), t(m.default)));
