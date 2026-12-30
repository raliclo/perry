import * as v8 from 'node:v8';
function O1(a:number[]){let c=0;for(let i=0;i<a.length;i++){if((a[i] as any)===undefined)c++}return c}
function O2(a:number[]){let s=0;for(let i=0;i<a.length;i++)s+=a[i];return s}
const show=(l:string,a:any)=>{const c=O1(a);let s:any;try{s=O2(a)}catch(e){s=(e as any).name}console.log(l,a.length,c,typeof s,String(s).slice(0,90),JSON.stringify(a))};
const T=():number[]=>[1.5,2.5,3.5,4.5,5.5,6.5,7.5,8.5];
function t1(a:number[]){a.length=12;return a} function t2(a:number[]){a.length++;return a} function t3(a:number[]){delete a[2];return a}
function t4(a:number[],k:number){delete a[k];return a} function t5(a:number[]){a.length=2;a.length=6;return a} function t6(a:number[],k:number){a[k]=1;return a}
function t7(a:number[]){a.pop();a.shift();a.length+=3;return a} function t8(a:number[]){for(let i=9;i<14;i++)a[i]=i;return a} function t9(a:number[]){for(let i=0;i<3;i++)a[i+10]=i;return a}
function u1(a:number[]){a.push(1);a.length=a.length+1;a.push(2);return a} function u2(a:number[]){a.copyWithin(0,4);a.length=20;a.fill(1,0,10);return a}
function u3(a:number[]){const b=a.splice(0,3);b.length=5;return b} function u4(a:number[],b:number[]){a.push(...b);return a} function u5(a:number[],b:number[]){return a.concat(b)} function u6(a:number[],b:number[]){return [...a,...b]}
for(const [n,f] of Object.entries({t1,t2,t3,t5,t7,t8,t9,u1,u2,u3}))show(n,(f as any)(T()));
show('t4',t4(T(),3));show('t4l',t4(T(),7));show('t6',t6(T(),8));show('t6f',t6(T(),11));show('t6s',t6(T(),'10' as any));
for(const b of [[1,,2],['s'],[undefined],new Array(3),[{}]] as any){show('u4',u4(T(),b));show('u5',u5(T(),b));show('u5r',u5(b,T()));show('u6',u6(T(),b))}
class A extends Array<any>{} const s=A.from([1,2,3]) as any;show('sub',s);s.push('x');show('subp',s);show('submap',s.map((x:any)=>x));show('subsl',s.slice(0,2));show('subc',s.concat([,1]));
show('gb',[...(Map as any).groupBy('aba',(c:any)=>c).values()][0]);show('mp',Array.from(new Map([[1,'z']]))[0]);show('me',[...new Map([[1,2]]).entries()][0]);show('mk',[...new Map([['k',2]]).keys()]);show('sv',[...new Set([1,undefined])]);show('se',[...new Set(['q']).entries()][0]);
show('ma',[...'a1b'.matchAll(/([a-z])(\d)?/g)][1]);show('di',(/a(b)?/d.exec('a') as any).indices);show('v8',v8.deserialize(v8.serialize([1,,'s'])));show('v8n',v8.deserialize(v8.serialize([1,2])));
const big:any=[];for(let i=0;i<5000;i++)big.push(i);big.length=6000;console.log(O1(big));big[5500]='x';console.log(O1(big),typeof O2(big));const b2=big.slice(0,5000);console.log(O1(b2),O2(b2));b2.length=9;delete b2[0];show('b2',b2);
const na:any=new Array(3000);for(let i=0;i<3000;i++)na[i]=i;console.log(O1(na),O2(na));na[7]=undefined;console.log(O1(na),O2(na));
Promise.all([1,'p',undefined] as any).then(r=>show('pa',r)); Promise.all([1,2]).then(r=>show('pn',r));
