// Runs before the first paint, so the page never flashes the wrong theme.
// It reads two preferences this site may keep in the browser (localStorage): the theme and the
// animations. Nothing is sent anywhere.
(function () {
  var root = document.documentElement;
  root.classList.add('js');
  try {
    var theme = localStorage.getItem('omsh-theme');
    if (theme === 'light' || theme === 'dark') root.setAttribute('data-theme', theme);
    if (localStorage.getItem('omsh-motion') === 'off') root.setAttribute('data-motion', 'off');
  } catch (e) { /* storage is blocked: the system theme and the animations stay as they are */ }
})();
