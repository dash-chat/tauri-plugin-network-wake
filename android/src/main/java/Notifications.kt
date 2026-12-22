package org.dashchat.networkwake

import android.app.Notification
import android.app.PendingIntent
import android.content.Context
import androidx.core.app.NotificationChannelCompat
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import org.json.JSONObject

object Notifications {
    const val ONGOING_ID = 0x4e57
    private const val ONGOING_CHANNEL = "network-wake"

    /** The foreground service's, which Android requires: the app's
     *  `#[network_wake_foreground_notification]`, or its name. */
    fun ongoing(context: Context, watched: Watched?): Notification {
        val fromApp = watched?.let { NetworkWakeNative.foregroundNotification(context, it) }
        ensureChannel(context, ONGOING_CHANNEL, appName(context), NotificationManagerCompat.IMPORTANCE_MIN)
        return NotificationCompat.Builder(context, ONGOING_CHANNEL)
            .setSmallIcon(icon(context, fromApp))
            .setContentTitle(fromApp?.text("title") ?: appName(context))
            .setContentText(fromApp?.text("body"))
            .setOngoing(true)
            .setContentIntent(openApp(context))
            .build()
    }

    /** The drawable the app's foreground notification names, or the app's icon. */
    private fun icon(context: Context, data: JSONObject?): Int {
        val name = data?.text("icon") ?: return context.applicationInfo.icon
        val id = context.resources.getIdentifier(name, "drawable", context.packageName)
        return if (id != 0) id else context.applicationInfo.icon
    }

    private fun ensureChannel(context: Context, id: String, name: String, importance: Int) {
        val channel = NotificationChannelCompat.Builder(id, importance).setName(name).build()
        NotificationManagerCompat.from(context).createNotificationChannel(channel)
    }

    private fun openApp(context: Context): PendingIntent? {
        val launch = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return null
        return PendingIntent.getActivity(context, 0, launch, PendingIntent.FLAG_IMMUTABLE)
    }

    private fun appName(context: Context): String =
        context.applicationInfo.loadLabel(context.packageManager).toString()
}

/** The string at [key], or null when it is missing, null or empty: `optString` reads null as "null". */
private fun JSONObject.text(key: String): String? =
    if (isNull(key)) null else optString(key).takeIf { it.isNotEmpty() }
