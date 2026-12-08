// assets/demo-page.js, application primitives section (#1462, #1463), against
// the SSR markup pinned in tests/app_{data,feedback,shell,nav,overlay,progress}.rs.
// tests/demo_page.rs pins the selectors from the Rust side; this pins the behaviour.

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import { JSDOM } from 'jsdom';

const here = dirname(fileURLToPath(import.meta.url));
const script = readFileSync(join(here, '../../assets/demo-page.js'), 'utf8');

// Source: tests/app_data.rs (Copyable).
const COPY = `<span class="eona-copyable"><code class="eona-copyable__value">did:web:x</code><button type="button" data-copy="did:web:x" class="eona-copyable__copy">Copy</button></span>`;

// Source: tests/nav_primitives.rs (Tabs, TabPanel: b is disabled).
const TABS = `<div id="t" class="eona-tabs"><div role="tablist" aria-label="Asset" class="eona-tabs__list">
<button type="button" role="tab" id="t-tab-a" aria-controls="t-panel-a" aria-selected="true" tabindex="0" data-tab="a" class="eona-tabs__tab">A</button>
<button type="button" role="tab" id="t-tab-b" aria-controls="t-panel-b" aria-selected="false" tabindex="-1" data-tab="b" disabled="disabled" class="eona-tabs__tab">B</button>
<button type="button" role="tab" id="t-tab-c" aria-controls="t-panel-c" aria-selected="false" tabindex="-1" data-tab="c" class="eona-tabs__tab">C</button></div>
<div role="tabpanel" id="t-panel-a" aria-labelledby="t-tab-a" tabindex="0" data-tab="a" class="eona-tabs__panel">PA</div>
<div role="tabpanel" id="t-panel-b" aria-labelledby="t-tab-b" tabindex="0" data-tab="b" class="eona-tabs__panel" hidden>PB</div>
<div role="tabpanel" id="t-panel-c" aria-labelledby="t-tab-c" tabindex="0" data-tab="c" class="eona-tabs__panel" hidden>PC</div></div>`;

// Source: tests/code_tabs.rs (CodeTabs: own handlers, no data-tab).
const CODE_TABS = `<div class="code-block code-tabs"><div class="code-tabs-list" role="tablist" hidden>
<button type="button" role="tab" id="c-tab-yew" aria-selected="true" tabindex="0" data-stack="yew">YEW</button>
<button type="button" role="tab" id="c-tab-svelte" aria-selected="false" tabindex="-1" data-stack="svelte">SVELTE</button></div>
<div role="tabpanel" data-stack="yew"><code>y</code></div><div role="tabpanel" data-stack="svelte" hidden><code>s</code></div></div>`;

// Source: tests/app_feedback.rs (Alert with dismiss, Toast).
const ALERT = `<div role="status" id="al" class="eona-alert eona-alert--info"><div class="eona-alert__body">B</div><button type="button" data-dismiss="alert" aria-label="Dismiss" class="eona-alert__dismiss">✕</button></div>`;
const TOAST = `<div id="to" class="eona-toast"><div role="status" class="eona-alert eona-alert--success"><div class="eona-alert__body">B</div><button type="button" data-dismiss="alert" aria-label="Dismiss" class="eona-alert__dismiss">✕</button></div></div>`;

// Source: tests/app_shell.rs (AppShell, AppMasthead toggle).
const shell = (state) =>
  `<div class="eona-shell" data-sidebar="${state}"><header class="eona-shell__masthead"><button type="button" data-shell-toggle="sb" aria-controls="sb" aria-expanded="false" aria-label="Toggle navigation" class="eona-shell__toggle"><span class="eona-shell__toggle-bars"></span></button></header><nav id="sb" class="eona-shell__sidebar"></nav></div>`;

// Source: tests/app_data.rs (DataTable sort headers).
const TABLE = `<table><thead><tr>
<th aria-sort="none" class="eona-table__th"><button type="button" data-sort="u" class="eona-table__sort">U</button></th>
<th aria-sort="none" class="eona-table__th"><button type="button" data-sort="v" class="eona-table__sort">V</button></th>
<th class="eona-table__th">Plain</th></tr></thead></table>`;

// Source: tests/app_data.rs (Pagination, button variant).
const PAGINATION = `<nav aria-label="Pagination" class="eona-pagination"><ul>
<li class="eona-pagination__edge"><button type="button" data-page="prev" disabled="disabled" class="eona-pagination__link eona-pagination__link--prev">Previous</button></li>
<li><button type="button" data-page="1" aria-current="page" class="eona-pagination__link">1</button></li>
<li><button type="button" data-page="2" class="eona-pagination__link">2</button></li>
<li><button type="button" data-page="3" class="eona-pagination__link">3</button></li>
<li><button type="button" data-page="4" class="eona-pagination__link">4</button></li>
<li class="eona-pagination__edge"><button type="button" data-page="next" class="eona-pagination__link eona-pagination__link--next">Next</button></li></ul></nav>`;

// Source: tests/app_progress.rs (SearchInput).
const SEARCH = `<div class="eona-search"><input id="q" type="search" placeholder="Search" class="eona-input eona-search__input"><button type="button" class="eona-search__clear" data-clear="q" aria-controls="q" aria-label="Clear search">✕</button></div>`;

// Source: tests/app_overlay.rs (Popover x2).
const popover = (id) =>
  `<div class="eona-popover eona-popover--bottom"><button type="button" class="eona-popover__trigger" data-popover-toggle="${id}" aria-controls="${id}" aria-expanded="false">Info ${id}</button><div id="${id}" class="eona-popover__bubble" role="dialog" aria-label="Info" hidden><button type="button" class="eona-popover__close" data-dismiss="popover" aria-label="Close">✕</button><div class="eona-popover__body">Body</div></div></div>`;

// Source: tests/app_overlay.rs (Drawer overlay and inline, with the documented toggle).
const DRAWERS = `<button type="button" class="btn btn-secondary" id="dt" data-drawer-toggle="d1" aria-controls="d1" aria-expanded="false">Open</button>
<aside id="d1" class="eona-drawer" aria-labelledby="d1-title" hidden><header class="eona-drawer__header"><h2 id="d1-title">CEL</h2><button type="button" class="eona-drawer__close" data-dismiss="drawer" aria-label="Close">✕</button></header><div class="eona-drawer__body">B</div></aside>
<button type="button" class="btn btn-secondary" id="dt2" data-drawer-toggle="d2" aria-controls="d2" aria-expanded="true">Inline</button>
<aside id="d2" class="eona-drawer eona-drawer--inline" aria-labelledby="d2-title"><header class="eona-drawer__header"><h2 id="d2-title">IN</h2><button type="button" class="eona-drawer__close" data-dismiss="drawer" aria-label="Close">✕</button></header><div class="eona-drawer__body">B</div></aside>`;

// Source: tests/app_overlay.rs (AppModal, AppModalBody, AppModalFooter) and src/molecules/app_modal.rs (opener).
const MODAL = `<button type="button" class="btn btn-secondary" id="mo" data-modal-open="m" aria-controls="m" aria-haspopup="dialog">Delete</button>
<div id="m" class="eona-modal" hidden><div class="eona-modal__dialog eona-modal__dialog--md" role="dialog" aria-modal="true" aria-labelledby="m-title" tabindex="-1"><header class="eona-modal__header"><h2 id="m-title">T</h2><button type="button" class="eona-modal__close" id="mclose" data-dismiss="modal" aria-label="Close">✕</button></header><div class="eona-modal__body"><p id="mbody">b</p></div><footer class="eona-modal__footer"><button type="button" class="btn" id="mcancel">Cancel</button><button type="button" class="btn" id="mok">OK</button></footer></div></div>`;

// Source: tests/nav_primitives.rs (ActionMenu).
const MENU = `<details id="mn" class="eona-action-menu"><summary class="eona-action-menu__toggle" id="mnsum">Filter</summary><ul class="eona-action-menu__list"><li class="eona-action-menu__entry"><button type="button" data-action="one" class="eona-action-menu__item">One</button></li></ul></details>`;

// Source: tests/app_overlay.rs (Tooltip).
const TOOLTIP = `<span class="eona-tooltip eona-tooltip--top"><button type="button" aria-describedby="tt" class="eona-tooltip__anchor">did</button><span id="tt" role="tooltip" class="eona-tooltip__bubble">tip</span></span>`;

// Source: src/molecules/modal.rs (marketing Modal, inert based).
const MARKETING = `<button type="button" id="mk-open" data-open-modal="mk">Open</button><div id="mk" class="modal" inert><button type="button" id="mk-close" data-close-modal="mk">x</button></div>`;

const ALL =
  COPY + TABS + CODE_TABS + ALERT + TOAST + shell('expanded') + TABLE + PAGINATION + SEARCH +
  popover('p1') + popover('p2') + DRAWERS + MODAL + MENU + TOOLTIP + MARKETING +
  '<button type="button" id="outside">outside</button>';

function page({ body = ALL, wide = true } = {}) {
  const dom = new JSDOM(`<!doctype html><body>${body}</body>`, {
    url: 'https://example.test/',
    runScripts: 'outside-only',
    pretendToBeVisual: true,
  });
  const { window } = dom;
  const copied = [];
  Object.defineProperty(window.navigator, 'clipboard', {
    value: { writeText: (t) => (copied.push(t), Promise.resolve()) },
    configurable: true,
  });
  window.matchMedia = () => ({ matches: wide });
  const timers = [];
  window.setTimeout = (fn, ms) => (timers.push({ fn, ms }), 0);
  window.eval(script);
  const doc = window.document;
  const $ = (sel) => doc.querySelector(sel);
  const $$ = (sel) => Array.from(doc.querySelectorAll(sel));
  const id = (i) => doc.getElementById(i);
  const key = (el, k, opts = {}) => {
    const ev = new window.KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true, ...opts });
    el.dispatchEvent(ev);
    return ev;
  };
  return { window, doc, $, $$, id, key, copied, timers };
}

const tick = () => new Promise((r) => setTimeout(r, 0));
const pageBtn = (p, v) => p.$(`[data-page="${v}"]`);
const current = (p) => p.$$('.eona-pagination [aria-current="page"]').map((b) => b.getAttribute('data-page'));

test('copy: writes the value, sets data-copied, clears it after 1500 ms', async () => {
  const p = page();
  const btn = p.$('[data-copy]');
  btn.click();
  assert.deepEqual(p.copied, ['did:web:x']);
  await tick();
  assert.ok(btn.hasAttribute('data-copied'));
  const t = p.timers.find((x) => x.ms === 1500);
  assert.ok(t, 'a 1500 ms timer was scheduled');
  t.fn();
  assert.equal(btn.hasAttribute('data-copied'), false);
});

test('tabs: click selects, panels flip, arrows wrap past a disabled tab, Home and End', () => {
  const p = page();
  const sel = () => p.$$('#t [role=tab]').filter((t) => t.getAttribute('aria-selected') === 'true').map((t) => t.dataset.tab);
  const shown = () => p.$$('#t [role=tabpanel]').filter((t) => !t.hidden).map((t) => t.dataset.tab);
  p.id('t-tab-c').click();
  assert.deepEqual(sel(), ['c']);
  assert.deepEqual(shown(), ['c']);
  assert.equal(p.id('t-tab-c').getAttribute('tabindex'), '0');
  assert.equal(p.id('t-tab-a').getAttribute('tabindex'), '-1');
  const ev = p.key(p.id('t-tab-c'), 'ArrowRight');
  assert.equal(ev.defaultPrevented, true);
  assert.deepEqual(sel(), ['a']);
  assert.equal(p.doc.activeElement, p.id('t-tab-a'));
  p.key(p.id('t-tab-a'), 'ArrowRight');
  assert.deepEqual(sel(), ['c'], 'skips disabled b');
  p.key(p.id('t-tab-c'), 'ArrowLeft');
  assert.deepEqual(sel(), ['a']);
  p.key(p.id('t-tab-a'), 'End');
  assert.deepEqual(sel(), ['c']);
  p.key(p.id('t-tab-c'), 'Home');
  assert.deepEqual(sel(), ['a']);
  p.id('t-tab-b').click();
  assert.deepEqual(sel(), ['a'], 'disabled tab ignores clicks');
});

test('tabs: a .code-tabs block on the same page is unaffected', () => {
  const p = page();
  p.id('c-tab-svelte').click();
  assert.equal(p.id('c-tab-svelte').getAttribute('aria-selected'), 'true');
  assert.equal(p.id('t-tab-a').getAttribute('aria-selected'), 'true');
  p.key(p.id('c-tab-svelte'), 'ArrowRight');
  assert.equal(p.id('t-tab-a').getAttribute('aria-selected'), 'true');
  assert.equal(p.id('t-tab-c').getAttribute('aria-selected'), 'false');
});

test('dismiss: alert and toast are removed', () => {
  const p = page();
  p.$('#al [data-dismiss]').click();
  assert.equal(p.id('al'), null);
  p.$('#to [data-dismiss]').click();
  assert.equal(p.id('to'), null);
  assert.equal(p.$('.eona-toast'), null);
});

test('shell toggle: expanded <-> collapsed with aria-expanded', () => {
  const p = page({ body: shell('expanded') });
  const sh = p.$('.eona-shell');
  const btn = p.$('[data-shell-toggle]');
  btn.click();
  assert.equal(sh.getAttribute('data-sidebar'), 'collapsed');
  assert.equal(btn.getAttribute('aria-expanded'), 'false');
  btn.click();
  assert.equal(sh.getAttribute('data-sidebar'), 'expanded');
  assert.equal(btn.getAttribute('aria-expanded'), 'true');
});

test('shell toggle: auto collapses when wide, expands when narrow', () => {
  const wide = page({ body: shell('auto'), wide: true });
  wide.$('[data-shell-toggle]').click();
  assert.equal(wide.$('.eona-shell').getAttribute('data-sidebar'), 'collapsed');
  const narrow = page({ body: shell('auto'), wide: false });
  narrow.$('[data-shell-toggle]').click();
  assert.equal(narrow.$('.eona-shell').getAttribute('data-sidebar'), 'expanded');
  assert.equal(narrow.$('[data-shell-toggle]').getAttribute('aria-expanded'), 'true');
});

test('sort: ascending then descending, siblings reset', () => {
  const p = page();
  const [u, v] = p.$$('th[aria-sort]');
  p.$('[data-sort="u"]').click();
  assert.equal(u.getAttribute('aria-sort'), 'ascending');
  p.$('[data-sort="u"]').click();
  assert.equal(u.getAttribute('aria-sort'), 'descending');
  p.$('[data-sort="v"]').click();
  assert.equal(v.getAttribute('aria-sort'), 'ascending');
  assert.equal(u.getAttribute('aria-sort'), 'none');
});

test('page: number, Next, last page disables Next, Previous disabled on first', () => {
  const p = page();
  assert.equal(pageBtn(p, 'prev').disabled, true);
  pageBtn(p, '3').click();
  assert.deepEqual(current(p), ['3']);
  assert.equal(pageBtn(p, 'prev').disabled, false);
  pageBtn(p, 'next').click();
  assert.deepEqual(current(p), ['4']);
  assert.equal(pageBtn(p, 'next').disabled, true);
  pageBtn(p, 'prev').click();
  assert.deepEqual(current(p), ['3']);
  assert.equal(pageBtn(p, 'next').disabled, false);
  pageBtn(p, '1').click();
  assert.deepEqual(current(p), ['1']);
  assert.equal(pageBtn(p, 'prev').disabled, true);
  pageBtn(p, 'prev').click();
  assert.deepEqual(current(p), ['1']);
});

test('clear: empties, fires input, focuses', () => {
  const p = page();
  const input = p.id('q');
  let n = 0;
  input.addEventListener('input', () => n++);
  input.value = 'abc';
  p.$('[data-clear]').click();
  assert.equal(input.value, '');
  assert.equal(n, 1);
  assert.equal(p.doc.activeElement, input);
});

test('popover: toggle, exclusive, outside click, Escape and dismiss', () => {
  const p = page();
  const t1 = p.$('[data-popover-toggle="p1"]');
  const t2 = p.$('[data-popover-toggle="p2"]');
  t1.click();
  assert.equal(p.id('p1').hidden, false);
  assert.equal(t1.getAttribute('aria-expanded'), 'true');
  t2.click();
  assert.equal(p.id('p2').hidden, false);
  assert.equal(p.id('p1').hidden, true);
  assert.equal(t1.getAttribute('aria-expanded'), 'false');
  p.id('outside').click();
  assert.equal(p.id('p2').hidden, true);
  t1.click();
  p.id('p1').querySelector('.eona-popover__body').click();
  assert.equal(p.id('p1').hidden, false, 'click inside keeps it open');
  t1.focus();
  p.key(t1, 'Escape');
  assert.equal(p.id('p1').hidden, true);
  assert.equal(p.doc.activeElement, t1);
  t1.click();
  p.$('#p1 [data-dismiss="popover"]').click();
  assert.equal(p.id('p1').hidden, true);
  assert.equal(t1.getAttribute('aria-expanded'), 'false');
  assert.equal(p.doc.activeElement, t1);
  t1.click();
  t1.click();
  assert.equal(p.id('p1').hidden, true, 'toggle closes');
});

test('drawer: overlay opens and focuses close; Escape closes overlay only; dismiss closes inline', () => {
  const p = page();
  const dt = p.id('dt');
  dt.click();
  assert.equal(p.id('d1').hidden, false);
  assert.equal(dt.getAttribute('aria-expanded'), 'true');
  assert.equal(p.doc.activeElement, p.$('#d1 .eona-drawer__close'));
  p.key(p.doc.activeElement, 'Escape');
  assert.equal(p.id('d1').hidden, true);
  assert.equal(dt.getAttribute('aria-expanded'), 'false');
  assert.equal(p.doc.activeElement, dt);
  assert.equal(p.id('d2').hidden, false, 'inline drawer stays open on Escape');
  p.$('#d2 [data-dismiss="drawer"]').click();
  assert.equal(p.id('d2').hidden, true);
  assert.equal(p.id('dt2').getAttribute('aria-expanded'), 'false');
  p.id('dt').click();
  p.id('dt').click();
  assert.equal(p.id('d1').hidden, true, 'toggle closes');
});

test('modal: open, focus trap, Escape, backdrop, inside click, dismiss', () => {
  const p = page();
  const m = p.id('m');
  const opener = p.id('mo');
  opener.focus();
  opener.click();
  assert.equal(m.hidden, false);
  assert.equal(p.doc.activeElement, p.id('mclose'));
  const last = p.id('mok');
  last.focus();
  let ev = p.key(last, 'Tab');
  assert.equal(ev.defaultPrevented, true);
  assert.equal(p.doc.activeElement, p.id('mclose'));
  ev = p.key(p.id('mclose'), 'Tab', { shiftKey: true });
  assert.equal(ev.defaultPrevented, true);
  assert.equal(p.doc.activeElement, last);
  p.key(last, 'Escape');
  assert.equal(m.hidden, true);
  assert.equal(p.doc.activeElement, opener);

  opener.click();
  m.click();
  assert.equal(m.hidden, true, 'backdrop closes');
  opener.click();
  p.id('mbody').click();
  assert.equal(m.hidden, false, 'inside click keeps it open');
  p.id('mclose').click();
  assert.equal(m.hidden, true);
  assert.equal(p.doc.activeElement, opener);
});

test('modal: Escape closes only the modal when a popover is also open', () => {
  const p = page();
  p.$('[data-popover-toggle="p1"]').click();
  p.id('mo').click();
  // the click on the opener also closed the popover (outside click); reopen to test priority
  p.$('[data-popover-toggle="p1"]').click();
  p.key(p.doc.body, 'Escape');
  assert.equal(p.id('m').hidden, true);
  assert.equal(p.id('p1').hidden, false);
});

test('menu: item click, outside click and Escape close the details', () => {
  const p = page();
  const d = p.id('mn');
  d.open = true;
  p.$('#mn [data-action]').click();
  assert.equal(d.open, false);
  d.open = true;
  p.id('outside').click();
  assert.equal(d.open, false);
  d.open = true;
  p.id('mnsum').focus();
  p.key(p.id('mnsum'), 'Escape');
  assert.equal(d.open, false);
  assert.equal(p.doc.activeElement, p.id('mnsum'));
});

test('tooltip: Escape dismisses only the focused tooltip; mouseout/focusout to outside restores', () => {
  const p = page({ body: ALL + TOOLTIP.replace('id="tt"', 'id="tt2"').replace('aria-describedby="tt"', 'aria-describedby="tt2"') });
  const [tip, other] = p.doc.querySelectorAll('.eona-tooltip');
  p.key(p.doc.body, 'Escape');
  assert.equal(tip.hasAttribute('data-dismissed'), false, 'nothing shown: nothing dismissed');
  assert.equal(other.hasAttribute('data-dismissed'), false);
  const anchor = tip.querySelector('.eona-tooltip__anchor');
  anchor.focus();
  p.key(anchor, 'Escape');
  assert.ok(tip.hasAttribute('data-dismissed'));
  assert.equal(other.hasAttribute('data-dismissed'), false, 'the other tooltip still shows on hover');
  anchor.dispatchEvent(new p.window.MouseEvent('mouseout', { bubbles: true, relatedTarget: p.$('#tt') }));
  assert.ok(tip.hasAttribute('data-dismissed'), 'moving inside keeps it dismissed');
  anchor.dispatchEvent(new p.window.MouseEvent('mouseout', { bubbles: true, relatedTarget: p.id('outside') }));
  assert.equal(tip.hasAttribute('data-dismissed'), false);
  p.key(anchor, 'Escape');
  anchor.dispatchEvent(new p.window.FocusEvent('focusout', { bubbles: true, relatedTarget: null }));
  assert.equal(tip.hasAttribute('data-dismissed'), false);
});

test('escape: a popover inside an overlay drawer closes before the drawer', () => {
  const body =
    popover('p1') +
    `<button type="button" id="dt" data-drawer-toggle="dx" aria-controls="dx" aria-expanded="false">Open</button>` +
    `<aside id="dx" class="eona-drawer" hidden><header><button type="button" class="eona-drawer__close" data-dismiss="drawer">x</button></header><div class="eona-drawer__body">${popover('pin')}</div></aside>` +
    '<button type="button" id="outside">o</button>';
  const p = page({ body });
  p.id('dt').click();
  const t = p.$('[data-popover-toggle="pin"]');
  t.click();
  t.focus();
  p.key(t, 'Escape');
  assert.equal(p.id('pin').hidden, true);
  assert.equal(p.id('dx').hidden, false, 'drawer stays open');
  assert.equal(p.doc.activeElement, t);
  p.key(t, 'Escape');
  assert.equal(p.id('dx').hidden, true);
  assert.equal(p.doc.activeElement, p.id('dt'));
});

test('escape: dismissing a focused tooltip leaves an unrelated drawer and focus alone', () => {
  const p = page();
  p.id('dt').click();
  p.id('d1').hidden = false;
  const anchor = p.$('.eona-tooltip__anchor');
  anchor.focus();
  p.key(anchor, 'Escape');
  assert.ok(p.$('.eona-tooltip').hasAttribute('data-dismissed'));
  assert.equal(p.id('d1').hidden, false);
  assert.equal(p.doc.activeElement, anchor);
});

test('escape: drawer closes only when focus is inside it', () => {
  const p = page();
  p.id('dt').click();
  p.id('outside').focus();
  p.key(p.id('outside'), 'Escape');
  assert.equal(p.id('d1').hidden, false);
});

test('marketing modal with inert still works alongside the delegated listeners', () => {
  const p = page();
  const mk = p.id('mk');
  p.id('mk-open').click();
  assert.equal(mk.hasAttribute('inert'), false);
  p.id('mk-close').click();
  assert.equal(mk.hasAttribute('inert'), true);
});
