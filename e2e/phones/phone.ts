/** What the test does to a phone outside the app. */
export interface Phone {
  /** The Wi-Fi network the phone is on. */
  ssid(): Promise<string>
  setWifi(on: boolean): Promise<void>
  openApp(): Promise<void>
  /** Close the app the way a user does, so that nothing of it runs. */
  closeApp(): Promise<void>
  /** Answer the system prompt that is showing, or about to. */
  allowPrompt(): Promise<void>
  /** Answer a system prompt if one is showing: the handler's own can come at
   *  any time, whatever is on screen. */
  allowAnyPrompt(): Promise<void>
  /** Whether the process that runs the handler is alive. */
  handlerIsRunning(): Promise<boolean>
  /** Whether a notification with `text` is showing in the notification list. */
  hasNotification(text: string): Promise<boolean>
}
