package org.dashchat.networkwake

import android.content.Context
import android.os.Process
import org.json.JSONObject
import org.json.JSONTokener

/** The app's functions, which its `#[network_joined]` and
 *  `#[network_wake_foreground_notification]` export. */
object NetworkWakeNative {
    /** Starts the handler on a thread of its own and returns. */
    @JvmStatic
    private external fun joined(context: String)

    @JvmStatic
    private external fun foregroundNotification(context: String): String

    /** Loads the app's library, which Android has not loaded in this process. */
    fun load(context: Context, library: String): Boolean {
        return try {
            System.loadLibrary(library)
            true
        } catch (e: UnsatisfiedLinkError) {
            logWarning("could not load $library", e)
            false
        }
    }

    fun joined(context: Context, watched: Watched, ssid: String?) {
        try {
            joined(contextJson(context, watched, ssid))
        } catch (e: UnsatisfiedLinkError) {
            logWarning("the app has no #[network_joined] function", e)
        }
    }

    /** The app's notification for the foreground service, or null when it has none. */
    fun foregroundNotification(context: Context, watched: Watched): JSONObject? = try {
        foregroundNotification(contextJson(context, watched, null))
            .takeIf { it.isNotEmpty() }
            ?.let { JSONObject(it) }
    } catch (e: UnsatisfiedLinkError) {
        null
    }

    /** The handler is never told to stop: its process ends. */
    fun end() {
        Process.killProcess(Process.myPid())
    }

    private fun contextJson(context: Context, watched: Watched, ssid: String?): String =
        JSONObject()
            .put("network", ssid ?: JSONObject.NULL)
            .put("config", JSONTokener(watched.config).nextValue())
            .put("dataDir", context.filesDir.absolutePath)
            .toString()
}
