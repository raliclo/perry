// Rendered on every request: about 10 kB with the data React sends along.
export const dynamic = "force-dynamic";
const Row = ({ n, id }) => <li className="row" id={"r" + n}><a href={"/item/" + (n % 97)} title={"t" + n}>Item {n}</a><span>{n * Number(id)}</span></li>;
export default async function Page({ params }) {
  const { id } = await params;
  return <main><h1>Item {id}</h1><ul>{Array.from({ length: 24 }, (_, n) => <Row key={n} n={n} id={id} />)}</ul></main>;
}
