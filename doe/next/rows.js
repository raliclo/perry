// The rows of the answers: about `bytes` bytes of JSON, ASCII ("a") or mostly Chinese ("z"). / 回應內容：約 bytes 位元組的 JSON
const words = {
  a: ['alpha road north', 'blue bridge office', 'river side school', 'old market corner'],
  z: ['中正路北段一號', '藍橋社區辦公室', '河岸國民小學旁', '舊市場轉角處店'],
}
const made = {}
export const rows = (cs, bytes) => {
  const key = cs + bytes
  if (made[key]) return made[key]
  const w = words[cs], items = []
  let n = 20
  for (let i = 0; n < bytes; i++) {
    const r = { id: 100000 + i, name: w[i % 4] + ' ' + i, note: w[(i + 1) % 4] + (cs === 'a' ? ', ' : '，') + w[(i + 2) % 4], price: 12.5 + i, open: i % 2 === 0 }
    items.push(r)
    n += Buffer.byteLength(JSON.stringify(r)) + 1
  }
  return (made[key] = { ok: true, items })
}
