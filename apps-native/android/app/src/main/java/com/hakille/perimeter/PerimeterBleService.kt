package com.hakille.perimeter

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.content.ContextCompat

/**
 * Service de premier plan « maintien en vie » pendant l'émission BLE.
 *
 * Il ne possède pas la radio : `PerimeterBleManager` vit dans le
 * `PerimeterViewModel`. Ce service empêche Android de tuer le processus
 * quand l'app passe en arrière-plan ou écran éteint, et affiche la
 * notification obligatoire (avec action « Arrêter »). Type
 * `connectedDevice` (Android 14+ : permission
 * `FOREGROUND_SERVICE_CONNECTED_DEVICE` + une permission Bluetooth
 * accordée — ici `BLUETOOTH_ADVERTISE`).
 *
 * Limites honnêtes : l'émission a été vérifiée sur le Pixel 9 d'Amadou
 * le 2026-12-14, la détection entre deux appareils reste non testée.
 * Si le démarrage du
 * service échoue (restriction Android 12+ sur les démarrages en
 * arrière-plan, permission manquante…), l'émission démarre quand même
 * depuis le ViewModel, mais elle peut s'arrêter quand le système tue le
 * processus. Fermer l'app (balayer dans les récentes) arrête tout :
 * aucune émission spontanée après redémarrage du téléphone.
 */
class PerimeterBleService : Service() {

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            onStopRequested?.invoke()
            stopSelf()
            return START_NOT_STICKY
        }
        createChannel()
        val notification = buildNotification()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIFICATION_ID, notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }

    private fun createChannel() {
        val manager = getSystemService(NotificationManager::class.java) ?: return
        if (manager.getNotificationChannel(CHANNEL_ID) != null) return
        manager.createNotificationChannel(
            NotificationChannel(
                CHANNEL_ID,
                "Signal PERIMETER",
                NotificationManager.IMPORTANCE_LOW
            ).apply {
                description = "Affichée pendant l'émission du signal PERIMETER."
                setShowBadge(false)
            }
        )
    }

    private fun buildNotification(): Notification {
        val openApp = PendingIntent.getActivity(
            this, 0,
            Intent(this, MainActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE
        )
        val stop = PendingIntent.getService(
            this, 1,
            Intent(this, PerimeterBleService::class.java).setAction(ACTION_STOP),
            PendingIntent.FLAG_IMMUTABLE
        )
        return Notification.Builder(this, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_data_bluetooth)
            .setContentTitle("PERIMETER émet ton signal")
            .setContentText("Les capteurs proches qui choisissent d'honorer floutent la scène.")
            .setContentIntent(openApp)
            .setOngoing(true)
            .addAction(
                Notification.Action.Builder(null, "Arrêter", stop).build()
            )
            .build()
    }

    companion object {
        private const val CHANNEL_ID = "perimeter.protection"
        private const val NOTIFICATION_ID = 1
        private const val ACTION_STOP = "com.hakille.perimeter.action.STOP"

        /** Branché par le ViewModel : l'action « Arrêter » de la notification. */
        var onStopRequested: (() -> Unit)? = null

        /**
         * Démarre le maintien en vie. `false` si Android refuse (à appeler
         * depuis le premier plan, juste après l'activation par l'utilisateur).
         */
        fun start(context: Context): Boolean = try {
            ContextCompat.startForegroundService(
                context, Intent(context, PerimeterBleService::class.java)
            )
            true
        } catch (_: Exception) {
            // ForegroundServiceStartNotAllowedException (API 31+),
            // SecurityException (type/permission) : émission sans maintien.
            false
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, PerimeterBleService::class.java))
        }
    }
}
