// Built once, about 30 kB: the same list in ASCII.
export default function P(){return <main><h1>List</h1><ul>{Array.from({length:150},(_,n)=><li className="row" key={n}><a href={"/item/"+n} title={"Item "+n}>Item {n}: a tool to borrow</a></li>)}</ul></main>}
