/* Waraq update control for web pages and C# shells (the egui twin is waraq-save-prompt::controls::update_icon).
   Three states, one drawing:
     idle      grey arrow in a ring: nothing to do (click = check now)
     checking  a true spinner (a ring turning), not clickable until it finishes
     ready     blue disc with a white arrow, and a small corner count when more than one update is ready (click = update)
   Use:
     var u = WaraqUpdate.mount(container, { lang: 'ar', state: 'idle', onClick: function (state) { ... } });
     u.set({ state: 'checking' });  u.set({ state: 'ready', count: 2 });
   Works with or without the page's own theme: it reads data-theme="dark" on <html> or prefers-color-scheme. */
(function (root) {
  'use strict';
  var W = {
    ar: { idle: 'لا توجد تحديثات. تحقق الآن', checking: 'جارٍ التحقق من التحديثات', ready: 'يتوفر تحديث', readyN: 'تتوفر تحديثات: ' },
    en: { idle: 'No updates. Check now', checking: 'Checking for updates', ready: 'Update available', readyN: 'Updates available: ' }
  };
  var CSS = '.wu{all:unset;box-sizing:border-box;position:relative;display:inline-grid;place-items:center;width:32px;height:32px;border-radius:8px;cursor:pointer;color:var(--wu-grey)}' +
    '.wu:hover{background:var(--wu-hover)}.wu:focus-visible{outline:2px solid var(--wu-blue);outline-offset:1px}' +
    '.wu[data-state=ready]{color:var(--wu-blue)}.wu[data-state=checking]{cursor:default}' +
    '.wu svg{width:22px;height:22px;display:block}.wu[data-state=checking] svg{animation:wu-spin .9s linear infinite}' +
    '.wu b{position:absolute;top:1px;inset-inline-end:1px;min-width:15px;height:15px;padding:0 3px;border-radius:8px;background:#fff;color:var(--wu-blue);border:1.5px solid var(--wu-blue);font:700 9px/12px "IBM Plex Sans Arabic","IBM Plex Sans","Segoe UI",sans-serif;text-align:center;box-sizing:border-box}' +
    '@keyframes wu-spin{to{transform:rotate(360deg)}}';
  var ARROW = '<path d="M12 6.5v8M8.2 11.2L12 15l3.8-3.8M8 18.2h8" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>';
  function art(state) {
    if (state === 'ready') return '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10.5" fill="currentColor"/>' + ARROW.replace(/currentColor/g, '#fff') + '</svg>';
    if (state === 'checking') return '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2.5a9.5 9.5 0 1 1-9.5 9.5" fill="none" stroke="var(--wu-blue)" stroke-width="2.4" stroke-linecap="round"/></svg>';
    return '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9.5" fill="none" stroke="currentColor" stroke-width="2"/>' + ARROW + '</svg>';
  }
  function dark() { var d = document.documentElement.getAttribute('data-theme'); if (d) return d === 'dark'; return !!(window.matchMedia && matchMedia('(prefers-color-scheme: dark)').matches); }
  function ensureCss() {
    if (document.getElementById('waraq-update-css')) return;
    var s = document.createElement('style'); s.id = 'waraq-update-css'; s.textContent = CSS; (document.head || document.documentElement).appendChild(s);
  }
  function mount(container, opt) {
    opt = opt || {}; ensureCss();
    var btn = document.createElement('button'); btn.type = 'button'; btn.className = 'wu';
    var st = { state: opt.state || 'idle', count: opt.count || 0, lang: opt.lang || ((document.documentElement.lang || '').toLowerCase().indexOf('ar') === 0 ? 'ar' : 'en') };
    function paint() {
      var d = dark(), L = W[st.lang] || W.en;
      btn.style.setProperty('--wu-grey', d ? '#a3abc0' : '#6b7280'); btn.style.setProperty('--wu-blue', d ? '#5aa9fa' : '#1473e6'); btn.style.setProperty('--wu-hover', d ? '#212736' : '#ebebeb');
      btn.setAttribute('data-state', st.state);
      var name = st.state === 'ready' ? (st.count > 1 ? L.readyN + st.count : L.ready) : L[st.state];
      btn.setAttribute('aria-label', name); btn.title = name; btn.setAttribute('aria-busy', st.state === 'checking' ? 'true' : 'false');
      btn.innerHTML = art(st.state) + (st.state === 'ready' && st.count > 1 ? '<b>' + (st.count > 9 ? '9+' : st.count) + '</b>' : '');
    }
    btn.addEventListener('click', function () { if (st.state !== 'checking' && opt.onClick) opt.onClick(st.state); });
    container.appendChild(btn); paint();
    return { element: btn, set: function (o) { for (var k in o) st[k] = o[k]; paint(); } };
  }
  root.WaraqUpdate = { mount: mount };
})(window);
