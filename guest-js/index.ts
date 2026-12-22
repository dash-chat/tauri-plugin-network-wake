import { invoke } from '@tauri-apps/api/core'

export type Json = string | number | boolean | null | Json[] | { [key: string]: Json }

export interface WatchOptions {
  /** The SSIDs of the Wi-Fi networks to run on, at most 10 on iOS. On Android, an empty list
   *  means every Wi-Fi network. */
  networks: string[]
  /** Also run on wired Ethernet networks: iOS 26 and later only. */
  ethernet?: boolean
  /** Handed to the app's background handler as is: how to reach the hub, say. */
  config?: Json
}

export interface Status {
  /** Whether some networks are watched. */
  watching: boolean
  networks: string[]
  /** Whether the background handler runs now, the device being on one of the networks. */
  active: boolean
}

/** Run the app's background handler on these networks from now on, in place of the ones
 *  watched so far. */
export async function watch(options: WatchOptions): Promise<void> {
  await invoke('plugin:network-wake|watch', {
    options: { ethernet: false, config: null, ...options },
  })
}

/** Stop watching networks, stopping the handler if it runs. */
export async function unwatch(): Promise<void> {
  await invoke('plugin:network-wake|unwatch')
}

export async function status(): Promise<Status> {
  return await invoke('plugin:network-wake|status')
}
