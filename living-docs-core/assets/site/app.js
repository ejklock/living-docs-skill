(function () {
  var data = window.LIVING_DOCS || [];
  var icons = window.LIVING_DOCS_ICONS || {};
  var S = window.LIVING_DOCS_STRINGS || { overview: 'Overview', none: 'No record found', names: {} };
  var TYPES = window.LIVING_DOCS_TYPES || [];
  var here = document.body.dataset.page;
  var nav = document.getElementById('nav');
  var input = document.getElementById('search');
  var list = document.getElementById('suggest');

  function remember(key, value) {
    try { localStorage.setItem(key, value); } catch (e) { /* storage may be blocked */ }
  }
  function icon(type) {
    var p = icons[type] || icons._default;
    return '<svg class="ico" viewBox="0 0 24 24" aria-hidden="true">' + p + '</svg>';
  }
  function esc(t) { return String(t).replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; }); }
  function slug(t) { return (t || 'records').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'records'; }

  function groups() {
    var out = TYPES.map(function (t) { return { type: t.type, page: t.page, statuses: [], count: 0 }; });
    data.forEach(function (r) {
      var g = out.find(function (x) { return x.type === r.type; });
      if (!g) { g = { type: r.type, page: r.page, statuses: [], count: 0 }; out.push(g); }
      g.count++;
      countStatus(g, r.status);
    });
    return out;
  }

  function countStatus(group, status) {
    var key = status.toLowerCase();
    var s = group.statuses.find(function (x) { return x.name.toLowerCase() === key; });
    if (!s) { s = { name: status, count: 0 }; group.statuses.push(s); }
    s.count++;
  }

  function typeName(type) { return (S.names || {})[type] || type; }

  function navItem(href, current, title, iconType, count) {
    var n = count === undefined ? '' : '<span class="n' + (count ? '' : ' zero') + '">' + count + '</span>';
    return '<a class="nav-item' + (current ? ' current' : '') + '" href="' + esc(href) + '" title="' + esc(title) + '">' +
      icon(iconType) + '<span class="label">' + esc(title) + '</span>' + n + '</a>';
  }

  function statusLinks(g) {
    return '<ul class="sub">' + g.statuses.map(function (s) {
      var label = s.name || S.no_status || 'Records';
      return '<li><a href="' + esc(g.page) + '#' + slug(g.type) + '-' + slug(s.name) + '"><span>' + esc(label) +
        '</span><span class="n">' + s.count + '</span></a></li>';
    }).join('') + '</ul>';
  }

  function navGroup(g) {
    var current = g.page === here;
    return '<div class="nav-group' + (current ? ' open' : '') + '">' +
      navItem(g.page, current, typeName(g.type), g.type, g.count) + (current ? statusLinks(g) : '') + '</div>';
  }

  function renderNav() {
    var home = navItem('index.html', here === 'index.html', S.overview, '_home');
    nav.innerHTML = home + groups().map(navGroup).join('');
  }

  var active = -1, hits = [];
  function suggest(q) {
    q = q.trim().toLowerCase();
    if (!q) { list.hidden = true; hits = []; return; }
    hits = data.map(function (r) {
      var t = r.title.toLowerCase(), i = t.indexOf(q);
      var score = i === 0 ? 0 : i > 0 ? 1 : (r.id.indexOf(q) >= 0 ? 2 : 9);
      return { r: r, score: score };
    }).filter(function (x) { return x.score < 9; })
      .sort(function (a, b) { return a.score - b.score || a.r.title.localeCompare(b.r.title); })
      .slice(0, 8).map(function (x) { return x.r; });
    active = hits.length ? 0 : -1;
    paint(q);
  }
  function paint(q) {
    if (!hits.length) { list.innerHTML = '<li class="empty">' + esc(S.none) + '</li>'; list.hidden = false; return; }
    list.innerHTML = hits.map(function (r, i) {
      var t = esc(r.title), k = t.toLowerCase().indexOf(esc(q));
      if (k >= 0) t = t.slice(0, k) + '<mark>' + t.slice(k, k + esc(q).length) + '</mark>' + t.slice(k + esc(q).length);
      return '<li role="option" class="' + (i === active ? 'active' : '') + '" data-i="' + i + '">' + icon(r.type) +
        '<span class="s-title">' + t + '</span><span class="s-meta">' + esc((S.names || {})[r.type] || r.type) + ' · ' + esc(r.status) + '</span></li>';
    }).join('');
    list.hidden = false;
  }
  function go(r) { if (r) location.href = r.page + '#' + r.id; }
  input.addEventListener('input', function () { suggest(input.value); });
  input.addEventListener('keydown', function (e) {
    if (list.hidden) return;
    if (e.key === 'ArrowDown') { active = Math.min(hits.length - 1, active + 1); paint(input.value.trim().toLowerCase()); e.preventDefault(); }
    else if (e.key === 'ArrowUp') { active = Math.max(0, active - 1); paint(input.value.trim().toLowerCase()); e.preventDefault(); }
    else if (e.key === 'Enter') { go(hits[active]); }
    else if (e.key === 'Escape') { list.hidden = true; }
  });
  list.addEventListener('mousedown', function (e) { var li = e.target.closest('li[data-i]'); if (li) go(hits[+li.dataset.i]); });
  input.addEventListener('blur', function () { setTimeout(function () { list.hidden = true; }, 120); });
  document.addEventListener('keydown', function (e) {
    if (e.key === '/' && document.activeElement !== input) { e.preventDefault(); input.focus(); }
  });

  var root = document.documentElement;
  document.getElementById('collapse').addEventListener('click', function () {
    root.classList.toggle('collapsed');
    remember('ld-collapsed', root.classList.contains('collapsed') ? '1' : '0');
  });
  document.getElementById('theme').addEventListener('click', function () {
    var dark = root.getAttribute('data-theme') === 'dark';
    if (dark) root.removeAttribute('data-theme'); else root.setAttribute('data-theme', 'dark');
    remember('ld-theme', dark ? 'light' : 'dark');
  });
  document.getElementById('menu').addEventListener('click', function () { root.classList.toggle('menu-open'); });
  document.getElementById('scrim').addEventListener('click', function () { root.classList.remove('menu-open'); });

  renderNav();

  var zoom = document.getElementById('zoom'), stage = zoom.querySelector('.zoom-stage');
  var scale = 1, x = 0, y = 0, drag = null;
  function apply() { stage.style.transform = 'translate(' + x + 'px,' + y + 'px) scale(' + scale + ')'; }
  function close() { zoom.hidden = true; stage.innerHTML = ''; }
  document.addEventListener('click', function (e) {
    var t = e.target.closest('figure.diagram svg, .body img');
    if (t && zoom.hidden) { stage.innerHTML = ''; stage.appendChild(t.cloneNode(true)); scale = 1; x = 0; y = 0; apply(); zoom.hidden = false; }
  });
  zoom.querySelector('.zoom-close').addEventListener('click', close);
  zoom.addEventListener('wheel', function (e) { e.preventDefault(); scale = Math.min(8, Math.max(0.2, scale * (e.deltaY < 0 ? 1.15 : 1 / 1.15))); apply(); }, { passive: false });
  zoom.addEventListener('mousedown', function (e) { drag = { sx: e.clientX - x, sy: e.clientY - y }; });
  window.addEventListener('mousemove', function (e) { if (drag) { x = e.clientX - drag.sx; y = e.clientY - drag.sy; apply(); } });
  window.addEventListener('mouseup', function () { drag = null; });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && !zoom.hidden) close(); });
})();
