package de.fotothek.app

// App-Symbol wählen (Einstellungen › App-Symbol, nur auf dem Handy).
// Jedes Symbol ist ein eigener „Eingang“ (activity-alias) in AndroidManifest.xml; eingeschaltet ist immer genau einer.
// Aufgerufen aus Rust (src-tauri/src/app_symbol.rs).

import android.app.Activity
import android.content.ComponentName
import android.content.pm.PackageManager
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class SymbolWahl {
  var name: String = ""
}

@TauriPlugin
class SymbolPlugin(private val activity: Activity) : Plugin(activity) {
  /** Namen wie in AndroidManifest.xml (`.Symbol<Name>`); der erste ist der Standard. */
  private val namen = listOf("Sofortbild", "Fotostapel")

  private fun eingang(name: String) = ComponentName(activity.packageName, "${activity.packageName}.Symbol$name")

  private fun eingeschaltet(name: String): Boolean =
    when (activity.packageManager.getComponentEnabledSetting(eingang(name))) {
      PackageManager.COMPONENT_ENABLED_STATE_ENABLED -> true
      PackageManager.COMPONENT_ENABLED_STATE_DEFAULT -> name == namen.first()
      else -> false
    }

  @Command
  fun lesen(invoke: Invoke) {
    val ret = JSObject()
    ret.put("name", namen.firstOrNull { eingeschaltet(it) } ?: namen.first())
    invoke.resolve(ret)
  }

  @Command
  fun setzen(invoke: Invoke) {
    val wahl = invoke.parseArgs(SymbolWahl::class.java)
    if (wahl.name !in namen) {
      invoke.reject("Unbekanntes Symbol: ${wahl.name}")
      return
    }
    val pm = activity.packageManager
    // Erst das neue einschalten, dann die anderen aus – so gibt es nie einen Moment ganz ohne Symbol.
    pm.setComponentEnabledSetting(eingang(wahl.name), PackageManager.COMPONENT_ENABLED_STATE_ENABLED, PackageManager.DONT_KILL_APP)
    for (n in namen) {
      if (n != wahl.name) {
        pm.setComponentEnabledSetting(eingang(n), PackageManager.COMPONENT_ENABLED_STATE_DISABLED, PackageManager.DONT_KILL_APP)
      }
    }
    invoke.resolve()
  }
}
