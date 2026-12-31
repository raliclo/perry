// Built once, about 30 kB: a list with text that is not ASCII.
export default function P(){return <main><h1>清單</h1><ul>{Array.from({length:150},(_,n)=><li className="row" key={n}><a href={"/item/"+n} title={"第 "+n+" 項"}>第 {n} 項：可借用的工具</a></li>)}</ul></main>}
