const t=(X)=>typeof new X('x').runInAsyncScope;
import('./asyncres.mjs').then(m=>{console.log('  outside', t(m.A), t(m.C), t(m.D), t(m.K), t(m.default)); return import('./asyncres_r.mjs')}).then(m=>console.log('  reexport', t(m.RA), t(m.default)));
