package org.dashchat.networkwake

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.util.Log

/** How long the handler runs when Android refuses the foreground service, before its process
 *  ends: a receiver that went async gets about ten seconds. */
private const val BRIEF_RUN_MS = 8_000L

class NetworkWakeReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED ->
                if (Watch.load(context) != null) Watch.register(context)
            Watch.ACTION_NETWORK -> onNetwork(context, intent)
        }
    }

    private fun onNetwork(context: Context, intent: Intent) {
        val watched = Watch.load(context) ?: return
        val network = networkOf(intent) ?: return
        val ssid = Watch.ssid(context, network)
        if (!Watch.matches(watched, ssid)) return
        if (!NetworkWakeService.start(context, network, ssid)) runBriefly(context, watched, ssid)
    }

    /** Android 12 and later may refuse a foreground service to an app in the background. */
    private fun runBriefly(context: Context, watched: Watched, ssid: String?) {
        if (!NetworkWakeNative.load(context, watched.library)) return
        val pending = goAsync()
        NetworkWakeNative.joined(context, watched, ssid)
        Thread {
            Thread.sleep(BRIEF_RUN_MS)
            pending.finish()
            NetworkWakeNative.end()
        }.start()
    }

    @Suppress("DEPRECATION")
    private fun networkOf(intent: Intent): Network? =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            intent.getParcelableExtra(ConnectivityManager.EXTRA_NETWORK, Network::class.java)
        } else {
            intent.getParcelableExtra(ConnectivityManager.EXTRA_NETWORK)
        }
}

internal const val TAG = "NetworkWake"

internal fun logWarning(message: String, error: Throwable? = null) {
    Log.w(TAG, message, error)
}
