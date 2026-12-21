import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';
import { renderMenuHtml, escapeHtml } from '../src/render.js';
import { normalize } from '../src/model.js';

const fixture = JSON.parse(readFileSync(new URL('./fixtures/eona-x.model.json', import.meta.url), 'utf8'));
const dom = (html) => new JSDOM('<body>' + html + '</body>').window.document;
const render = (m = fixture, o) => dom(renderMenuHtml(m, o));

test('escapeHtml', () => {
  assert.equal(escapeHtml(`&<>"'`), '&amp;&lt;&gt;&quot;&#39;');
  assert.equal(escapeHtml(5), '5');
});

test('root structure', () => {
  const d = render();
  const h = d.querySelector('header.site-header.eona-menu[data-eona-menu]');
  assert.ok(h);
  assert.equal(h.dataset.breakpoint, '1024');
  assert.equal(h.dataset.collapseOffset, '200');
  assert.ok(d.querySelector('.wrap.site-header__wrap'));
  assert.equal(d.querySelectorAll('.site-header__logo').length, 2);
  assert.ok(d.querySelector('a.site-header__logo--top img[src="/logo/logo-transparent.svg"][width="38"][height="36"]'));
  assert.equal(d.querySelector('a.site-header__logo--top').getAttribute('aria-label'), 'EONA-X');
  const tg = d.querySelector('button.eona-menu__toggle');
  assert.equal(tg.getAttribute('aria-expanded'), 'false');
  assert.equal(tg.getAttribute('aria-controls'), 'eona-menu-panel');
  assert.equal(tg.getAttribute('aria-label'), 'Menu');
  const nav = d.querySelector('nav.site-header__pill.eona-menu__panel#eona-menu-panel');
  assert.equal(nav.getAttribute('aria-label'), 'Navigation principale');
  assert.ok(nav.querySelector('.site-header__logo--pill'));
  assert.ok(nav.querySelector('ul.site-header__links.eona-menu__list'), 'links column');
  assert.ok(d.querySelector('.site-header__actions--pill'));
  assert.ok(d.querySelector('.site-header__actions--top'));
});

test('null logo', () => {
  const d = render({ ...fixture, logo: null });
  assert.equal(d.querySelectorAll('.site-header__logo').length, 0);
});

test('current leaf', () => {
  const d = render();
  assert.equal(d.querySelector('a[href="/fr/cas-etude/"]').getAttribute('aria-current'), 'page');
  assert.equal(d.querySelector('a[href="/fr/association/"]').hasAttribute('aria-current'), false);
});

test('currentUrl matching and ancestor', () => {
  const d = render(fixture, { currentUrl: 'https://eona-x.eu/fr/actualites?x=1#h' });
  assert.equal(d.querySelector('a[href="/fr/actualites/"]').getAttribute('aria-current'), 'page');
  const li = d.querySelector('.eona-menu__item--parent');
  assert.ok(li.classList.contains('is-current-ancestor'));
  assert.equal(li.querySelector('button').hasAttribute('aria-current'), false);
  const d2 = render(fixture, { currentUrl: '/fr/association' });
  assert.equal(d2.querySelector('a[href="/fr/association/"]').getAttribute('aria-current'), 'page');
});

test('parent without href', () => {
  const d = render();
  const b = d.querySelector('button.site-header__link.eona-menu__disclosure');
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  const ul = d.getElementById(b.getAttribute('aria-controls'));
  assert.equal(ul.tagName, 'UL');
  assert.ok(ul.classList.contains('eona-menu__sub'));
  assert.equal(ul.querySelectorAll('a.eona-menu__sublink').length, 2);
  assert.ok(b.querySelector('.eona-menu__chevron'));
});

test('parent with href', () => {
  const m = normalize({ items: [{ label: 'P', href: '/p', children: [{ label: 'C', href: '/c' }] }] });
  const d = render(m);
  const li = d.querySelector('.eona-menu__item--parent');
  assert.ok(li.querySelector('a.site-header__link[href="/p"]'));
  const b = li.querySelector('button.eona-menu__disclosure--icon');
  assert.equal(b.getAttribute('aria-label'), 'Submenu: P');
  assert.ok(d.getElementById(b.getAttribute('aria-controls')));
});

test('external links', () => {
  const a = render().querySelector('a[href="https://docs.eona-x.eu/"]');
  assert.equal(a.getAttribute('target'), '_blank');
  assert.equal(a.getAttribute('rel'), 'noopener noreferrer');
});

test('actions twice, unique ids', () => {
  const d = render();
  const ids = [...d.querySelectorAll('[id]')].map((e) => e.id);
  assert.equal(new Set(ids).size, ids.length);
  assert.ok(d.querySelector('.site-header__actions--top #eona-menu-sub-a0'));
  assert.ok(d.querySelector('.site-header__actions--pill #eona-menu-sub-a0-pill'));
  assert.equal(d.querySelectorAll('a.pill-btn').length, 2);
});

test('link action variants', () => {
  assert.ok(render().querySelector('a.pill-btn.pill-btn-glass-light[href="https://portal.eona-x.eu/login"]'));
  const m = normalize({ actions: [{ label: 'x', href: '/x', variant: 'solid' }] });
  assert.ok(render(m).querySelector('a.pill-btn.pill-btn-solid'));
});

test('language switcher', () => {
  const d = render();
  const b = d.querySelector('.eona-menu__lang button.site-header__lang.eona-menu__disclosure');
  assert.equal(b.textContent, 'FR');
  const en = d.querySelector('.eona-menu__lang a[hreflang="en"]');
  assert.equal(en.getAttribute('lang'), 'en');
  assert.equal(en.getAttribute('aria-label'), 'English');
  assert.equal(d.querySelector('.eona-menu__lang a[hreflang="fr"]').getAttribute('aria-current'), 'true');
});

test('lang option and subtag fallback', () => {
  const en = render(fixture, { lang: 'en' });
  assert.ok([...en.querySelectorAll('.site-header__link')].some((a) => a.textContent === 'Association'));
  assert.equal(en.querySelector('nav').getAttribute('aria-label'), 'Main navigation');
  const ca = render(fixture, { lang: 'fr-CA' });
  assert.ok([...ca.querySelectorAll('.site-header__link')].some((a) => a.textContent === "L'association"));
});

test('xss', () => {
  const m = normalize({ items: [{ label: '<img src=x onerror=alert(1)>', href: '/a" onmouseover="x' }] });
  const d = render(m);
  assert.equal(d.querySelectorAll('img').length, 0);
  const a = d.querySelector('.site-header__link');
  assert.equal(a.textContent, '<img src=x onerror=alert(1)>');
  assert.equal(a.getAttribute('href'), '/a" onmouseover="x');
  assert.equal(a.hasAttribute('onmouseover'), false);
});

test('deterministic, no inter-tag whitespace', () => {
  const a = renderMenuHtml(fixture);
  assert.equal(a, renderMenuHtml(JSON.parse(JSON.stringify(fixture))));
  assert.equal(/>\s+</.test(a), false);
  assert.ok(a.startsWith('<header class="site-header eona-menu" data-eona-menu data-breakpoint="1024" data-collapse-offset="200"><div class="wrap site-header__wrap"><a class="site-header__logo site-header__logo--top" href="/fr/" aria-label="EONA-X"><img src="/logo/logo-transparent.svg" alt="" width="38" height="36"></a>'));
});

const accountModel = (extra = {}) => normalize({ actions: [{ kind: 'account', label: 'Account', initials: 'AB', items: [{ label: 'Profile', href: '/me' }, { label: 'Log out', action: 'logout' }], ...extra }] });
const ACC = '.eona-menu__lang.eona-menu__account';

test('account action structure', () => {
  const d = render(accountModel());
  const box = d.querySelector('.site-header__actions--top > div' + ACC);
  assert.ok(box);
  const b = box.querySelector('button.site-header__lang.eona-menu__disclosure.eona-menu__avatar');
  assert.equal(b.getAttribute('type'), 'button');
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  assert.equal(b.getAttribute('aria-label'), 'Account');
  assert.equal(b.textContent, 'AB');
  const ul = d.getElementById(b.getAttribute('aria-controls'));
  assert.equal(ul.tagName, 'UL');
  assert.ok(ul.classList.contains('eona-menu__sub'));
  assert.equal(b.nextElementSibling, ul);
  const [a, btn] = [...ul.querySelectorAll('li > .eona-menu__sublink')];
  assert.equal(a.tagName, 'A');
  assert.equal(a.getAttribute('href'), '/me');
  assert.equal(a.textContent, 'Profile');
  assert.equal(btn.tagName, 'BUTTON');
  assert.equal(btn.getAttribute('type'), 'button');
  assert.equal(btn.getAttribute('data-menu-action'), 'logout');
  assert.equal(btn.hasAttribute('href'), false);
  assert.equal(btn.textContent, 'Log out');
});

test('account action in both containers with unique ids', () => {
  const d = render(accountModel());
  assert.equal(d.querySelectorAll(ACC).length, 2);
  assert.ok(d.querySelector('.site-header__actions--top #eona-menu-sub-a0'));
  assert.ok(d.querySelector('.site-header__actions--pill #eona-menu-sub-a0-pill'));
  const ids = [...d.querySelectorAll('[id]')].map((e) => e.id);
  assert.equal(new Set(ids).size, ids.length);
  for (const b of d.querySelectorAll('.eona-menu__avatar')) assert.ok(d.getElementById(b.getAttribute('aria-controls')));
});

test('account action next to language switcher and link', () => {
  const d = render(normalize({ ...fixture, actions: [...fixture.actions, { kind: 'account', label: 'Account', items: [{ label: 'Out', action: 'out' }] }] }));
  assert.equal(d.querySelectorAll('.site-header__actions--top .eona-menu__lang').length, 2);
  assert.equal(d.querySelector('.eona-menu__account .eona-menu__avatar').textContent, '?');
  assert.equal(d.querySelectorAll('.eona-menu__avatar').length, 2);
});

test('account avatar image', () => {
  const b = render(accountModel({ image: '/me.png?a=1&b="2"' })).querySelector('.eona-menu__avatar');
  const img = b.querySelector('img');
  assert.equal(img.getAttribute('src'), '/me.png?a=1&b="2"');
  assert.equal(img.getAttribute('alt'), '');
  assert.equal(b.textContent, '');
  assert.equal(b.getAttribute('aria-label'), 'Account');
});

test('account action escaping', () => {
  const m = accountModel({ label: 'Acc"ount\'s <i>', initials: '<b>x</b>', items: [{ label: '<img src=x onerror=alert(1)>', href: '/a" onmouseover="x' }, { label: '"><script>', action: 'ok' }] });
  const html = renderMenuHtml(m);
  const d = dom(html);
  assert.equal(d.querySelectorAll('b, i, img, script').length, 0);
  const b = d.querySelector('.eona-menu__avatar');
  assert.equal(b.textContent, '<b>x</b>');
  assert.equal(b.getAttribute('aria-label'), 'Acc"ount\'s <i>');
  const [a, btn] = d.querySelectorAll('.eona-menu__sublink');
  assert.equal(a.textContent, '<img src=x onerror=alert(1)>');
  assert.equal(a.getAttribute('href'), '/a" onmouseover="x');
  assert.equal(a.hasAttribute('onmouseover'), false);
  assert.equal(btn.textContent, '"><script>');
});

test('account action label follows lang', () => {
  const m = accountModel({ label: { fr: 'Compte', en: 'Account' }, items: [{ label: { fr: 'Sortir', en: 'Log out' }, action: 'out' }] });
  const d = render(m, { lang: 'fr' });
  assert.equal(d.querySelector('.eona-menu__avatar').getAttribute('aria-label'), 'Compte');
  assert.equal(d.querySelector('button.eona-menu__sublink').textContent, 'Sortir');
});

test('solid link action sits once in the pill links column, like the live Contact button', () => {
  const m = normalize({ items: [{ label: 'A', href: '/a' }], actions: [{ label: 'Contact', href: '/c', variant: 'solid' }, { label: 'Log in', href: '/l', variant: 'glass' }] });
  const d = render(m);
  const solid = d.querySelectorAll('a.pill-btn-solid');
  assert.equal(solid.length, 1);
  assert.ok(solid[0].closest('ul.site-header__links li.eona-menu__item--cta'));
  assert.equal(d.querySelectorAll('.site-header__actions a.pill-btn-solid').length, 0);
  assert.equal(d.querySelectorAll('.site-header__actions a.pill-btn-glass-light').length, 2);
});
