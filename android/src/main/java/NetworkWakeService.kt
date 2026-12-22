package org.dashchat.networkwake

import android.app.ActivityManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.IBinder

private const val EXTRA_NETWORK = "network"
private const val EXTRA_SSID = "ssid"
private const val PROCESS_SUFFIX = ":networkwake"

/** Runs the app's handler while the device stays on the network, then ends its process. */
class NetworkWakeService : Service() {
    private var network: Network? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val watched = Watch.load(this)
        val loaded = watched != null && NetworkWakeNative.load(this, watched.library)
        startInForeground(if (loaded) watched else null)
        if (network != null) return START_NOT_STICKY
        val joined = intent?.let { networkOf(it) }
        if (!loaded || joined == null) {
            stopSelf()
            return START_NOT_STICKY
        }
        network = joined
        NetworkWakeNative.joined(this, watched!!, intent.getStringExtra(EXTRA_SSID))
        followNetwork(joined)
        return START_NOT_STICKY
    }

    /** Android 15 stops a data sync service after six hours a day. */
    override fun onTimeout(startId: Int, fgsType: Int) {
        stopSelf()
    }

    override fun onDestroy() {
        super.onDestroy()
        NetworkWakeNative.end()
    }

    private fun followNetwork(joined: Network) {
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onLost(lost: Network) {
                if (lost == joined) stopSelf()
            }
        }
        Watch.connectivity(this).registerNetworkCallback(Watch.wifiRequest(), callback)
    }

    private fun startInForeground(watched: Watched?) {
        val notification = Notifications.ongoing(this, watched)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(Notifications.ONGOING_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
        } else {
            startForeground(Notifications.ONGOING_ID, notification)
        }
    }

    @Suppress("DEPRECATION")
    private fun networkOf(intent: Intent): Network? =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            intent.getParcelableExtra(EXTRA_NETWORK, Network::class.java)
        } else {
            intent.getParcelableExtra(EXTRA_NETWORK)
        }

    companion object {
        /** Whether the handler's process runs, seen from any of the app's processes. */
        fun running(context: Context): Boolean {
            val activities = context.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
            val name = context.packageName + PROCESS_SUFFIX
            return activities.runningAppProcesses.orEmpty().any { it.processName == name }
        }

        /** False when Android refuses to start a foreground service now. */
        fun start(context: Context, network: Network, ssid: String?): Boolean {
            val intent = Intent(context, NetworkWakeService::class.java)
                .putExtra(EXTRA_NETWORK, network)
                .putExtra(EXTRA_SSID, ssid)
            return try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    context.startForegroundService(intent)
                } else {
                    context.startService(intent)
                }
                true
            } catch (e: IllegalStateException) {
                logWarning("could not start the foreground service", e)
                false
            }
        }
    }
}
