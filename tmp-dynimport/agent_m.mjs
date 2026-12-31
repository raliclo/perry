const t=(X)=>typeof new X().destroy;
import('./agent.mjs').then(m=>{console.log('  outside', t(m.A), t(m.C), t(m.D), t(m.K), t(m.default)); return import('./agent_r.mjs')}).then(m=>console.log('  reexport', t(m.RA), t(m.default)));
