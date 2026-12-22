package org.dashchat.networkwake

import android.app.Activity
import android.content.Intent
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class WatchArgs {
    var networks: Array<String> = arrayOf()
    /** JSON, handed to the background handler as is. */
    var config: String = "null"
    /** The app's native library, which exports the background handler. */
    var library: String? = null
}

@TauriPlugin
class NetworkWakePlugin(private val activity: Activity) : Plugin(activity) {
    private val context get() = activity.applicationContext

    @Command
    fun watch(invoke: Invoke) {
        val args = invoke.parseArgs(WatchArgs::class.java)
        val library = args.library
        if (library == null) {
            invoke.reject("could not tell which library exports the background handler")
            return
        }
        Watch.save(context, Watched(args.networks.toList(), args.config, library))
        Watch.register(context)
        invoke.resolve()
    }

    @Command
    fun unwatch(invoke: Invoke) {
        Watch.unregister(context)
        Watch.clear(context)
        // Its process ends with it.
        context.stopService(Intent(context, NetworkWakeService::class.java))
        invoke.resolve()
    }

    @Command
    fun status(invoke: Invoke) {
        val watched = Watch.load(context)
        val networks = JSArray()
        for (network in watched?.networks ?: emptyList()) networks.put(network)
        invoke.resolve(JSObject().apply {
            put("watching", watched != null)
            put("networks", networks)
            put("active", NetworkWakeService.running(context))
        })
    }
}
