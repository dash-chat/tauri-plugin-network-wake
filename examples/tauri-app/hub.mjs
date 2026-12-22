// A stand-in hub: devices connect over TCP, and every line typed here is sent
// to all of them, which show it as a notification.
//
//   node hub.mjs [port]
import net from 'node:net'
import readline from 'node:readline'

const port = Number(process.argv[2] ?? 7799)
const sockets = new Set()

net
  .createServer((socket) => {
    sockets.add(socket)
    const from = `${socket.remoteAddress}:${socket.remotePort}`
    console.log(`${new Date().toISOString()} connected ${from}`)
    socket.setEncoding('utf8')
    socket.on('data', (data) => console.log(`${new Date().toISOString()} ${from}: ${data.trim()}`))
    socket.on('error', () => {})
    socket.on('close', () => {
      sockets.delete(socket)
      console.log(`${new Date().toISOString()} disconnected ${from}`)
    })
  })
  .listen(port, () => console.log(`hub on port ${port}; type a line to send it`))

readline.createInterface({ input: process.stdin }).on('line', (line) => {
  for (const socket of sockets) socket.write(`${line}\n`)
  console.log(`sent to ${sockets.size} device(s)`)
})
