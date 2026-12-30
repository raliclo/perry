#!/usr/bin/env python3
# measure.py OUT ROUNDS PROG... : arms/<arm>/perry, facts only, interleaved; peak footprint / RSS and instructions
import json,os,re,subprocess,sys,time
out,rounds,progs=sys.argv[1],int(sys.argv[2]),sys.argv[3:]
arms=sorted(os.listdir('arms')); mac=sys.platform=='darwin'; res=[]
env=dict(os.environ,PERRY_FACTS_ONLY='1',PERRY_FACTS_REPORT='1',PERRY_NO_CACHE='1',PERRY_NO_AUTO_OPTIMIZE='1')
for p in progs:
    for r in range(rounds):
        for a in (arms if r%2==0 else arms[::-1]):
            t=time.time()
            c=['/usr/bin/time','-l' if mac else '-v',os.path.abspath(f'arms/{a}/perry'),'compile','--no-cache','--no-auto-optimize','-o','/tmp/x.bin',os.path.basename(p)]
            e=subprocess.run(c,cwd=os.path.dirname(p) or '.',env=env,capture_output=True,text=True); s=e.stdout+e.stderr
            g=lambda x:(lambda m:int(m[1]) if m else None)(re.search(x,s))
            d=dict(prog=os.path.basename(p),arm=a,round=r,rc=e.returncode,wall=round(time.time()-t,2),
                   instr=g(r'(\d+)\s+instructions retired'),peak=g(r'(\d+)\s+peak memory footprint'),rss=g(r'(\d+)\s+maximum resident') or (g(r'Maximum resident set size \(kbytes\): (\d+)') or 0)*1024,
                   nodes=g(r'(\d+) nodes'),work=g(r'pops, work (\d+)'))
            print(d,flush=True); res.append(d)
            if e.returncode: print(s[-1500:])
json.dump(res,open(out,'w'),indent=1)
for p in progs:
    p=os.path.basename(p)
    for k in ('peak','rss','instr'):
        v={a:min((d[k] for d in res if d['prog']==p and d['arm']==a and d[k]),default=None) for a in arms}
        b=v.get(arms[0]); print('MIN',p,k,' '.join(f'{a}={v[a]}'+(f' ({(v[a]/b-1)*100:+.2f}%)' if v[a] and b else '') for a in arms))
