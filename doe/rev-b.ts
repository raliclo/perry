// each case runs through a declared number[] (main: copy entered) and any (branch: copy entered)
const show=(l:string,a:any)=>{let s='';for(let i=0;i<a.length;i++)s+=(i in a?(Object.is(a[i],-0)?'-0':typeof a[i]+':'+String(a[i])):'hole')+',';console.log(l,a.length,s)};
function sT(a:number[],n:number,v:any){for(let i=0;i<n;i++)a[i]=v}
function sA(a:any,n:any,v:any){for(let i=0;i<n;i++)a[i]=v}
function cT(a:number[]){for(let i=0;i<40;i++)a[i]=i*0.5}
function cA(a:any){for(let i=0;i<40;i++)a[i]=i*0.5}
function nT(a:number[]){for(let i=0;i<40;i++)a[i]=-i}
function nA(a:any){for(let i=0;i<40;i++)a[i]=-i}
function pT(a:number[],b:number[]){let s=0;for(let i=0;i<40;i++){a[i]=i+1;s+=b[i];b[i+1]=s}return s}
function pA(a:any,b:any){let s=0;for(let i=0;i<40;i++){a[i]=i+1;s+=b[i];b[i+1]=s}return s}
function lT(a:number[]){for(let i=0;i<a.length;i++)a[i]=a[i]*2}
function lA(a:any){for(let i=0;i<a.length;i++)a[i]=a[i]*2}
function mT(a:number[]){for(let i=0;i<80;i++)a[i&31]=i-0.5}
function mA(a:any){for(let i=0;i<80;i++)a[i&31]=i-0.5}
function oT(a:number[]){for(let i=1;i<40;i++)a[i-1]=a[i]+a[i-1]}
function oA(a:any){for(let i=1;i<40;i++)a[i-1]=a[i]+a[i-1]}
function kT(a:number[],v:any){for(let i=0;i<40;i++)a[i]+=v}
function kA(a:any,v:any){for(let i=0;i<40;i++)a[i]+=v}
const L=():any=>{const r:any=[];for(let i=1;i<42;i++)r.push(i);return r};
class Sub extends Array{ set 0(v:any){console.log('setter0',v)} get 0(){return 77} }
class Sub2 extends Array{}
const mk:[string,()=>any][]=[
['num',()=>L()],['short',()=>[1,2]],['empty',()=>[]],['holes',()=>new Array(41)],['hole1',()=>{const a:any=L();delete a[1];return a}],
['mixIn',()=>[1,'x',...L(),{},null,5]],['mixOut',()=>[...L(),'x',{q:1}]],['bool',()=>[true,false,...L()]],['nan',()=>[NaN,-0,Infinity,2**31,1e300,...L()]],
['frozen',()=>Object.freeze(L())],['sealed',()=>Object.seal(L())],['noext',()=>{const a:any=L();delete a[2];return Object.preventExtensions(a)}],
['ro',()=>Object.defineProperty(L(),1,{value:9,writable:false})],['acc',()=>Object.defineProperty(L(),2,{get(){return 8},set(v){console.log('set2',v)}})],
['roLen',()=>Object.defineProperty(L(),'length',{writable:false})],['roLenShort',()=>Object.defineProperty([1,2],'length',{writable:false})],
['f64',()=>new Float64Array(41)],['i32',()=>new Int32Array(41)],['u8c',()=>new Uint8ClampedArray(41)],['buf',()=>Buffer.alloc(41)],
['proxy',()=>new Proxy(L(),{set(t:any,k,v){console.log('trap',String(k),String(v));t[k]=v;return true}})],
['sub',()=>{const a=new Sub2();a.push(...L());return a}],['subset',()=>{const a=new Sub();a.length=41;return a}],
['like',()=>({length:41,0:1,1:2,2:3,3:4,4:5})],['proto',()=>Object.setPrototypeOf(new Array(41),{set 1(v:any){console.log('p1',v)}, __proto__:Array.prototype})],
['json',()=>JSON.parse(JSON.stringify(L()))],['big',()=>L().map((x:any)=>BigInt(x))],['sparse',()=>{const a:any=[];a[5000000]=1;a.length=41;return a}],
['args',()=>(function(..._:any[]){return arguments}) (...L())],
];
const vals:[string,()=>any][]=[['int',()=>7],['dbl',()=>0.25],['-0',()=>-0],['nan',()=>NaN],['str',()=>'s'],['obj',()=>({valueOf(){console.log('VO');return 3}, toString(){return 'O'}})],['undef',()=>undefined],['big',()=>5n]];
const go=(l:string,m:()=>any,f:(a:any)=>any)=>{let a:any;try{a=m()}catch(e){console.log(l,'mk',(e as any).name);return}let r;try{r=f(a)}catch(e){console.log(l,'threw',(e as any).name)}show(l+(r===undefined?'':' r='+String(r)),a)};
for(const [n,m] of mk){
 for(const [vn,v] of vals){go(n+' sT '+vn,m,a=>sT(a,40,v()));go(n+' sA '+vn,m,a=>sA(a,40,v()));go(n+' kT '+vn,m,a=>kT(a,v()));go(n+' kA '+vn,m,a=>kA(a,v()))}
 go(n+' cT',m,cT);go(n+' cA',m,cA);go(n+' nT',m,nT);go(n+' nA',m,nA);go(n+' lT',m,lT);go(n+' lA',m,lA);go(n+' mT',m,mT);go(n+' mA',m,mA);go(n+' oT',m,oT);go(n+' oA',m,oA);
 go(n+' pT alias',m,a=>pT(a,a));go(n+' pA alias',m,a=>pA(a,a));go(n+' pT2',m,a=>pT(new Array(41).fill(0),a));go(n+' pA2',m,a=>pA(new Array(41).fill(0),a));
}
function margs(x:any){const a:any=arguments;for(let i=0;i<1;i++)a[i]=5;return x}
function margsT(x:any){const a:number[]=arguments as any;for(let i=0;i<1;i++)a[i]=5;return x}
console.log(margs(1),margsT(1));
