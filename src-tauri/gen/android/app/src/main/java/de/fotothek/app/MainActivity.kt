package de.fotothek.app

import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private var webView: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    // Die Fotothek zeichnet bis an den Rand; Uhrzeit-Leiste, Kamera-Aussparung und Gestenleiste
    // hält die Oberfläche selbst frei (CSS env(safe-area-inset-…)).
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)

    // Bildschirmtastatur: Platz unten freihalten, damit Eingabefelder sichtbar bleiben.
    // Die WebView bekommt die Tastatur danach nicht noch einmal gemeldet (sonst doppelt).
    val inhalt = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(inhalt) { v, insets ->
      val tastatur = insets.getInsets(WindowInsetsCompat.Type.ime()).bottom
      val leiste = insets.getInsets(WindowInsetsCompat.Type.navigationBars()).bottom
      v.setPadding(0, 0, 0, maxOf(0, tastatur - leiste))
      WindowInsetsCompat.Builder(insets).setInsets(WindowInsetsCompat.Type.ime(), Insets.NONE).build()
    }

    // Zurück-Taste wie Esc: Die Oberfläche schließt Fenster, beendet die Auswahl oder geht eine Ebene zurück
    // (window.fotothekZurueck in App.svelte). Gibt es nichts mehr zu schließen, geht die App in den Hintergrund.
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        val wv = webView
        if (wv == null) {
          moveTaskToBack(true)
          return
        }
        wv.evaluateJavascript("(window.fotothekZurueck ? window.fotothekZurueck() : false)") { ergebnis ->
          if (ergebnis != "true") moveTaskToBack(true)
        }
      }
    })
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    this.webView = webView
  }
}
