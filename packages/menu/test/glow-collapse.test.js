// Opt-in hover glow, collapse threshold on short pages, state-preserving re-render, submenu fade.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';
import { renderMenuHtml } from '../src/render.js';
import { enhance, snapshot, restore } from '../src/behavior.js';
import { mountMenu } from '../src/mount.js';
import * as api from '../src/index.js';

const fixture = JSON.parse(readFileSync(new URL('./fixtures/eona-x.model.json', import.meta.url), 'utf8'));
const css = readFileSync(new URL('../menu.css', import.meta.url), 'utf8');

function setup({ reduced = false, hover = true, scrollY = 0, scrollHeight = 5000, innerHeight = 800, attrs = {}, raf = true } = {}) {
  const dom = new JSDOM('<!doctype html><html><body>' + renderMenuHtml(fixture) + '<button id="out">o</button></body></html>');
  const win = dom.window;
  const state = { reduced, hover };
  win.matchMedia = (q) => ({
    matches: q.includes('reduce') ? state.reduced : q.includes('hover: none') ? !state.hover : q.includes('hover') ? state.hover : q.includes('min-width'),
    addEventListener() {},
    removeEventListener() {},
  });
  win.scrollY = scrollY;
  win.innerHeight = innerHeight;
  Object.defineProperty(win.document.documentElement, 'scrollHeight', { configurable: true, get: () => state.scrollHeight ?? scrollHeight });
  state.scrollHeight = scrollHeight;
  const frames = [];
  if (raf) {
    win.requestAnimationFrame = (f) => frames.push(f);
    win.cancelAnimationFrame = () => frames.splice(0);
  } else win.requestAnimationFrame = undefined;
  const root = win.document.querySelector('[data-eona-menu]');
  for (const [k, v] of Object.entries(attrs)) root.setAttribute(k, v);
  const pill = root.querySelector('.site-header__pill');
  pill.getBoundingClientRect = () => ({ left: 100, top: 20, width: 400, height: 50, right: 500, bottom: 70 });
  return { win, doc: win.document, root, pill, state, frames, flush: () => frames.splice(0).forEach((f) => f(0)), enh: (o = {}) => enhance(root, { window: win, ...o }) };
}
const pointer = (win, el, type, props = {}) => {
  const e = new win.Event(type, { bubbles: type !== 'pointerleave', cancelable: true });
  Object.assign(e, { pointerType: 'mouse', clientX: 0, clientY: 0 }, props);
  el.dispatchEvent(e);
};
const countListeners = (el) => {
  const n = {};
  const add = el.addEventListener.bind(el);
  const rem = el.removeEventListener.bind(el);
  el.addEventListener = (t, f, o) => { n[t] = (n[t] || new Set()).add(f); return add(t, f, o); };
  el.removeEventListener = (t, f, o) => { n[t]?.delete(f); return rem(t, f, o); };
  return (t) => n[t]?.size || 0;
};
const scrolled = (s) => s.root.classList.contains('is-scrolled');
const scrollTo = (s, y) => { s.win.scrollY = y; s.win.dispatchEvent(new s.win.Event('scroll')); s.flush(); };

// ---- glow

test('glow is off by default', () => {
  const s = setup();
  const n = countListeners(s.pill);
  s.enh();
  assert.equal(n('pointermove'), 0);
  pointer(s.win, s.pill, 'pointermove', { clientX: 150, clientY: 30 });
  s.flush();
  assert.equal(s.pill.classList.contains('is-glowing'), false);
});

test('glow: pointermove sets px variables relative to the pill, rAF throttled; leave clears the class', () => {
  const s = setup();
  s.enh({ glow: true });
  pointer(s.win, s.pill, 'pointermove', { clientX: 150, clientY: 30 });
  pointer(s.win, s.pill, 'pointermove', { clientX: 160, clientY: 35 });
  assert.equal(s.frames.length, 1);
  assert.ok(s.pill.classList.contains('is-glowing'));
  s.flush();
  assert.equal(s.pill.style.getPropertyValue('--eona-menu-glow-x'), '60px');
  assert.equal(s.pill.style.getPropertyValue('--eona-menu-glow-y'), '15px');
  pointer(s.win, s.pill, 'pointerleave');
  assert.equal(s.pill.classList.contains('is-glowing'), false);
});

test('glow: only mouse pointers', () => {
  const s = setup();
  s.enh({ glow: true });
  for (const pointerType of ['touch', 'pen']) pointer(s.win, s.pill, 'pointermove', { pointerType, clientX: 150, clientY: 30 });
  s.flush();
  assert.equal(s.pill.classList.contains('is-glowing'), false);
  assert.equal(s.pill.style.getPropertyValue('--eona-menu-glow-x'), '');
});

test('glow: data-glow attribute enables it, data-glow="false" does not', () => {
  const a = setup({ attrs: { 'data-glow': '' } });
  a.enh();
  pointer(a.win, a.pill, 'pointermove', { clientX: 150, clientY: 30 });
  assert.ok(a.pill.classList.contains('is-glowing'));
  const b = setup({ attrs: { 'data-glow': 'false' } });
  b.enh();
  pointer(b.win, b.pill, 'pointermove', { clientX: 150, clientY: 30 });
  assert.equal(b.pill.classList.contains('is-glowing'), false);
});

test('glow: no listeners under prefers-reduced-motion or (hover: none)', () => {
  for (const o of [{ reduced: true }, { hover: false }]) {
    const s = setup(o);
    const n = countListeners(s.pill);
    s.enh({ glow: true });
    assert.equal(n('pointermove') + n('pointerleave'), 0, JSON.stringify(o));
    pointer(s.win, s.pill, 'pointermove', { clientX: 150, clientY: 30 });
    assert.equal(s.pill.classList.contains('is-glowing'), false);
  }
});

test('glow: works without requestAnimationFrame', () => {
  const s = setup({ raf: false });
  s.enh({ glow: true });
  pointer(s.win, s.pill, 'pointermove', { clientX: 150, clientY: 30 });
  assert.equal(s.pill.style.getPropertyValue('--eona-menu-glow-x'), '50px');
});

test('glow: destroy removes listeners, class and variables', () => {
  const s = setup();
  const n = countListeners(s.pill);
  const h = s.enh({ glow: true });
  pointer(s.win, s.pill, 'pointermove', { clientX: 150, clientY: 30 });
  s.flush();
  assert.equal(n('pointermove'), 1);
  h.destroy();
  assert.equal(n('pointermove'), 0);
  assert.equal(n('pointerleave'), 0);
  assert.equal(s.pill.classList.contains('is-glowing'), false);
  assert.equal(s.pill.style.getPropertyValue('--eona-menu-glow-x'), '');
  assert.equal(s.pill.style.getPropertyValue('--eona-menu-glow-y'), '');
  pointer(s.win, s.pill, 'pointermove', { clientX: 150, clientY: 30 });
  assert.equal(s.pill.classList.contains('is-glowing'), false);
});

test('glow: enhance twice on the same root attaches one listener', () => {
  const s = setup();
  const n = countListeners(s.pill);
  const a = s.enh({ glow: true });
  const b = s.enh({ glow: true });
  assert.equal(n('pointermove'), 1);
  a.destroy();
  assert.equal(n('pointermove'), 0);
  b.destroy();
});

// ---- collapse threshold

test('collapse: default 200 on a tall page is unchanged', () => {
  const s = setup({ scrollHeight: 5000 });
  s.enh();
  scrollTo(s, 200);
  assert.equal(scrolled(s), false);
  scrollTo(s, 201);
  assert.ok(scrolled(s));
});

test('collapse: a short page clamps the threshold so it can fire', () => {
  // scrollable distance 900 - 800 = 100: 200 could never be reached
  const s = setup({ scrollHeight: 900 });
  s.enh();
  scrollTo(s, 50);
  assert.equal(scrolled(s), false);
  scrollTo(s, 95);
  assert.ok(scrolled(s));
});

test('collapse: "auto" (option or data attribute) is the clamped default', () => {
  const a = setup({ scrollHeight: 900 });
  a.enh({ collapseOffset: 'auto' });
  scrollTo(a, 95);
  assert.ok(scrolled(a));
  const b = setup({ scrollHeight: 900, attrs: { 'data-collapse-offset': 'auto' } });
  b.enh();
  scrollTo(b, 95);
  assert.ok(scrolled(b));
  const t = setup({ scrollHeight: 5000 });
  t.enh({ collapseOffset: 'auto' });
  scrollTo(t, 150);
  assert.equal(scrolled(t), false);
  scrollTo(t, 201);
  assert.ok(scrolled(t));
});

test('collapse: a numeric offset is clamped too, and a smaller one is kept', () => {
  const a = setup({ scrollHeight: 900 });
  a.enh({ collapseOffset: 600 });
  scrollTo(a, 95);
  assert.ok(scrolled(a));
  const b = setup({ scrollHeight: 5000 });
  b.enh({ collapseOffset: 50 });
  scrollTo(b, 60);
  assert.ok(scrolled(b));
});

test('collapse: a page that does not scroll still has a threshold of at least 1', () => {
  const s = setup({ scrollHeight: 700 });
  s.enh();
  scrollTo(s, 0);
  assert.equal(scrolled(s), false);
  scrollTo(s, 2);
  assert.ok(scrolled(s));
});

test('collapse: recomputed on resize', () => {
  const s = setup({ scrollHeight: 5000, scrollY: 150 });
  s.enh();
  assert.equal(scrolled(s), false);
  s.win.innerHeight = 4900; // scrollable distance now 100
  s.win.dispatchEvent(new s.win.Event('resize'));
  s.flush();
  assert.ok(scrolled(s));
  s.win.innerHeight = 800;
  s.win.dispatchEvent(new s.win.Event('resize'));
  s.flush();
  assert.equal(scrolled(s), false);
});

test('collapse: destroy removes the resize listener', () => {
  const s = setup();
  const n = countListeners(s.win);
  const h = s.enh();
  assert.equal(n('resize'), 1);
  h.destroy();
  assert.equal(n('resize'), 0);
});

// ---- snapshot / restore

const parent = (root) => root.querySelector('.eona-menu__item--parent .eona-menu__disclosure');

test('snapshot records drawer, open disclosure and focus', () => {
  const s = setup();
  const h = s.enh();
  h.setOpen(true);
  const d = parent(s.root);
  d.click();
  d.focus();
  const snap = snapshot(s.root);
  assert.equal(snap.drawer, true);
  assert.equal(snap.disclosure, d.getAttribute('aria-controls'));
  assert.ok(snap.focus);
  assert.deepEqual(snapshot(setup().root), { drawer: false, disclosure: null, focus: null });
});

test('restore after the header HTML is replaced: drawer, disclosure and focus come back', () => {
  const s = setup();
  const h = s.enh();
  h.setOpen(true);
  parent(s.root).click();
  const before = [...s.root.querySelectorAll('a[href], button')];
  const target = before.find((e) => e.closest('.eona-menu__lang'));
  target.focus();
  const idx = before.indexOf(target);
  const snap = snapshot(s.root);
  h.destroy();
  const holder = s.root.parentNode;
  holder.innerHTML = renderMenuHtml(fixture, { lang: 'fr' }) + '<button id="out">o</button>';
  const root2 = holder.querySelector('[data-eona-menu]');
  const h2 = enhance(root2, { window: s.win });
  restore(root2, h2, snap);
  assert.ok(root2.classList.contains('is-open'));
  assert.ok(s.doc.documentElement.classList.contains('eona-menu-lock'));
  assert.equal(parent(root2).getAttribute('aria-expanded'), 'true');
  assert.equal(s.doc.activeElement, [...root2.querySelectorAll('a[href], button')][idx]);
});

test('restore: nothing recorded, nothing changed; unknown ids are ignored', () => {
  const s = setup();
  const h = s.enh();
  restore(s.root, h, { drawer: false, disclosure: null, focus: null });
  assert.equal(s.root.classList.contains('is-open'), false);
  restore(s.root, h, { drawer: false, disclosure: 'nope', focus: { id: 'missing', index: 999, tag: 'a' } });
  assert.equal(s.root.classList.contains('is-open'), false);
  restore(s.root, h, null);
});

test('restore: focus outside the menu is not recorded', () => {
  const s = setup();
  s.enh();
  s.doc.getElementById('out').focus();
  assert.equal(snapshot(s.root).focus, null);
});

test('index.js exports snapshot and restore', () => {
  assert.equal(api.snapshot, snapshot);
  assert.equal(api.restore, restore);
});

test('mountMenu with keepState re-renders and restores the state', async () => {
  const s = setup();
  const holder = s.doc.createElement('div');
  s.doc.body.prepend(holder);
  s.root.remove();
  const h = await mountMenu(holder, fixture, { window: s.win });
  h.setOpen(true);
  const d = parent(holder);
  d.click();
  const h2 = await mountMenu(holder, fixture, { window: s.win, lang: 'fr', keepState: true });
  const root = holder.querySelector('[data-eona-menu]');
  assert.ok(root.classList.contains('is-open'));
  assert.equal(parent(root).getAttribute('aria-expanded'), 'true');
  h2.destroy();
  const h3 = await mountMenu(holder, fixture, { window: s.win });
  assert.equal(holder.querySelector('[data-eona-menu]').classList.contains('is-open'), false);
  h3.destroy();
});

// ---- CSS

const rules = css.replace(/\/\*[^]*?\*\//g, '').split('}').map((r) => r.trim());
const rule = (sel) => rules.filter((r) => r.split('{')[0].split(',').map((x) => x.trim()).includes(sel)).join(';');

test('css: glow spot is built from tokens, behind the links, hidden until .is-glowing', () => {
  const pill = rule('.eona-menu.is-enhanced .site-header__pill');
  assert.match(pill, /position:relative/);
  assert.match(pill, /isolation:isolate/);
  const b = rule('.eona-menu.is-enhanced .site-header__pill::before');
  assert.match(b, /width:40px/);
  assert.match(b, /height:40px/);
  assert.match(b, /radial-gradient/);
  assert.match(b, /color-mix\(in srgb,var\(--eona-white[^)]*\) 80%,transparent\)/);
  assert.match(b, /40%/);
  assert.match(b, /blur\(2px\)/);
  assert.match(b, /opacity:0/);
  assert.match(b, /transition:opacity \.2s/);
  assert.match(b, /pointer-events:none/);
  assert.match(b, /z-index:-1/);
  assert.match(b, /--eona-menu-glow-x/);
  assert.match(rule('.eona-menu.is-enhanced .site-header__pill.is-glowing::before'), /opacity:1/);
});

test('css: glow is removed under reduced motion', () => {
  const m = css.slice(css.indexOf('@media (prefers-reduced-motion:reduce)'));
  assert.match(m, /site-header__pill::before\{display:none/);
});

test('css: submenus fade with a real opacity transition, desktop only, and stay out of the tab order when closed', () => {
  const m = css.slice(css.indexOf('@media (min-width:1024px)'), css.indexOf('@media (max-width:1023px)'));
  const closed = m.split('}').find((r) => r.includes('.eona-menu .eona-menu__sub{')) || '';
  assert.match(closed, /display:block/);
  assert.match(closed, /visibility:hidden/);
  assert.match(closed, /opacity:0/);
  assert.match(closed, /pointer-events:none/);
  assert.match(closed, /transition:opacity \.5s[^;]*,visibility 0s \.5s/);
  const open = m.split('}').find((r) => r.includes('[aria-expanded=true]+.eona-menu__sub')) || '';
  assert.match(open, /visibility:visible/);
  assert.match(open, /opacity:1/);
  assert.match(open, /transition:opacity \.5s/);
  assert.match(css.slice(css.indexOf('@media (prefers-reduced-motion:reduce)')), /transition:none!important/);
});
