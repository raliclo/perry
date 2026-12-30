# Base against new: best user time and least instructions of 7 alternating runs, 64 KB per call.
import subprocess,re,sys,platform
mac=platform.system()=='Darwin'
import resource
b=sys.argv[1]
def run(leg,n,d,sz,c):
    t=resource.getrusage(resource.RUSAGE_CHILDREN).ru_utime
    r=subprocess.run([b,leg,n,d,str(sz),str(c)],capture_output=True,text=True,check=True)
    return r.stdout,resource.getrusage(resource.RUSAGE_CHILDREN).ru_utime-t,1
for sz,c in ((65536,40000),(1024,1500000),(16,15000000)):
  for n in ('aes-128-cbc','aes-256-cbc','aes-128-ecb','aes-256-ecb'):
    for d in ('enc','dec'):
        best={}
        for i in range(5):
            for leg in ('base','new'):
                o,t,ins=run(leg,n,d,sz,c); p=best.get(leg,(o,9e9,9e18)); assert p[0]==o; best[leg]=(o,min(t,p[1]),min(ins,p[2]))
        x,y=best['base'],best['new']; assert x[0]==y[0],(n,d)
        print(f'{sz:6} {n} {d}: time {x[1]:.2f} -> {y[1]:.2f} s ({(y[1]/x[1]-1)*100:+.1f} %), instructions {(y[2]/x[2]-1)*100:+.1f} %',flush=True)
