package com.farrcraft.brewtheory

import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsCompat.Type

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    makeRoomForKeyboard(findViewById(android.R.id.content))
  }

  /**
   * Ends the webview above the on-screen keyboard. In an app that draws edge to edge, only newer WebViews tell the page about
   * the keyboard. Older ones that we support (ADR-0010 Decision 4) let it cover the field that the brewer types in.
   */
  private fun makeRoomForKeyboard(content: View) {
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val keyboard = insets.getInsets(Type.ime()).bottom
      view.setPadding(0, 0, 0, keyboard)
      if (keyboard == 0) {
        insets
      } else {
        // The webview no longer reaches the keyboard, or the navigation bar below it.
        val bar = insets.getInsets(Type.navigationBars())
        WindowInsetsCompat.Builder(insets)
          .setInsets(Type.ime(), Insets.NONE)
          .setInsets(Type.navigationBars(), Insets.of(bar.left, bar.top, bar.right, 0))
          .build()
      }
    }
  }
}
