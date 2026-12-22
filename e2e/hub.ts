import net from 'node:net'
import os from 'node:os'

/** A hub on this computer, which the example's handler connects to. The test
 *  runs it, so it sees for itself when the phone comes and goes. */
export class Hub {
  readonly address: string
  private readonly sockets = new Set<net.Socket>()

  private constructor(private readonly server: net.Server) {
    const { port } = server.address() as net.AddressInfo
    this.address = `${lanAddress()}:${port}`
    server.on('connection', (socket) => {
      this.sockets.add(socket)
      socket.on('error', () => {})
      socket.on('close', () => this.sockets.delete(socket))
      socket.resume()
    })
  }

  static async start(): Promise<Hub> {
    const server = net.createServer()
    await new Promise<void>((resolve) => server.listen(0, resolve))
    return new Hub(server)
  }

  get connected(): boolean {
    return this.sockets.size > 0
  }

  /** Cut the phone off; its handler connects again if it is running. */
  drop(): void {
    for (const socket of this.sockets) socket.destroy()
    this.sockets.clear()
  }

  send(line: string): void {
    for (const socket of this.sockets) socket.write(`${line}\n`)
  }

  async stop(): Promise<void> {
    this.drop()
    await new Promise((resolve) => this.server.close(resolve))
  }
}

/** This computer's address on the network it shares with the phone. */
function lanAddress(): string {
  const address =
    process.env.E2E_HOST ??
    Object.values(os.networkInterfaces())
      .flatMap((addresses) => addresses ?? [])
      .find(({ family, internal, address }) => {
        return family === 'IPv4' && !internal && /^(192\.168|10|172\.(1[6-9]|2\d|3[01]))\./.test(address)
      })?.address
  if (!address) throw new Error('No LAN address found; set E2E_HOST to this computer’s')
  return address
}
