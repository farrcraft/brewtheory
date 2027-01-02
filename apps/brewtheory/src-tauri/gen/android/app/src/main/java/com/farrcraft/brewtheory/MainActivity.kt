package com.farrcraft.brewtheory

import android.content.res.Configuration
import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsCompat.Type
import androidx.webkit.WebViewCompat

/** The first WebView that tells a page in full screen about the system's bars and the keyboard. */
private const val FIRST_WEBVIEW_WITH_INSETS = 139

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    if (webViewVersion() < FIRST_WEBVIEW_WITH_INSETS) keepClearOfSystem(findViewById(android.R.id.content))
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    // The manifest keeps the activity when the appearance changes, so what shows behind the bars has to follow it here.
    window.setBackgroundDrawableResource(R.color.ground)
  }

  /** The major version, or the newest there could be if it can't be read. */
  private fun webViewVersion(): Int =
    WebViewCompat.getCurrentWebViewPackage(this)?.versionName?.substringBefore('.')?.toIntOrNull() ?: Int.MAX_VALUE

  /**
   * Keeps the webview out from under the system's bars and the keyboard. The page does this itself (base.css, display.ts), but
   * an older WebView that we support (ADR-0010 Decision 4) doesn't tell it about them.
   * https://developer.android.com/develop/ui/views/layout/webapps/understand-window-insets
   */
  private fun keepClearOfSystem(content: View) {
    val types = Type.systemBars() or Type.displayCutout() or Type.ime()
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val covered = insets.getInsets(types)
      view.setPadding(covered.left, covered.top, covered.right, covered.bottom)
      WindowInsetsCompat.Builder(insets).setInsets(types, Insets.NONE).build()
    }
  }
}
