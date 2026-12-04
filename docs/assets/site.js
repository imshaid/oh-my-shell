/* Oh My Shell documentation site: the one script of every page.
   It adds, on top of pages that already work without it: the theme and animation choices, search,
   the keyboard shortcuts, the terminal player, the copy buttons, the reading bar and the menu on
   a phone. It talks to no server. It keeps three preferences in this browser's localStorage, and
   only when you change them: omsh-theme, omsh-motion and omsh-speed. */
(function () {
  'use strict';
  var doc = document;
  var root = doc.documentElement;
  var KEYS = { theme: 'omsh-theme', motion: 'omsh-motion', speed: 'omsh-speed' };
  var SPEEDS = [0.5, 1, 2, 4];
  var THEMES = ['auto', 'light', 'dark'];
  var THEME_NAMES = { auto: 'Auto', light: 'Light', dark: 'Dark' };
  // The header button shows one icon for each state (system, light, dark) and says in words what
  // the state is and what a click does.
  var THEME_LABELS = {
    auto: 'Theme: system. Switch to light.',
    light: 'Theme: light. Switch to dark.',
    dark: 'Theme: dark. Switch to system.'
  };

  /* ---- small helpers ---- */
  function $(selector, from) { return (from || doc).querySelector(selector); }
  function $$(selector, from) { return [].slice.call((from || doc).querySelectorAll(selector)); }
  function el(name, className, text) {
    var node = doc.createElement(name);
    if (className) node.className = className;
    if (text != null) node.textContent = text;
    return node;
  }
  function stored(key) { try { return localStorage.getItem(key); } catch (e) { return null; } }
  function store(key, value) {
    try {
      if (value == null) localStorage.removeItem(key); else localStorage.setItem(key, value);
    } catch (e) { /* blocked storage: the choice lasts until the page is closed */ }
  }
  var reduced = window.matchMedia ? window.matchMedia('(prefers-reduced-motion: reduce)') : { matches: false };
  function motionOn() { return !reduced.matches && root.getAttribute('data-motion') !== 'off'; }
  function typing(target) {
    var tag = target && target.tagName;
    return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (target && target.isContentEditable);
  }
  function toast(message) {
    var old = $('.toast');
    if (old) old.remove();
    var node = el('div', 'toast', message);
    node.setAttribute('role', 'status');
    doc.body.appendChild(node);
    setTimeout(function () { node.remove(); }, 1800);
  }
  function copyText(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(text).then(function () { return true; }, function () { return legacyCopy(text); });
    }
    return Promise.resolve(legacyCopy(text));
  }
  function legacyCopy(text) {
    var area = el('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.opacity = '0';
    doc.body.appendChild(area);
    area.select();
    var ok = false;
    try { ok = doc.execCommand('copy'); } catch (e) { ok = false; }
    area.remove();
    return ok;
  }

  /* ---- theme, animations, replay speed ---- */
  function theme() { var t = stored(KEYS.theme); return t === 'light' || t === 'dark' ? t : 'auto'; }
  function setTheme(value) {
    if (value === 'auto') { root.removeAttribute('data-theme'); store(KEYS.theme, null); }
    else { root.setAttribute('data-theme', value); store(KEYS.theme, value); }
    refresh();
  }
  function cycleTheme() { setTheme(THEMES[(THEMES.indexOf(theme()) + 1) % THEMES.length]); }
  function setMotion(on) {
    if (on) { root.removeAttribute('data-motion'); store(KEYS.motion, null); }
    else { root.setAttribute('data-motion', 'off'); store(KEYS.motion, 'off'); }
    refresh();
  }
  function speed() { var s = parseFloat(stored(KEYS.speed)); return SPEEDS.indexOf(s) >= 0 ? s : 1; }
  function setSpeed(value) { store(KEYS.speed, value === 1 ? null : String(value)); refresh(); }
  function cycleSpeed() { setSpeed(SPEEDS[(SPEEDS.indexOf(speed()) + 1) % SPEEDS.length]); }
  function speedLabel() { return speed() + '×'; }

  var themeButton = $('#theme-toggle');
  var prefs = $('#prefs');
  var prefButtons = {};
  function refresh() {
    if (themeButton) {
      themeButton.setAttribute('data-state', theme());
      themeButton.setAttribute('aria-label', THEME_LABELS[theme()]);
      themeButton.title = THEME_LABELS[theme()];
    }
    if (prefButtons.theme) prefButtons.theme.textContent = 'Theme: ' + THEME_NAMES[theme()];
    if (prefButtons.motion) {
      prefButtons.motion.textContent = 'Animations: ' + (reduced.matches ? 'off (system)' : motionOn() ? 'on' : 'off');
      prefButtons.motion.disabled = reduced.matches;
    }
    if (prefButtons.speed) prefButtons.speed.textContent = 'Replay speed: ' + speedLabel();
    terms.forEach(function (t) { t.showSpeed(); });
  }
  if (themeButton) { themeButton.hidden = false; themeButton.addEventListener('click', cycleTheme); }
  if (prefs) {
    prefs.appendChild(el('span', 'label', 'This site remembers'));
    [['theme', cycleTheme], ['motion', function () { setMotion(!motionOn()); }], ['speed', cycleSpeed]].forEach(function (pair) {
      var button = el('button', 'btn');
      button.type = 'button';
      button.addEventListener('click', pair[1]);
      prefs.appendChild(button);
      prefButtons[pair[0]] = button;
    });
  }

  /* ---- terminal windows ---- */
  var terms = [];
  var queue = [];
  var playing = null;

  function clip(node, n) {
    var kept = 0;
    [].slice.call(node.childNodes).forEach(function (child) {
      if (kept >= n) { node.removeChild(child); return; }
      if (child.nodeType === 3) {
        if (child.nodeValue.length > n - kept) child.nodeValue = child.nodeValue.slice(0, n - kept);
        kept += child.nodeValue.length;
      } else {
        kept += clip(child, n - kept);
      }
    });
    return kept;
  }

  function Term(figure) {
    var self = this;
    this.figure = figure;
    this.body = $('.tbody', figure);
    this.rows = $$('.r', this.body);
    this.rows.forEach(function (row) {
      var y = $('.y', row);
      if (y) { row._orig = y.cloneNode(true); row._len = y.textContent.length; }
    });
    this.commands = figure.getAttribute('data-cmds') || '';
    this.i = 0; this.typed = null; this.timer = null; this.paused = false; this.running = false; this.played = false;
    var bar = $('.tbar', figure);
    var ctl = el('div', 'tctl');
    this.buttons = {};
    [['pause', 'Pause', function () { self.togglePause(); }],
     ['speed', '', function () { cycleSpeed(); }],
     ['replay', 'Replay', function () { self.replay(); }],
     ['skip', 'Skip', function () { self.finish(); }],
     ['copy', 'Copy', function () { self.copy(); }]].forEach(function (spec) {
      if (spec[0] === 'copy' && !self.commands) return;
      var b = el('button', null, spec[1]);
      b.type = 'button';
      b.addEventListener('click', spec[2]);
      ctl.appendChild(b);
      self.buttons[spec[0]] = b;
    });
    this.buttons.pause.setAttribute('aria-label', 'Pause or resume the replay');
    this.buttons.speed.setAttribute('aria-label', 'Change the replay speed');
    this.buttons.replay.setAttribute('aria-label', 'Replay this terminal');
    this.buttons.skip.setAttribute('aria-label', 'Show the final screen');
    if (this.buttons.copy) this.buttons.copy.setAttribute('aria-label', 'Copy the commands typed in this terminal');
    this.loop = figure.classList.contains('loop');
    if (!this.loop) bar.appendChild(ctl);
    this.showSpeed();
    this.buttons.pause.disabled = true;
  }
  Term.prototype.showSpeed = function () { this.buttons.speed.textContent = speedLabel(); };
  Term.prototype.cancel = function () { clearTimeout(this.timer); this.timer = null; this.running = false; };
  Term.prototype.cursor = function (row) {
    var y = $('.y', row);
    if (!y) return;
    var old = $('.tcursor', y);
    if (old) old.remove();
    y.appendChild(el('span', 'tcursor'));
  };
  Term.prototype.setTyped = function (row, n) {
    var y = $('.y', row);
    if (!y) return;
    var fresh = row._orig.cloneNode(true);
    clip(fresh, n);
    y.innerHTML = '';
    while (fresh.firstChild) y.appendChild(fresh.firstChild);
    if (n < row._len) y.appendChild(el('span', 'tcursor'));
  };
  Term.prototype.hideAll = function () {
    var self = this;
    this.rows.forEach(function (row) { row.classList.add('pending'); if (row._orig) self.setTyped(row, 0); });
    var cursors = $$('.tcursor', this.body);
    cursors.forEach(function (c) { c.remove(); });
  };
  Term.prototype.showAll = function () {
    var self = this;
    this.rows.forEach(function (row) { row.classList.remove('pending'); if (row._orig) self.setTyped(row, row._len); });
  };
  Term.prototype.later = function (ms) {
    var self = this;
    this.timer = setTimeout(function () { self.tick(); }, ms / speed());
  };
  Term.prototype.tick = function () {
    if (this.paused || !this.running) return;
    if (this.i >= this.rows.length) { this.done(); return; }
    var row = this.rows[this.i];
    if (this.typed === null) {
      row.classList.remove('pending');
      if (row._orig) { this.typed = 0; this.setTyped(row, 0); this.later(260); return; }
      this.i += 1;
      var next = this.rows[this.i];
      this.later(next && next._orig ? 420 : 34);
      return;
    }
    this.typed += 1;
    this.setTyped(row, this.typed);
    if (this.typed >= row._len) {
      this.typed = null; this.i += 1;
      this.later(380);
    } else {
      this.later(34 + (row._orig.textContent.charCodeAt(this.typed) % 5) * 9);
    }
  };
  Term.prototype.done = function () {
    this.running = false; this.typed = null; this.paused = false;
    this.buttons.pause.disabled = true; this.buttons.pause.textContent = 'Pause';
    this.figure.classList.remove('playing');
    if (playing === this) { playing = null; next(); }
    if (this.loop) this.again(4500);
  };
  /* A quiet terminal on the cover plays again after a pause, while it is on screen. */
  Term.prototype.again = function (ms) {
    var self = this;
    clearTimeout(this.restart);
    this.restart = setTimeout(function () {
      if (!motionOn()) { self.finish(); return; }
      var r = self.figure.getBoundingClientRect();
      var seen = !document.hidden && r.bottom > 0 && r.top < window.innerHeight;
      if (seen && !self.running) self.replay(); else self.again(1500);
    }, ms);
  };
  Term.prototype.finish = function () {
    this.cancel(); this.showAll(); this.typed = null; this.i = this.rows.length; this.paused = false;
    this.buttons.pause.disabled = true; this.buttons.pause.textContent = 'Pause';
    this.figure.classList.remove('playing'); this.figure.classList.add('ready');
    clearTimeout(this.restart);
    if (playing === this) { playing = null; next(); }
  };
  Term.prototype.play = function () {
    this.cancel(); this.played = true; this.paused = false;
    this.figure.classList.add('ready');
    if (!motionOn()) { this.showAll(); return; }
    this.hideAll(); this.i = 0; this.typed = null; this.running = true;
    this.buttons.pause.disabled = false; this.buttons.pause.textContent = 'Pause';
    this.figure.classList.add('playing');
    this.later(300);
  };
  Term.prototype.replay = function () {
    var other = playing;
    queue = queue.filter(function (t) { return t !== this; }, this);
    playing = this;
    if (other && other !== this) other.finish();
    this.play();
    if (!this.running) { playing = null; next(); }
  };
  Term.prototype.togglePause = function () {
    if (!this.running) return;
    this.paused = !this.paused;
    this.buttons.pause.textContent = this.paused ? 'Play' : 'Pause';
    if (!this.paused) this.later(60);
  };
  Term.prototype.copy = function () {
    var button = this.buttons.copy;
    Promise.resolve(copyText(this.commands)).then(function (ok) {
      button.textContent = ok ? 'Copied' : 'Press Ctrl+C';
      button.classList.toggle('ok', ok);
      setTimeout(function () { button.textContent = 'Copy'; button.classList.remove('ok'); }, 1500);
    });
  };
  function next() {
    if (playing || !queue.length) return;
    playing = queue.shift();
    playing.play();
    if (!playing.running) { playing = null; next(); }
  }
  function startTerminals() {
    $$('figure.term').forEach(function (figure) {
      try {
        var t = new Term(figure);
        terms.push(t);
        if (motionOn()) t.hideAll();
        figure.classList.add('ready');
      } catch (e) {
        figure.classList.add('ready');
        $$('.r', figure).forEach(function (row) { row.classList.remove('pending'); });
      }
    });
    if (!terms.length) return;
    if (!('IntersectionObserver' in window)) { terms.forEach(function (t) { t.finish(); }); return; }
    var watcher = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (!entry.isIntersecting) return;
        var t = terms.filter(function (item) { return item.figure === entry.target; })[0];
        watcher.unobserve(entry.target);
        if (!t || t.played) return;
        if (!motionOn()) { t.finish(); return; }
        queue.push(t);
        next();
      });
    }, { threshold: 0.55 });
    terms.forEach(function (t) { watcher.observe(t.figure); });
  }
  function termInView() {
    var best = null, bestArea = 0, h = window.innerHeight;
    terms.forEach(function (t) {
      var r = t.figure.getBoundingClientRect();
      var area = Math.max(0, Math.min(r.bottom, h) - Math.max(r.top, 0));
      if (area > bestArea) { best = t; bestArea = area; }
    });
    return best;
  }

  /* ---- copy buttons on code blocks ---- */
  $$('pre.code').forEach(function (pre) {
    var text = pre.textContent.replace(/\n$/, '');
    var box = el('div', 'codebox');
    pre.parentNode.insertBefore(box, pre);
    box.appendChild(pre);
    var button = el('button', 'copy-code', 'Copy');
    button.type = 'button';
    button.setAttribute('aria-label', 'Copy this code');
    button.addEventListener('click', function () {
      Promise.resolve(copyText(text)).then(function (ok) {
        button.textContent = ok ? 'Copied' : 'Press Ctrl+C';
        button.classList.toggle('ok', ok);
        button.classList.toggle('fail', !ok);
        setTimeout(function () { button.textContent = 'Copy'; button.classList.remove('ok', 'fail'); }, 1500);
      });
    });
    box.appendChild(button);
  });

  /* ---- the install box on the cover ---- */
  var copy = $('#copy');
  if (copy) {
    var cmd = $('#cmd');
    copy.hidden = false;
    var flash = function (kind) {
      copy.classList.remove('ok', 'fail');
      copy.classList.add(kind);
      setTimeout(function () { copy.classList.remove('ok', 'fail'); }, 1800);
    };
    copy.addEventListener('click', function () {
      var text = cmd.childNodes[0].nodeValue;
      Promise.resolve(copyText(text)).then(function (ok) { flash(ok ? 'ok' : 'fail'); });
    });
  }

  /* ---- the side navigation opens with the current page in view ---- */
  var here = $('#sidebar a[aria-current=page]');
  if (here && here.scrollIntoView) {
    var side = $('#sidebar');
    if (side.scrollHeight > side.clientHeight) {
      side.scrollTop = Math.max(0, here.offsetTop - side.clientHeight / 2 + here.offsetHeight / 2);
    }
  }

  /* ---- the light that follows the pointer on the install box (mouse only, motion allowed) ---- */
  var wrap = $('#barwrap');
  var spot = $('#spot');
  var fine = window.matchMedia ? window.matchMedia('(hover: hover) and (pointer: fine)') : { matches: false };
  if (wrap && spot && fine.matches) {
    wrap.addEventListener('pointermove', function (e) {
      if (!motionOn()) return;
      var r = wrap.getBoundingClientRect();
      spot.style.setProperty('--mx', (e.clientX - r.left) + 'px');
      spot.style.setProperty('--my', (e.clientY - r.top) + 'px');
    });
  }

  /* ---- menu on a phone ---- */
  var navToggle = $('#nav-toggle');
  function navOpen(open) {
    doc.body.classList.toggle('nav-open', open);
    if (navToggle) navToggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    var scrim = $('.scrim');
    if (open && !scrim) {
      scrim = el('div', 'scrim');
      scrim.addEventListener('click', function () { navOpen(false); });
      doc.body.appendChild(scrim);
    } else if (!open && scrim) { scrim.remove(); }
  }
  if (navToggle && $('#sidebar')) {
    navToggle.hidden = false;
    navToggle.addEventListener('click', function () { navOpen(!doc.body.classList.contains('nav-open')); });
    $$('#sidebar a').forEach(function (a) { a.addEventListener('click', function () { navOpen(false); }); });
  }

  /* ---- reading bar, "on this page", sections ---- */
  var progress = $('#progress');
  var headings = $$('main h2[id], main h3[id]');
  var railLinks = $$('.rail a');
  var ticking = false;
  function onScroll() {
    ticking = false;
    var max = doc.documentElement.scrollHeight - window.innerHeight;
    if (progress) progress.style.width = (max > 0 ? Math.min(100, (window.scrollY / max) * 100) : 0) + '%';
    if (!railLinks.length) return;
    var current = null;
    headings.forEach(function (h) { if (h.getBoundingClientRect().top <= 100) current = h.id; });
    railLinks.forEach(function (a) { a.classList.toggle('on', a.getAttribute('href') === '#' + current); });
  }
  window.addEventListener('scroll', function () {
    if (!ticking) { ticking = true; requestAnimationFrame(onScroll); }
  }, { passive: true });
  onScroll();
  function jump(direction) {
    var top = window.scrollY;
    var target = null;
    var points = headings.map(function (h) { return { h: h, y: h.getBoundingClientRect().top + top }; });
    if (direction > 0) {
      target = points.filter(function (p) { return p.y > top + 90; })[0];
    } else {
      target = points.filter(function (p) { return p.y < top - 10; }).pop();
    }
    if (target) {
      window.scrollTo({ top: target.y - 72, behavior: motionOn() ? 'smooth' : 'auto' });
      history.replaceState(null, '', '#' + target.h.id);
    } else if (direction < 0) {
      window.scrollTo({ top: 0, behavior: motionOn() ? 'smooth' : 'auto' });
    }
  }

  /* ---- dialogs: search and shortcuts ---- */
  var open = null; // { close: function }
  function dialog(label) {
    var returnTo = doc.activeElement;
    var overlay = el('div', 'overlay');
    var box = el('div', 'dialog');
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-modal', 'true');
    box.setAttribute('aria-label', label);
    overlay.appendChild(box);
    overlay.addEventListener('mousedown', function (e) { if (e.target === overlay) close(); });
    doc.body.appendChild(overlay);
    function close() {
      overlay.remove(); open = null;
      if (returnTo && returnTo.focus) returnTo.focus();
    }
    open = { close: close, box: box };
    return open;
  }

  var indexState = 'idle'; // idle, loading, ready, failed
  var pendingQuery = null;
  function loadIndex(done) {
    if (indexState === 'ready') { done(); return; }
    if (indexState === 'failed') { done(); return; }
    pendingQuery = done;
    if (indexState === 'loading') return;
    indexState = 'loading';
    var script = doc.createElement('script');
    script.src = 'assets/search-index.js';
    script.onload = function () { indexState = 'ready'; if (pendingQuery) pendingQuery(); };
    script.onerror = function () { indexState = 'failed'; if (pendingQuery) pendingQuery(); };
    doc.head.appendChild(script);
  }
  function score(entry, tokens) {
    var title = entry.t.toLowerCase(), head = entry.h.toLowerCase(), text = entry.x.toLowerCase();
    var total = 0;
    for (var i = 0; i < tokens.length; i++) {
      var tok = tokens[i], here = 0;
      if (head.indexOf(tok) >= 0) here += head.indexOf(tok) === 0 ? 9 : 6;
      if (title.indexOf(tok) >= 0) here += 3;
      if (text.indexOf(tok) >= 0) here += 1;
      if (!here) return 0;
      total += here;
    }
    return total;
  }
  function snippet(entry, tokens) {
    var text = entry.x, low = text.toLowerCase(), at = -1;
    for (var i = 0; i < tokens.length && at < 0; i++) at = low.indexOf(tokens[i]);
    var from = Math.max(0, at - 40);
    var part = text.slice(from, from + 150);
    return (from > 0 ? '…' : '') + part + (from + 150 < text.length ? '…' : '');
  }
  function marked(target, text, tokens) {
    var low = text.toLowerCase(), pos = 0;
    while (pos < text.length) {
      var hit = -1, len = 0;
      for (var i = 0; i < tokens.length; i++) {
        var at = low.indexOf(tokens[i], pos);
        if (at >= 0 && (hit < 0 || at < hit)) { hit = at; len = tokens[i].length; }
      }
      if (hit < 0) break;
      if (hit > pos) target.appendChild(doc.createTextNode(text.slice(pos, hit)));
      target.appendChild(el('mark', null, text.slice(hit, hit + len)));
      pos = hit + len;
    }
    if (pos < text.length) target.appendChild(doc.createTextNode(text.slice(pos)));
  }
  function openSearch() {
    if (open) { open.close(); }
    var d = dialog('Search the documentation');
    var input = el('input', 'search-input');
    input.type = 'search';
    input.placeholder = 'Search the documentation';
    input.setAttribute('aria-label', 'Search the documentation');
    input.setAttribute('autocomplete', 'off');
    input.setAttribute('spellcheck', 'false');
    var list = el('ul', 'results');
    list.setAttribute('role', 'listbox');
    var foot = el('div', 'dialog-foot');
    foot.appendChild(el('span', null, '↑↓ choose'));
    foot.appendChild(el('span', null, 'Enter open'));
    foot.appendChild(el('span', null, 'Esc close'));
    d.box.appendChild(input); d.box.appendChild(list); d.box.appendChild(foot);
    var chosen = 0, links = [];
    function choose(n) {
      if (!links.length) return;
      chosen = (n + links.length) % links.length;
      links.forEach(function (a, i) { a.setAttribute('aria-selected', i === chosen ? 'true' : 'false'); });
      links[chosen].scrollIntoView({ block: 'nearest' });
    }
    function run() {
      list.innerHTML = ''; links = [];
      var query = input.value.trim().toLowerCase();
      if (!query) { list.appendChild(el('li', 'empty', 'Type to search every page.')); return; }
      if (indexState === 'failed' || !window.OMSH_INDEX) {
        list.appendChild(el('li', 'empty', indexState === 'loading' ? 'Loading…' : 'The search index could not be loaded.'));
        return;
      }
      var tokens = query.split(/\s+/);
      var found = [];
      window.OMSH_INDEX.forEach(function (entry) {
        var s = score(entry, tokens);
        if (s) found.push({ entry: entry, s: s });
      });
      found.sort(function (a, b) { return b.s - a.s; });
      found.slice(0, 12).forEach(function (hit, n) {
        var entry = hit.entry;
        var li = el('li');
        var a = el('a');
        a.href = entry.p + (entry.a ? '#' + entry.a : '');
        a.id = 'hit-' + n;
        a.setAttribute('role', 'option');
        var where = el('span', 'where', entry.t + (entry.h ? ' › ' + entry.h : ''));
        var what = el('span', 'what');
        marked(what, entry.h || entry.t, tokens);
        var snip = el('span', 'snip');
        marked(snip, snippet(entry, tokens), tokens);
        a.appendChild(where); a.appendChild(what); a.appendChild(snip);
        li.appendChild(a); list.appendChild(li); links.push(a);
      });
      if (!found.length) list.appendChild(el('li', 'empty', 'Nothing found for “' + input.value.trim() + '”.'));
      choose(0);
    }
    input.addEventListener('input', function () { loadIndex(run); run(); });
    input.addEventListener('keydown', function (e) {
      if (e.key === 'ArrowDown') { e.preventDefault(); choose(chosen + 1); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); choose(chosen - 1); }
      else if (e.key === 'Enter' && links[chosen]) { e.preventDefault(); links[chosen].click(); }
    });
    loadIndex(run);
    run();
    input.focus();
  }
  function openShortcuts() {
    if (open) { open.close(); }
    var d = dialog('Keyboard shortcuts');
    d.box.appendChild(el('h2', null, 'Keyboard shortcuts'));
    var list = el('dl', 'keys');
    [['/ or Ctrl+K', 'Search every page'], ['?', 'This list'], ['t', 'Change the theme: auto, light, dark'],
     ['j / k', 'Next / previous section'], ['r', 'Replay the terminal in view'], ['Esc', 'Close a window or the menu']
    ].forEach(function (pair) {
      var dt = el('dt');
      pair[0].split(' ').forEach(function (part, i) {
        // "/" first is the search key itself; between two keys it only separates them.
        if (part === 'or' || (part === '/' && i > 0)) dt.appendChild(doc.createTextNode(' ' + part + ' '));
        else dt.appendChild(el('kbd', null, part));
      });
      list.appendChild(dt); list.appendChild(el('dd', null, pair[1]));
    });
    d.box.appendChild(list);
    var close = el('button', 'btn', 'Close');
    close.type = 'button';
    close.addEventListener('click', d.close);
    var foot = el('div', 'dialog-foot');
    foot.appendChild(close);
    d.box.appendChild(foot);
    close.focus();
  }
  var searchButton = $('#search-open');
  if (searchButton) { searchButton.hidden = false; searchButton.addEventListener('click', openSearch); }

  doc.addEventListener('keydown', function (e) {
    if (e.key === 'Escape') {
      if (open) { open.close(); e.preventDefault(); }
      else if (doc.body.classList.contains('nav-open')) navOpen(false);
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); openSearch(); return; }
    if (e.ctrlKey || e.metaKey || e.altKey || typing(e.target) || open) return;
    switch (e.key) {
      case '/': e.preventDefault(); openSearch(); break;
      case '?': e.preventDefault(); openShortcuts(); break;
      case 't': cycleTheme(); break;
      case 'j': jump(1); break;
      case 'k': jump(-1); break;
      case 'r': { var inView = termInView(); if (inView) inView.replay(); break; }
      default: break;
    }
  });

  refresh();
  startTerminals();
})();
