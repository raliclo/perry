import re,sys
for f in sys.argv[1:]:
    t=open(f,errors='replace').read(); s=dict(rs=0.,opt=0.,emit=0.,pre=0,post=0,n=0)
    for m in re.finditer(r'pre-RS4GC (\d+) instrs.*?post-RS4GC (\d+) instrs.*?rs4gc ([\d.]+)s, opt ([\d.]+)s, emit ([\d.]+)s',t):
        s['pre']+=int(m[1]);s['post']+=int(m[2]);s['rs']+=float(m[3]);s['opt']+=float(m[4]);s['emit']+=float(m[5]);s['n']+=1
    after=sum(int(x) for x in re.findall(r'unit total (\d+)',t))
    real=re.search(r'([\d.]+) real',t)[1]
    print(f,'real',real,'units',s['n'],'pre',s['pre'],'post',s['post'],'afteropt',after,'rs4gc %.2f opt %.2f emit %.2f'%(s['rs'],s['opt'],s['emit']))
