/*
 * Shows the update page in index.html when the webview is older than the browser baseline: Chrome 111 and Safari 16.4
 * (ADR-0010 Decision 4). The app's own code may not even parse there, so this file is a classic script that Vite copies
 * as it is, in ES5, which ESLint checks.
 *
 * Each test is a feature that arrived with one side of the baseline. Move them together with `build.target` in
 * vite.config.ts.
 */
(function () {
  // Chrome 111 (Safari has had it since 16.2)
  var chrome111 = !!window.CSS && !!CSS.supports && CSS.supports("color", "color-mix(in srgb, red, blue)");
  // Safari 16.4 (Chrome has had it since 73)
  var safari164 = "adoptedStyleSheets" in document;
  if (chrome111 && safari164) return;

  document.getElementById("outdated").hidden = false;
  // The app may still start. Whatever it draws would be broken, so it stays hidden.
  document.getElementById("root").hidden = true;
})();
