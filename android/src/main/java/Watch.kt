package org.dashchat.networkwake

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.wifi.WifiInfo
import android.net.wifi.WifiManager
import android.os.Build
import org.json.JSONArray

/** What the app watches: kept for the processes Android starts without it. */
data class Watched(val networks: List<String>, val config: String, val library: String)

object Watch {
    private const val PREFERENCES = "tauri-plugin-network-wake"
    const val ACTION_NETWORK = "org.dashchat.networkwake.NETWORK"

    fun save(context: Context, watched: Watched) {
        preferences(context).edit()
            .putString("networks", JSONArray(watched.networks).toString())
            .putString("config", watched.config)
            .putString("library", watched.library)
            .apply()
    }

    fun load(context: Context): Watched? {
        val preferences = preferences(context)
        val library = preferences.getString("library", null) ?: return null
        val networks = JSONArray(preferences.getString("networks", "[]"))
        return Watched(
            (0 until networks.length()).map { networks.getString(it) },
            preferences.getString("config", "null") ?: "null",
            library,
        )
    }

    fun clear(context: Context) {
        preferences(context).edit().clear().apply()
    }

    /** Has Android broadcast to [NetworkWakeReceiver] whenever a Wi-Fi network becomes available,
     *  also to a closed app. Replaces an earlier registration. */
    fun register(context: Context) {
        connectivity(context).registerNetworkCallback(wifiRequest(), pendingIntent(context))
    }

    fun unregister(context: Context) {
        connectivity(context).unregisterNetworkCallback(pendingIntent(context))
    }

    /** Whether the app runs its handler on the network [ssid] names: every Wi-Fi when it watches none in
     *  particular, else only those it watches, which the app needs location access to tell. */
    fun matches(watched: Watched, ssid: String?): Boolean =
        watched.networks.isEmpty() || (ssid != null && ssid in watched.networks)

    /** The SSID of [network], or null when Android hides it from the app. */
    @Suppress("DEPRECATION")
    fun ssid(context: Context, network: Network): String? {
        val fromCapabilities = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            (connectivity(context).getNetworkCapabilities(network)?.transportInfo as? WifiInfo)?.ssid
        } else null
        val wifi = context.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        return listOfNotNull(fromCapabilities, wifi.connectionInfo?.ssid)
            .map { it.removeSurrounding("\"") }
            .firstOrNull { it.isNotEmpty() && it != WifiManager.UNKNOWN_SSID }
    }

    fun wifiRequest(): NetworkRequest = NetworkRequest.Builder()
        .addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
        .build()

    fun connectivity(context: Context) =
        context.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager

    private fun pendingIntent(context: Context): PendingIntent {
        val intent = Intent(context, NetworkWakeReceiver::class.java).setAction(ACTION_NETWORK)
        // Mutable: Android adds the network to the intent.
        val mutable = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
        return PendingIntent.getBroadcast(context, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or mutable)
    }

    private fun preferences(context: Context) =
        context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
}
