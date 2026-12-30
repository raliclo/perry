function dT(a:number[]){let s=0;for(let i=0;i<40;i++){a[i]=-i;s+=i}return s}
function dA(a:any){let s=0;for(let i=0;i<40;i++){a[i]=-i;s+=i}return s}
function eT(a:number[]){let s=0;for(let i=0;i<40;i++){a[i]=i*-1;s+=a[i]}return s}
function eA(a:any){let s=0;for(let i=0;i<40;i++){a[i]=i*-1;s+=a[i]}return s}
function fT(a:number[]){for(let i=0;i<40;i++)a[i]=i*-1}
function fA(a:any){for(let i=0;i<40;i++)a[i]=i*-1}
function gT(a:number[]){let s=0;for(let i=0;i<39;i++){a[i+1]=a[i]*2-a[i&7];s+=a[i]}return s}
function gA(a:any){let s=0;for(let i=0;i<39;i++){a[i+1]=a[i]*2-a[i&7];s+=a[i]}return s}
function hT(a:number[]){for(let i=0;i<39;i++)a[i]=0/(i-3)}
function hA(a:any){for(let i=0;i<39;i++)a[i]=0/(i-3)}
function nest(a:any,b:any){for(let j=0;j<30;j++){for(let i=0;i<40;i++)a[i]=i+j;for(let i=0;i<40;i++)b[i]=a[i]*j;if(j==9)a[50]='x';if(j==12)Object.freeze(b)}}
function nestT(a:number[],b:number[]){for(let j=0;j<30;j++){for(let i=0;i<40;i++)a[i]=i+j;for(let i=0;i<40;i++)b[i]=a[i]*j;if(j==9)(a as any)[50]='x';if(j==12)Object.freeze(b)}}
async function aw(a:any){for(let i=0;i<40;i++){a[i]=i;if(i==20){await 0}}}
function* ge(a:any){for(let i=0;i<40;i++){a[i]=i;yield i}}
const S=(l:string,a:any,r?:any)=>console.log(l,r,a.map((x:any)=>Object.is(x,-0)?'-0':String(x)).join());
for(const [l,f] of [['dT',dT],['dA',dA],['eT',eT],['eA',eA],['fT',fT],['fA',fA],['gT',gT],['gA',gA],['hT',hT],['hA',hA]] as any){const a=new Array(41).fill(1.5);const r=f(a);S(l,a,r)}
for(const f of [nest,nestT] as any){const a=new Array(41).fill(0),b=new Array(41).fill(0);try{f(a,b)}catch(e){console.log((e as any).name)}S('n',a);S('n',b)}
const q=new Array(40).fill(0);for(const v of ge(q)){if(v==5)Object.defineProperty(q,7,{set(x){console.log('set7',x)},get(){return 1}});if(v==9)q.length=12}S('g',q);
const w=new Array(40).fill(0);const p=aw(w);w.length=3;p.then(()=>S('aw',w));
