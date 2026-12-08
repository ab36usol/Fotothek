package de.fotothek.app

// Fotos auf dem Handy (nur Android): Erlaubnis erfragen und die Ordner mit Fotos auflisten.
// Die Fotothek LIEST die Fotos nur an Ort und Stelle (src-tauri/src/an_ort.rs) – sie verändert,
// verschiebt oder löscht dort nie etwas. Darum gibt es hier nur Lese-Erlaubnisse.
// Aufgerufen aus Rust (src-tauri/src/handy.rs).

import android.Manifest
import android.app.Activity
import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintManager
import android.webkit.WebView
import android.provider.MediaStore
import android.provider.Settings
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class TeilenAuftrag {
  /** Fertige Kopien im Teilen-Ordner der App (Cache/teilen) */
  var dateien: Array<String> = arrayOf()
  var titel: String = ""
}

@InvokeArg
class DruckAuftrag {
  var titel: String = ""
}

@InvokeArg
class VollbildWahl {
  var an: Boolean = false
}

@TauriPlugin(
  permissions = [
    // Android 13 und neuer: Fotos und Videos getrennt; ab Android 14 kann man auch nur einzelne Fotos freigeben.
    // ACCESS_MEDIA_LOCATION: sonst entfernt Android die Aufnahmeorte (für die Karte) aus den Fotos.
    Permission(
      strings = [
        Manifest.permission.READ_MEDIA_IMAGES,
        Manifest.permission.READ_MEDIA_VIDEO,
        Manifest.permission.READ_MEDIA_VISUAL_USER_SELECTED,
        Manifest.permission.ACCESS_MEDIA_LOCATION,
      ],
      alias = "fotos"
    ),
    // Ältere Handys (bis Android 12)
    Permission(strings = [Manifest.permission.READ_EXTERNAL_STORAGE, Manifest.permission.ACCESS_MEDIA_LOCATION], alias = "fotosAlt"),
  ]
)
class FotosPlugin(private val activity: Activity) : Plugin(activity) {
  private fun hat(erlaubnis: String) = ContextCompat.checkSelfPermission(activity, erlaubnis) == PackageManager.PERMISSION_GRANTED

  /** "alle", "teilweise" (nur ausgewählte Fotos freigegeben) oder "keine" */
  private fun zustand(): String =
    when {
      Build.VERSION.SDK_INT >= 33 && hat(Manifest.permission.READ_MEDIA_IMAGES) && hat(Manifest.permission.READ_MEDIA_VIDEO) -> "alle"
      Build.VERSION.SDK_INT >= 33 && hat(Manifest.permission.READ_MEDIA_IMAGES) -> "teilweise"
      Build.VERSION.SDK_INT >= 34 && hat(Manifest.permission.READ_MEDIA_VISUAL_USER_SELECTED) -> "teilweise"
      Build.VERSION.SDK_INT < 33 && hat(Manifest.permission.READ_EXTERNAL_STORAGE) -> "alle"
      else -> "keine"
    }

  private fun antwort(invoke: Invoke) {
    val ret = JSObject()
    ret.put("erlaubnis", zustand())
    invoke.resolve(ret)
  }

  @Command
  fun erlaubnis(invoke: Invoke) = antwort(invoke)

  @Command
  fun erfragen(invoke: Invoke) {
    if (zustand() == "alle") {
      antwort(invoke)
      return
    }
    requestPermissionForAlias(if (Build.VERSION.SDK_INT >= 33) "fotos" else "fotosAlt", invoke, "nachErfragen")
  }

  @PermissionCallback
  private fun nachErfragen(invoke: Invoke) = antwort(invoke)

  /** Lehnt man zweimal ab, fragt Android nicht mehr – dann hilft nur die Seite der App in den Handy-Einstellungen. */
  @Command
  fun einstellungenOeffnen(invoke: Invoke) {
    val absicht = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", activity.packageName, null))
    absicht.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    activity.startActivity(absicht)
    invoke.resolve()
  }

  /**
   * Vollbild für Großansicht und Diashow: Uhrzeit-Leiste und Gestenleiste (der Strich unten) verschwinden,
   * das Foto bekommt den ganzen Bildschirm. Wischen vom Rand zeigt die Leisten kurz wieder.
   */
  @Command
  fun vollbild(invoke: Invoke) {
    val wahl = invoke.parseArgs(VollbildWahl::class.java)
    activity.runOnUiThread {
      val leisten = WindowCompat.getInsetsController(activity.window, activity.window.decorView)
      if (wahl.an) {
        leisten.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        leisten.hide(WindowInsetsCompat.Type.systemBars())
      } else {
        leisten.show(WindowInsetsCompat.Type.systemBars())
      }
      invoke.resolve()
    }
  }

  private var fenster: WebView? = null

  override fun load(webView: WebView) {
    fenster = webView
  }

  /**
   * Die vorbereiteten Druckseiten (DruckDialog.svelte, CSS für den Druck) mit dem Druckdienst von Android drucken –
   * wie `window.print()` am PC. Die Antwort kommt erst, wenn Android fertig ist (gedruckt oder abgebrochen), damit die
   * Seiten bis dahin stehen bleiben. Gedruckt wird über die Drucker, die auf dem Handy eingerichtet sind, oder als PDF.
   */
  @Command
  fun drucken(invoke: Invoke) {
    val a = invoke.parseArgs(DruckAuftrag::class.java)
    activity.runOnUiThread {
      val webView = fenster
      if (webView == null) {
        invoke.reject("Kein Fenster")
        return@runOnUiThread
      }
      val innen = webView.createPrintDocumentAdapter(a.titel)
      val adapter = object : PrintDocumentAdapter() {
        override fun onStart() = innen.onStart()
        override fun onLayout(
          alt: PrintAttributes?, neu: PrintAttributes?, abbruch: CancellationSignal?,
          antwort: LayoutResultCallback?, extras: Bundle?,
        ) = innen.onLayout(alt, neu, abbruch, antwort, extras)
        override fun onWrite(
          seiten: Array<out PageRange>?, ziel: ParcelFileDescriptor?, abbruch: CancellationSignal?, antwort: WriteResultCallback?,
        ) = innen.onWrite(seiten, ziel, abbruch, antwort)
        override fun onFinish() {
          innen.onFinish()
          invoke.resolve()
        }
      }
      try {
        val dienst = activity.getSystemService(Context.PRINT_SERVICE) as PrintManager
        dienst.print(a.titel, adapter, PrintAttributes.Builder().setMediaSize(PrintAttributes.MediaSize.ISO_A4).build())
      } catch (e: Exception) {
        invoke.reject(e.message ?: "Drucken nicht möglich")
      }
    }
  }

  /**
   * Kopien über „Teilen“ von Android weitergeben (WhatsApp, E-Mail, Drucken …). Die Fotothek selbst schickt nichts ab –
   * das macht die App, die der Nutzer wählt. Freigegeben werden nur Dateien im Teilen-Ordner der App (siehe file_paths.xml),
   * und nur zum Lesen.
   */
  @Command
  fun teilen(invoke: Invoke) {
    val a = invoke.parseArgs(TeilenAuftrag::class.java)
    val ordner = File(activity.cacheDir, "teilen").canonicalFile
    val dateien = a.dateien.map { File(it).canonicalFile }
    if (dateien.isEmpty() || dateien.any { !it.path.startsWith(ordner.path + File.separator) || !it.isFile }) {
      invoke.reject("Nur Dateien aus dem Teilen-Ordner")
      return
    }
    val adressen = ArrayList(dateien.map { FileProvider.getUriForFile(activity, activity.packageName + ".fileprovider", it) })
    val videos = dateien.count { it.extension.lowercase() in setOf("mp4", "mov") }
    val art = when (videos) {
      0 -> "image/*"
      dateien.size -> "video/*"
      else -> "*/*"
    }
    val absicht = if (adressen.size == 1) {
      Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, adressen[0])
    } else {
      Intent(Intent.ACTION_SEND_MULTIPLE).putParcelableArrayListExtra(Intent.EXTRA_STREAM, adressen)
    }
    absicht.type = art
    absicht.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    // Damit die gewählte App alle Dateien lesen darf (nicht nur die erste)
    absicht.clipData = ClipData.newRawUri("", adressen[0]).apply { adressen.drop(1).forEach { addItem(ClipData.Item(it)) } }
    activity.runOnUiThread {
      try {
        activity.startActivity(Intent.createChooser(absicht, a.titel))
        invoke.resolve()
      } catch (e: Exception) {
        invoke.reject(e.message ?: "Teilen nicht möglich")
      }
    }
  }

  /** Alle Ordner mit Fotos oder Videos: Pfad, Name und Anzahl (aus dem Foto-Verzeichnis von Android). */
  @Command
  fun ordner(invoke: Invoke) {
    val anzahl = HashMap<String, Int>()
    val namen = HashMap<String, String>()
    val spalten = arrayOf(MediaStore.MediaColumns.DATA, MediaStore.MediaColumns.BUCKET_DISPLAY_NAME)
    val quellen =
      listOf(
        MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
        MediaStore.Video.Media.EXTERNAL_CONTENT_URI,
      )
    for (quelle in quellen) {
      try {
        activity.contentResolver.query(quelle, spalten, null, null, null)?.use { c ->
          val iPfad = c.getColumnIndexOrThrow(MediaStore.MediaColumns.DATA)
          val iName = c.getColumnIndexOrThrow(MediaStore.MediaColumns.BUCKET_DISPLAY_NAME)
          while (c.moveToNext()) {
            val pfad = c.getString(iPfad) ?: continue
            val ordner = File(pfad).parent ?: continue
            anzahl[ordner] = (anzahl[ordner] ?: 0) + 1
            if (!namen.containsKey(ordner)) {
              namen[ordner] = c.getString(iName) ?: File(ordner).name
            }
          }
        }
      } catch (e: SecurityException) {
        // Ohne Erlaubnis: leere Liste
      }
    }
    val liste = JSArray()
    for ((pfad, n) in anzahl.entries.sortedByDescending { it.value }) {
      val o = JSObject()
      o.put("pfad", pfad)
      o.put("name", namen[pfad] ?: File(pfad).name)
      o.put("anzahl", n)
      liste.put(o)
    }
    val ret = JSObject()
    ret.put("ordner", liste)
    invoke.resolve(ret)
  }
}
