import test, { mock } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';
import { renderMenuHtml } from '../src/render.js';
import { enhance, setAccount } from '../src/behavior.js';
import { normalize } from '../src/model.js';

const fixture = JSON.parse(readFileSync(new URL('./fixtures/eona-x.model.json', import.meta.url), 'utf8'));

function setup({ desktop = true, hover = true, scrollY = 0, model = fixture } = {}) {
  const dom = new JSDOM('<!doctype html><html><body>' + renderMenuHtml(model) + '<button id="out">o</button></body></html>', { pretendToBeVisual: false });
  const win = dom.window;
  const lists = new Map();
  const state = { desktop, hover };
  const mk = (q) => {
    const l = { matches: false, ls: new Set(), addEventListener(_, f) { this.ls.add(f); }, removeEventListener(_, f) { this.ls.delete(f); } };
    lists.set(q, l);
    return l;
  };
  win.matchMedia = (q) => {
    const l = lists.get(q) || mk(q);
    l.matches = q.includes('hover') ? state.hover : state.desktop;
    return l;
  };
  win.scrollY = scrollY;
  win.requestAnimationFrame = undefined;
  const root = win.document.querySelector('[data-eona-menu]');
  const setDesktop = (v) => {
    state.desktop = v;
    for (const [q, l] of lists) if (q.includes('min-width')) { l.matches = v; [...l.ls].forEach((f) => f({ matches: v })); }
  };
  return { win, doc: win.document, root, state, setDesktop, enh: (o = {}) => enhance(root, { window: win, ...o }) };
}
const ev = (win, el, type, init = {}) => el.dispatchEvent(new win.Event(type, { bubbles: true, cancelable: true, ...init }));
const key = (win, el, k, extra = {}) => { const e = new win.KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true, ...extra }); el.dispatchEvent(e); return e; };
const disc = (root) => root.querySelector('.eona-menu__item--parent .eona-menu__disclosure');

test('enhanced + destroy', () => {
  const s = setup({ scrollY: 300 });
  const c = s.enh();
  assert.ok(s.root.classList.contains('is-enhanced'));
  assert.ok(s.root.classList.contains('is-scrolled'));
  disc(s.root).click();
  c.destroy();
  assert.equal(s.root.classList.contains('is-enhanced'), false);
  assert.equal(s.root.classList.contains('is-scrolled'), false);
  const b = disc(s.root);
  b.setAttribute('aria-expanded', 'false');
  b.click();
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  s.win.scrollY = 500;
  ev(s.win, s.win, 'scroll');
  assert.equal(s.root.classList.contains('is-scrolled'), false);
});

test('scroll collapse', () => {
  const s = setup({ scrollY: 200 });
  s.enh();
  assert.equal(s.root.classList.contains('is-scrolled'), false);
  s.win.scrollY = 201; ev(s.win, s.win, 'scroll');
  assert.ok(s.root.classList.contains('is-scrolled'));
  s.setDesktop(false);
  assert.equal(s.root.classList.contains('is-scrolled'), false);
  ev(s.win, s.win, 'scroll');
  assert.equal(s.root.classList.contains('is-scrolled'), false);
  s.setDesktop(true);
  assert.ok(s.root.classList.contains('is-scrolled'));
  const m = setup({ desktop: false, scrollY: 500 });
  m.enh();
  assert.equal(m.root.classList.contains('is-scrolled'), false);
});

test('click toggles and closes siblings', () => {
  const s = setup();
  s.enh();
  const b = disc(s.root);
  b.click();
  assert.equal(b.getAttribute('aria-expanded'), 'true');
  assert.ok(b.closest('li').classList.contains('is-open'));
  const sw = s.root.querySelector('.eona-menu__lang button');
  sw.click();
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  assert.equal(b.closest('li').classList.contains('is-open'), false);
  assert.equal(sw.getAttribute('aria-expanded'), 'true');
  sw.click();
  assert.equal(sw.getAttribute('aria-expanded'), 'false');
});

test('hover open, delayed close, re-enter cancels', () => {
  mock.timers.enable({ apis: ['setTimeout'] });
  try {
    const s = setup();
    s.enh({ hoverDelay: 150 });
    const li = disc(s.root).closest('li');
    ev(s.win, li, 'mouseenter', { bubbles: false });
    assert.equal(disc(s.root).getAttribute('aria-expanded'), 'true');
    ev(s.win, li, 'mouseleave', { bubbles: false });
    mock.timers.tick(100);
    assert.equal(disc(s.root).getAttribute('aria-expanded'), 'true');
    ev(s.win, li, 'mouseenter', { bubbles: false });
    mock.timers.tick(500);
    assert.equal(disc(s.root).getAttribute('aria-expanded'), 'true');
    ev(s.win, li, 'mouseleave', { bubbles: false });
    mock.timers.tick(150);
    assert.equal(disc(s.root).getAttribute('aria-expanded'), 'false');
  } finally { mock.timers.reset(); }
});

test('click after hover-open keeps the submenu open', () => {
  mock.timers.enable({ apis: ['setTimeout'] });
  try {
    const s = setup();
    s.enh();
    const li = disc(s.root).closest('li');
    ev(s.win, li, 'mouseenter', { bubbles: false });
    disc(s.root).click();
    assert.equal(disc(s.root).getAttribute('aria-expanded'), 'true');
    disc(s.root).click();
    assert.equal(disc(s.root).getAttribute('aria-expanded'), 'false');
  } finally { mock.timers.reset(); }
});

test('hover ignored on mobile and without hover', () => {
  for (const o of [{ desktop: false }, { hover: false }]) {
    const s = setup(o);
    s.enh();
    ev(s.win, disc(s.root).closest('li'), 'mouseenter', { bubbles: false });
    assert.equal(disc(s.root).getAttribute('aria-expanded'), 'false');
  }
});

test('escape closes and focuses button', () => {
  const s = setup();
  s.enh();
  const b = disc(s.root);
  b.click();
  const link = b.closest('li').querySelector('.eona-menu__sublink');
  link.focus();
  key(s.win, link, 'Escape');
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  assert.equal(s.doc.activeElement, b);
});

test('arrow navigation', () => {
  const s = setup();
  s.enh();
  const b = disc(s.root);
  const links = [...b.closest('li').querySelectorAll('.eona-menu__sublink')];
  key(s.win, b, 'ArrowDown');
  assert.equal(b.getAttribute('aria-expanded'), 'true');
  assert.equal(s.doc.activeElement, links[0]);
  key(s.win, links[0], 'ArrowDown');
  assert.equal(s.doc.activeElement, links[1]);
  key(s.win, links[1], 'ArrowDown');
  assert.equal(s.doc.activeElement, links[0]);
  key(s.win, links[0], 'ArrowUp');
  assert.equal(s.doc.activeElement, links[1]);
  key(s.win, links[1], 'Home');
  assert.equal(s.doc.activeElement, links[0]);
  key(s.win, links[0], 'End');
  assert.equal(s.doc.activeElement, links[1]);
});

test('focusout and outside pointerdown', () => {
  const s = setup();
  s.enh();
  const b = disc(s.root);
  b.click();
  const out = s.doc.getElementById('out');
  b.dispatchEvent(new s.win.FocusEvent('focusout', { bubbles: true, relatedTarget: out }));
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  b.click();
  b.dispatchEvent(new s.win.FocusEvent('focusout', { bubbles: true, relatedTarget: b.closest('li').querySelector('a') }));
  assert.equal(b.getAttribute('aria-expanded'), 'true');
  ev(s.win, s.root, 'pointerdown');
  assert.equal(b.getAttribute('aria-expanded'), 'true');
  ev(s.win, out, 'pointerdown');
  assert.equal(b.getAttribute('aria-expanded'), 'false');
});

test('mobile toggle, focus, lock', () => {
  const s = setup({ desktop: false });
  const c = s.enh();
  const t = s.root.querySelector('.eona-menu__toggle');
  t.click();
  assert.equal(t.getAttribute('aria-expanded'), 'true');
  assert.ok(s.root.classList.contains('is-open'));
  assert.ok(s.doc.documentElement.classList.contains('eona-menu-lock'));
  const panel = s.root.querySelector('.eona-menu__panel');
  assert.equal(s.doc.activeElement, panel.querySelector('a:not(.site-header__logo--pill), button'));
  t.click();
  assert.equal(s.root.classList.contains('is-open'), false);
  assert.equal(s.doc.documentElement.classList.contains('eona-menu-lock'), false);
  c.setOpen(true);
  assert.ok(s.root.classList.contains('is-open'));
  c.destroy();
  assert.equal(s.root.classList.contains('is-open'), false);
  assert.equal(s.doc.documentElement.classList.contains('eona-menu-lock'), false);
});

test('mobile escape and tab trap', () => {
  const s = setup({ desktop: false });
  s.enh();
  const t = s.root.querySelector('.eona-menu__toggle');
  t.click();
  const panel = s.root.querySelector('.eona-menu__panel');
  const f = [...panel.querySelectorAll('a[href], button')];
  const last = f[f.length - 1];
  last.focus();
  const e = key(s.win, last, 'Tab');
  assert.equal(e.defaultPrevented, true);
  assert.equal(s.doc.activeElement, t);
  const e2 = key(s.win, t, 'Tab', { shiftKey: true });
  assert.equal(e2.defaultPrevented, true);
  assert.equal(s.doc.activeElement, last);
  key(s.win, last, 'Escape');
  assert.equal(s.root.classList.contains('is-open'), false);
  assert.equal(s.doc.activeElement, t);
});

test('link click closes drawer; desktop switch closes', () => {
  const s = setup({ desktop: false });
  s.enh();
  const t = s.root.querySelector('.eona-menu__toggle');
  t.click();
  s.root.querySelector('.eona-menu__panel a[href="/fr/association/"]').addEventListener('click', (e) => e.preventDefault());
  s.root.querySelector('.eona-menu__panel a[href="/fr/association/"]').click();
  assert.equal(s.root.classList.contains('is-open'), false);
  t.click();
  assert.ok(s.root.classList.contains('is-open'));
  s.setDesktop(true);
  assert.equal(s.root.classList.contains('is-open'), false);
  assert.equal(s.doc.documentElement.classList.contains('eona-menu-lock'), false);
  assert.equal(t.getAttribute('aria-expanded'), 'false');
});

const withAccount = (extra = {}) => normalize({ ...fixture, actions: [{ kind: 'account', label: 'Account', initials: 'AB', items: [{ label: 'Profile', href: '/me' }, { label: 'Log out', action: 'logout' }, { label: 'Help', action: 'help' }], ...extra }] });
const acc = (root) => root.querySelector('.site-header__actions--top .eona-menu__account');
const avatar = (root) => acc(root).querySelector('.eona-menu__avatar');

test('account: click toggles and closes siblings', () => {
  const s = setup({ model: withAccount() });
  s.enh();
  const b = avatar(s.root);
  disc(s.root).click();
  b.click();
  assert.equal(b.getAttribute('aria-expanded'), 'true');
  assert.ok(acc(s.root).classList.contains('is-open'));
  assert.equal(disc(s.root).getAttribute('aria-expanded'), 'false');
  b.click();
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  assert.equal(acc(s.root).classList.contains('is-open'), false);
});

test('account: hover opens like the language switcher', () => {
  mock.timers.enable({ apis: ['setTimeout'] });
  try {
    const s = setup({ model: withAccount() });
    s.enh({ hoverDelay: 150 });
    ev(s.win, acc(s.root), 'mouseenter', { bubbles: false });
    assert.equal(avatar(s.root).getAttribute('aria-expanded'), 'true');
    ev(s.win, acc(s.root), 'mouseleave', { bubbles: false });
    mock.timers.tick(150);
    assert.equal(avatar(s.root).getAttribute('aria-expanded'), 'false');
  } finally { mock.timers.reset(); }
});

test('account: Escape closes and refocuses the avatar', () => {
  const s = setup({ model: withAccount() });
  s.enh();
  avatar(s.root).click();
  const btn = acc(s.root).querySelector('button.eona-menu__sublink');
  btn.focus();
  key(s.win, btn, 'Escape');
  assert.equal(avatar(s.root).getAttribute('aria-expanded'), 'false');
  assert.equal(s.doc.activeElement, avatar(s.root));
});

test('account: arrow keys move over links and buttons', () => {
  const s = setup({ model: withAccount() });
  s.enh();
  const b = avatar(s.root);
  const items = [...acc(s.root).querySelectorAll('.eona-menu__sublink')];
  assert.deepEqual(items.map((x) => x.tagName), ['A', 'BUTTON', 'BUTTON']);
  key(s.win, b, 'ArrowDown');
  assert.equal(s.doc.activeElement, items[0]);
  key(s.win, items[0], 'ArrowDown');
  assert.equal(s.doc.activeElement, items[1]);
  key(s.win, items[1], 'ArrowDown');
  assert.equal(s.doc.activeElement, items[2]);
  key(s.win, items[2], 'ArrowDown');
  assert.equal(s.doc.activeElement, items[0]);
  key(s.win, items[0], 'ArrowUp');
  assert.equal(s.doc.activeElement, items[2]);
  key(s.win, items[2], 'Home');
  assert.equal(s.doc.activeElement, items[0]);
  key(s.win, items[0], 'End');
  assert.equal(s.doc.activeElement, items[2]);
});

test('account: an action button dispatches eona-menu:action and closes', () => {
  const s = setup({ model: withAccount() });
  s.enh();
  const got = [];
  s.doc.addEventListener('eona-menu:action', (e) => got.push([e.target, e.detail, e.bubbles, e instanceof s.win.CustomEvent]));
  avatar(s.root).click();
  const btn = acc(s.root).querySelector('button[data-menu-action="logout"]');
  btn.click();
  assert.equal(got.length, 1);
  assert.equal(got[0][0], btn);
  assert.deepEqual(got[0][1], { action: 'logout' });
  assert.equal(got[0][2], true);
  assert.equal(got[0][3], true);
  assert.equal(avatar(s.root).getAttribute('aria-expanded'), 'false');
  assert.equal(s.doc.activeElement, avatar(s.root));
});

test('account: links dispatch nothing, other buttons keep working', () => {
  const s = setup({ model: withAccount() });
  s.enh();
  let n = 0;
  s.doc.addEventListener('eona-menu:action', () => n++);
  const a = acc(s.root).querySelector('a.eona-menu__sublink');
  a.addEventListener('click', (e) => e.preventDefault());
  a.click();
  disc(s.root).click();
  s.root.querySelector('.eona-menu__toggle').click();
  assert.equal(n, 0);
});

test('account: action in the open drawer closes the drawer too', () => {
  const s = setup({ desktop: false, model: withAccount() });
  s.enh();
  const t = s.root.querySelector('.eona-menu__toggle');
  t.click();
  const pill = s.root.querySelector('.site-header__actions--pill .eona-menu__account');
  pill.querySelector('.eona-menu__avatar').click();
  pill.querySelector('button[data-menu-action="help"]').click();
  assert.equal(s.root.classList.contains('is-open'), false);
  assert.equal(pill.querySelector('.eona-menu__avatar').getAttribute('aria-expanded'), 'false');
});

test('account: no events without enhance', () => {
  const s = setup({ model: withAccount() });
  let n = 0;
  s.doc.addEventListener('eona-menu:action', () => n++);
  acc(s.root).querySelector('button.eona-menu__sublink').click();
  assert.equal(n, 0);
});

test('setAccount: initials, label, image', () => {
  const s = setup({ model: withAccount() });
  assert.equal(setAccount(s.root, { initials: 'ZZ', label: 'Mon compte' }), 2);
  for (const b of s.root.querySelectorAll('.eona-menu__avatar')) {
    assert.equal(b.textContent, 'ZZ');
    assert.equal(b.getAttribute('aria-label'), 'Mon compte');
  }
  setAccount(s.root, { image: 'https://x/me.png' });
  for (const b of s.root.querySelectorAll('.eona-menu__avatar')) {
    assert.equal(b.querySelector('img').getAttribute('src'), 'https://x/me.png');
    assert.equal(b.querySelector('img').getAttribute('alt'), '');
    assert.equal(b.textContent, '');
    assert.equal(b.getAttribute('aria-label'), 'Mon compte');
  }
  setAccount(s.root, { initials: 'QR' });
  assert.equal(avatar(s.root).textContent, 'QR');
  assert.equal(avatar(s.root).querySelector('img'), null);
  setAccount(s.root, { image: 'https://x/me.png' });
  setAccount(s.root, { image: null });
  assert.equal(avatar(s.root).textContent, '?');
});

test('setAccount: before and after enhance, keeps behaviour', () => {
  const s = setup({ model: withAccount() });
  setAccount(s.root, { initials: 'AA' });
  const c = s.enh();
  assert.equal(avatar(s.root).textContent, 'AA');
  assert.equal(c.setAccount({ initials: 'BB', label: 'L' }), 2);
  assert.equal(avatar(s.root).textContent, 'BB');
  avatar(s.root).click();
  assert.equal(avatar(s.root).getAttribute('aria-expanded'), 'true');
  setAccount(s.root, { initials: 'CC' });
  assert.equal(avatar(s.root).getAttribute('aria-expanded'), 'true');
  assert.equal(avatar(s.root).getAttribute('aria-controls'), acc(s.root).querySelector('ul').id);
});

test('setAccount: strings are never parsed as HTML', () => {
  const s = setup({ model: withAccount() });
  const bad = '<img src=x onerror=alert(1)>"\'';
  setAccount(s.root, { initials: bad, label: bad });
  const b = avatar(s.root);
  assert.equal(b.textContent, bad);
  assert.equal(b.getAttribute('aria-label'), bad);
  assert.equal(s.root.querySelectorAll('.eona-menu__avatar img').length, 0);
  for (const image of ['javascript:alert(1)', 'data:text/html,x', ' JAVA\tSCRIPT:x']) {
    setAccount(s.root, { initials: 'OK', image });
    assert.equal(b.querySelector('img'), null, image);
    assert.equal(b.textContent, 'OK');
  }
  setAccount(s.root, { image: '/a.png" onerror="x' });
  assert.equal(b.querySelector('img').getAttribute('src'), '/a.png" onerror="x');
  assert.equal(b.querySelector('img').hasAttribute('onerror'), false);
});

test('setAccount: only touches the given root, tolerates no avatar', () => {
  const s = setup({ model: withAccount() });
  const other = s.doc.createElement('div');
  other.innerHTML = '<button class="eona-menu__avatar">x</button>';
  s.doc.body.appendChild(other);
  setAccount(s.root, { initials: 'ZZ' });
  assert.equal(other.textContent, 'x');
  assert.equal(setup().win && setAccount(setup().root, { initials: 'ZZ' }), 0);
});
