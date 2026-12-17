/* Waraq account button and panel: injected by the shell into every program's page (WebView2 AddScriptToExecuteOnDocumentCreated), so every program has the same one.
   Talks to the shell's local server (port and token come from the page URL hash: #mail=<port>.<token>):
     GET  /accountinfo/<token>     -> { signedIn, name, email, plan: pro|reader|owner, expires, owner, product }
     POST /signout/<token>         -> signs out of every Waraq program on this PC (account.json + every licence-*.json except owner copies)
     POST /manageaccount/<token>   -> opens Waraq Hub, or waraqapps.com/account when the Hub is not installed
     POST /activate/<token>        -> the native sign-in screen
   Placement: a fixed round avatar in the inline-end corner of the title bar. A program can move it with window.waraqAccount = { top, end, size } before this runs, or hide it with { hidden: true }; { quiet: false } removes the small trial line (programs that already show their own edition pill, like PDFWaraq). */
(function () {
  if (window.__waraqAccount) return; window.__waraqAccount = true;
  /* Shells inject this before the page exists (document.documentElement and body are still null): nothing below runs until the document is parsed. */
  function boot() {
  var m = /#mail=(\d+)\.([0-9a-f]+)/.exec(location.hash || ''); if (!m) return;
  var base = 'http://127.0.0.1:' + m[1], tk = m[2];
  var opt = window.waraqAccount || {}; if (opt.hidden) return;
  var APPS = { pdf: ['PDFWaraq', 'وثائق ورق'], write: ['WriteWaraq', 'مستندات ورق'], sheets: ['SheetsWaraq', 'جداول ورق'], slides: ['SlidesWaraq', 'عروض ورق'], mail: ['MailWaraq', 'بريد ورق'], meet: ['MeetWaraq', 'اجتماعات ورق'] };
  var T = {
    en: { plan: 'Plan for', pro: 'Pro', reader: 'Reader', owner: 'Owner', trial: '1-week trial', gift: '3-month gift', tq: '1-week trial', after: 'After the week, rate the app and get 3 extra months', today: 'Ends today', left1: '1 day left', leftN: ' days left', until: 'until', all: 'Signed in on all Waraq programs', manage: 'Manage account', out: 'Sign out', inn: 'Sign in', sub: 'Sign in once and every Waraq program opens signed in.', ca: 'Cancel', cfs: ' and all Waraq programs will stop on this device until you sign in again.', label: 'Account', dleft: 'Days left', unl: 'Unlimited' },
    ar: { plan: 'الخطة في', pro: 'احترافية', reader: 'Reader', owner: 'المالك', trial: 'أسبوع تجربة', gift: 'هدية 3 أشهر', tq: 'أسبوع تجربة', after: 'بعد الأسبوع قيّم البرنامج وتحصل على 3 أشهر إضافية', today: 'ينتهي اليوم', left1: 'بقي يوم', left2: 'بقي يومان', until: 'حتى', all: 'مسجّل الدخول في كل برامج ورق', manage: 'إدارة الحساب', out: 'تسجيل الخروج', inn: 'تسجيل الدخول', sub: 'سجّل دخولك مرة واحدة وتفتح كل برامج ورق مسجَّلة.', ca: 'إلغاء', cfs: ' وكل برامج ورق على هذا الجهاز حتى تدخل مرة أخرى.', label: 'الحساب', dleft: 'الأيام المتبقية', unl: 'غير محدود' }
  };
  var ar = (document.documentElement.lang || navigator.language || '').toLowerCase().indexOf('ar') === 0; if (opt.lang) ar = opt.lang === 'ar';
  var L = ar ? T.ar : T.en, info = null, open = false, confirming = false;
  function api(path, post) { return fetch(base + '/' + path + '/' + tk, post ? { method: 'POST', body: '{}', headers: { 'Content-Type': 'text/plain' } } : undefined).then(function (r) { return r.json(); }); }
  function esc(s) { return String(s == null ? '' : s).replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; }); }
  function initials(n, e) { var s = (n || e || '?').trim().split(/\s+/); var a = s[0] ? Array.from(s[0])[0] : '?'; var b = s.length > 1 ? Array.from(s[s.length - 1])[0] : ''; if (/[\u0600-\u06FF]/.test(a)) return a; /* Arabic: one letter, two joined letters read as a word fragment */ return (a + b).toUpperCase(); }
  function dark() { var d = document.documentElement.getAttribute('data-theme'); if (d) return d === 'dark'; return window.matchMedia && matchMedia('(prefers-color-scheme: dark)').matches; }
  function fmt(d) { try { return new Date(d + 'T00:00:00Z').toLocaleDateString(ar ? 'ar-u-ca-gregory-nu-latn' : 'en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' }); } catch (e) { return d; } }
  var TOTAL = { trial: 7, gift: 91, '6m': 183, '1y': 365 };
  function leftTxt(d) { if (d <= 0) return L.today; if (d === 1) return L.left1; if (!ar) return d + L.leftN; if (d === 2) return L.left2; return 'بقي ' + d + (d <= 10 ? ' أيام' : ' يومًا'); }
  var host = document.createElement('div'); host.id = 'waraq-account-host'; host.style.cssText = 'all:initial;position:fixed;z-index:' + (opt.z != null ? opt.z : 'var(--waraq-account-z,40)') + ';font:14px "IBM Plex Sans Arabic","IBM Plex Sans","Segoe UI",Tahoma,sans-serif;top:' + (opt.top != null ? opt.top : 5) + 'px;' + (ar ? 'left' : 'right') + ':' + (opt.end != null ? opt.end : 10) + 'px';
  var root = host.attachShadow({ mode: 'open' });
  function render() {
    if (!info) { root.innerHTML = ''; return; }
    var dk = dark(), c = dk ? { bg: '#171b26', line: '#262c3a', ink: '#e6e9f2', mute: '#a3abc0', hover: '#212736', danger: '#ff7b72', blue: '#5aa9fa', ok: '#7fd49a', okbg: '#173326' } : { bg: '#ffffff', line: '#e1e1e1', ink: '#2c2c2c', mute: '#5e5e5e', hover: '#ebebeb', danger: '#b3191f', blue: '#1473e6', ok: '#1e6b3a', okbg: '#e1f2e6' };
    var app = (APPS[info.product] || APPS.pdf)[ar ? 1 : 0], size = opt.size || 28;
    var pl = info.plan, timed = TOTAL[pl] && info.days != null && info.days >= 0, until = info.expires ? ' · ' + L.until + ' ' + fmt(info.expires) : '';
    var plan = pl === 'owner' ? L.owner : pl === 'reader' ? L.reader : pl === 'trial' ? L.trial : pl === 'gift' ? L.gift : L.pro;
    var red = timed && info.days <= 2, pct = timed ? Math.max(4, Math.min(100, Math.round(info.days / TOTAL[pl] * 100))) : 0;
    /* «الأيام المتبقية»: days to this product's end date in the saved token, the date in brackets; the owner plan is never locked out */
    var dval = pl === 'owner' ? L.unl : (pl !== 'reader' && info.days != null) ? Math.max(0, info.days) + (info.expires ? ' (' + fmt(info.expires) + ')' : '') : '';
    var daysHtml = (dval !== '' ? '<div class="dr' + (red || (pl !== 'owner' && info.days != null && info.days <= 2) ? ' red' : '') + '"><span>' + esc(L.dleft) + '</span><b>' + esc(dval) + '</b></div>' : '') + (timed ? '<div class="bar"><i style="width:' + pct + '%"></i></div>' : '');
    var afterHtml = pl === 'trial' ? '<p class="cap">' + esc(L.after) + '</p>' : '';
    var quiet = (opt.quiet !== false && pl === 'trial' && timed) ? '<span class="q' + (red ? ' red' : '') + '">' + esc(L.tq + ' · ' + leftTxt(info.days)) + '</span>' : '';
    var css = ':host{font:14px "IBM Plex Sans Arabic","IBM Plex Sans","Segoe UI",Tahoma,sans-serif;color:' + c.ink + '}*{box-sizing:border-box}button{font:inherit;color:inherit;cursor:pointer}' +
      '.av{width:' + size + 'px;height:' + size + 'px;border-radius:50%;border:2px solid ' + c.bg + ';outline:1px solid ' + c.line + ';background:' + c.blue + ';color:#fff;font-size:12px;font-weight:700;display:grid;place-items:center;padding:0}.av.out{background:transparent;color:' + c.mute + ';outline:1px dashed ' + c.mute + '}.av:focus-visible{outline:2px solid ' + c.blue + ';outline-offset:2px}' +
      '.pn{position:absolute;top:' + (size + 6) + 'px;' + (ar ? 'left' : 'right') + ':0;width:290px;background:' + c.bg + ';border:1px solid ' + c.line + ';border-radius:10px;box-shadow:0 8px 24px rgba(0,0,0,.25);padding:14px;direction:' + (ar ? 'rtl' : 'ltr') + ';text-align:start}' +
      '.who{display:flex;gap:10px;align-items:center;margin-bottom:10px}.who .av{width:40px;height:40px;font-size:15px;flex:none}.who>div:last-child{min-width:0;flex:1}.who b,.who span{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.who span{color:' + c.mute + ';font-size:12px}' +
      '.top{display:flex;align-items:center;gap:8px;flex-direction:' + (ar ? 'row-reverse' : 'row') + '}.q{font-size:12px;color:' + c.mute + ';white-space:nowrap}.q.red,.dl.red{color:' + c.danger + '}.dl{font-size:12px;margin-top:6px;color:' + c.mute + '}.bar{height:4px;border-radius:2px;background:' + c.line + ';margin-top:4px;overflow:hidden}.bar i{display:block;height:100%;background:' + c.blue + '}.dl.red+.bar i,.dr.red+.bar i{background:' + c.danger + '}.dr{display:flex;justify-content:space-between;gap:8px;font-size:12px;margin-top:6px;color:' + c.mute + '}.dr b{color:' + c.ink + ';font-weight:600}.dr.red,.dr.red b{color:' + c.danger + '}.plan{padding:8px 10px;border:1px solid ' + c.line + ';border-radius:8px;margin-bottom:10px}.cap{color:' + c.mute + ';font-size:12px;margin:0 0 6px}.plan .cap{margin:0 0 2px}' +
      '.b{display:block;width:100%;text-align:start;padding:9px 10px;border-radius:8px;border:0;background:transparent}.b:hover{background:' + c.hover + '}.b.out{color:' + c.danger + '}.b.pri{background:#d31510;color:#fff;text-align:center;font-weight:700}hr{border:0;border-top:1px solid ' + c.line + ';margin:8px 0}' +
      '.cf{position:fixed;inset:0;background:rgba(0,0,0,.45);display:grid;place-items:center;z-index:1}.cf>div{background:' + c.bg + ';border-radius:10px;padding:16px;width:300px;direction:' + (ar ? 'rtl' : 'ltr') + ';box-shadow:0 8px 24px rgba(0,0,0,.35)}.cf p{margin:0 0 12px}.row{display:flex;gap:8px}.row .b{text-align:center;border:1px solid ' + c.line + ';flex:1;width:auto}.row .b.pri{border:0}';
    var inn = info.signedIn, ini = initials(info.name, info.email), h = '<style>' + css + '</style><div class="top">' + (inn ? quiet : '') + '<button class="av ' + (inn ? '' : 'out') + '" id="b" aria-label="' + esc(L.label) + '" aria-expanded="' + open + '">' + (inn ? esc(ini) : '&#128100;') + '</button></div>';
    if (open) {
      h += '<div class="pn" role="dialog" aria-label="' + esc(L.label) + '">';
      if (inn) {
        h += '<div class="who"><div class="av">' + esc(ini) + '</div><div><b title="' + esc(info.name || info.email) + '">' + esc(info.name || info.email) + '</b><span title="' + esc(info.email) + '">' + esc(info.email) + '</span></div></div><div class="plan"><div class="cap">' + esc(L.plan + ' ' + app) + '</div>' + esc(plan) + daysHtml + '</div>' + afterHtml +
          '<p class="cap">' + esc(L.all) + '</p><button class="b" id="mg">' + esc(L.manage) + '</button>' + (info.owner ? '' : '<hr><button class="b out" id="so">' + esc(L.out) + '</button>');
      } else h += '<p><b>' + esc(app) + '</b></p><p class="cap">' + esc(L.sub) + '</p><button class="b pri" id="si">' + esc(L.inn) + '</button>';
      h += '</div>';
    }
    if (confirming) h += '<div class="cf"><div role="alertdialog"><p>' + esc(app + L.cfs) + '</p><div class="row"><button class="b" id="no">' + esc(L.ca) + '</button><button class="b pri" id="yes">' + esc(L.out) + '</button></div></div></div>';
    root.innerHTML = h; var q = function (id) { return root.getElementById(id); };
    q('b').onclick = function (e) { e.stopPropagation(); open = !open; confirming = false; render(); };
    if (q('mg')) q('mg').onclick = function () { open = false; render(); api('manageaccount', true); };
    if (q('si')) q('si').onclick = function () { open = false; render(); api('activate', true).then(load); };
    if (q('so')) q('so').onclick = function () { confirming = true; render(); };
    if (q('no')) q('no').onclick = function () { confirming = false; render(); };
    if (q('yes')) q('yes').onclick = function () { confirming = false; open = false; api('signout', true).then(function (r) { info = r; render(); }); };
  }
  function load() { return api('accountinfo').then(function (r) { info = r; render(); }).catch(function () { }); }
  document.addEventListener('click', function () { if (open && !confirming) { open = false; render(); } });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && (open || confirming)) { open = false; confirming = false; render(); } });
  window.addEventListener('waraq-licence-changed', load);
  function mount() { if (!document.body || document.getElementById('waraq-account-host')) return; document.body.appendChild(host); load(); }
  mount();
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot); else boot();
})();
