function O1(a:number[]){let c=0;for(let i=0;i<a.length;i++){if((a[i] as any)===undefined)c++}return c}
function O2(a:number[]){let s=0;for(let i=0;i<a.length;i++)s+=a[i];return s}
const show=(l:string,a:any)=>{const c=O1(a);let s:any;try{s=O2(a)}catch(e){s=(e as any).name}console.log(l,a.length,c,typeof s,String(s).slice(0,90))};
const lies:any[]=['s',undefined,null,true,{},[1],2.5,'longer string than sso',NaN,-0,7];
function lit(x:number,y:number){return [x,y,x]}
function lit2(x:number){const a:number[]=[1,2];a[1]=x;return a}
function lit3(x:number){const a:number[]=[1,2];a.push(x);return a}
function lit4(x:number){const a:number[]=[];for(let i=0;i<20;i++)a[i]=i===9?x:i;return a}
function lit5(x:number){const a:number[]=[];for(let i=0;i<20;i++)a.push(i===9?x:i);return a}
function lit6(x:number){const a=new Array<number>(20);for(let i=0;i<20;i++)a[i]=x;return a}
function lit7(x:number){const a=new Array<number>(20).fill(0);a[3]=x;return a}
function lit8(x:number){const a=new Array<number>(20).fill(x);return a}
function lit9(a:number[],x:number){a[a.length]=x;return a}
function lit10(a:number[],x:number,k:number){a[k]=x;return a}
function lit11(a:number[],x:number){a[1]+=x;return a}
function lit12(a:number[],x:number){a.unshift(x);return a}
function lit13(a:number[],x:number){a[0]=a[1]=x;return a}
function lit14(a:number[],x:number){for(let i=0;i<a.length;i++)a[i]=x;return a}
function lit15(a:number[],x:number){for(let i=0;i<3;i++)a[i]=x;return a}
class H{q:number[]=[1,2,3];put(x:number){this.q[1]=x;this.q.push(x);return this.q}}
function lit16(x:number){return new H().put(x)}
const F:any[]=[lit,lit2,lit3,lit4,lit5,lit6,lit7,lit8,(x:any)=>lit9([1,2,3],x),(x:any)=>lit10([1,2,3],x,1),(x:any)=>lit10([1,2,3],x,3),(x:any)=>lit10([1,2,3],x,9),(x:any)=>lit11([1,2,3],x),(x:any)=>lit12([1,2,3],x),(x:any)=>lit13([1,2,3],x),(x:any)=>lit14([1,2,3],x),(x:any)=>lit15([1,2,3,4],x),lit16,(x:any)=>[1,x,3].map((v:number)=>v),(x:any)=>{const [a,...r]=[1,x,3] as number[];return r}];
for(let k=0;k<F.length;k++)for(let j=0;j<lies.length;j++){let r;try{r=F[k](lies[j],lies[(j+1)%lies.length]);show(k+'/'+j,r)}catch(e){console.log(k,j,(e as any).name,String((e as any).message).slice(0,60))}}
// kept arrays over collections, holes made between
const keep:any[]=[];for(let i=0;i<2000;i++){const a:any=[];for(let j=0;j<30;j++)a.push(j+i/2);keep.push(a)}
let junk:any=[];for(let i=0;i<200000;i++){junk.push({i,s:'x'+i});if(junk.length>5000)junk=[]; if(i%200==0){const a=keep[i/200];if(i%600==0)delete a[4];else if(i%400==0)a[5]='g';else a.length=33}}
let t='';for(let i=0;i<1000;i++){const a=keep[i];t+=O1(a)+(typeof O2(a))[0]}console.log(t.length,t.slice(0,300));
