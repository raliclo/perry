const t=(X)=>typeof new X().on;
import('./transform.mjs').then(m=>{console.log('  outside', t(m.A), t(m.C), t(m.D), t(m.K), t(m.default)); return import('./transform_r.mjs')}).then(m=>console.log('  reexport', t(m.RA), t(m.default)));
