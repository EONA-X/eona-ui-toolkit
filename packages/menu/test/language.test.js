// Language switcher: flags, button items, event, glass-pill look.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';
import { ttlToModel } from '../lib/ttl.js';
import { fromJsonLd, jsonldToTriples, MENU_CONTEXT_URL } from '../src/jsonld.js';
import { normalize } from '../src/model.js';
import { renderMenuHtml } from '../src/render.js';
import { enhance } from '../src/behavior.js';
import { mountMenu } from '../src/mount.js';
import { MenuError } from '../src/errors.js';

const css = readFileSync(new URL('../menu.css', import.meta.url), 'utf8');
const M = 'https://eona-x.eu/ontology/ui-toolkit-menu#';

const ALTS = [
  { lang: 'fr', label: { fr: 'Français', en: 'French' }, href: '/fr/', flag: '/img/fr.svg' },
  { lang: 'en', label: { fr: 'Anglais', en: 'English' }, flag: '/img/en.svg' },
  { lang: 'de', label: 'Deutsch', href: '/de/' },
];
const base = (alternates = ALTS) => ({ items: [{ label: 'Home', href: '/' }], actions: [{ kind: 'language', alternates }] });
const errorsOf = (input) => {
  try { normalize(input); } catch (e) { assert.ok(e instanceof MenuError); return e.errors; }
  return [];
};

// ---- model

test('normalize keeps flag; unsafe flag errors at its path', () => {
  const m = normalize(base());
  assert.equal(m.actions[0].alternates[0].flag, '/img/fr.svg');
  assert.equal('flag' in m.actions[0].alternates[2], false);
  const e = errorsOf(base([{ lang: 'fr', label: 'F', href: '/fr/', flag: 'javascript:x' }]));
  assert.deepEqual(e.map((x) => x.path), ['actions[0].alternates[0].flag']);
});

test('alternate without href is valid, unsafe href still errors', () => {
  const a = normalize(base()).actions[0].alternates;
  assert.equal(a[1].href, null);
  assert.equal(a[0].href, '/fr/');
  const e = errorsOf(base([{ lang: 'fr', label: 'F', href: 'javascript:x' }]));
  assert.deepEqual(e.map((x) => x.path), ['actions[0].alternates[0].href']);
});

test('empty or invalid lang errors at .lang', () => {
  for (const lang of ['', 'f', 'fr_FR', 'fr--x', '1fr', 'fr fr']) {
    const e = errorsOf(base([{ lang, label: 'F', href: '/' }]));
    assert.deepEqual(e.map((x) => x.path), ['actions[0].alternates[0].lang'], JSON.stringify(lang));
  }
  assert.deepEqual(errorsOf(base([{ lang: 'zh-Hant-TW', label: 'F' }, { lang: 'fr-CA', label: 'F' }])), []);
});

// ---- Turtle / JSON-LD / vocab

const TTL = `
@prefix menu: <${M}> .
<urn:m> a menu:Menu ;
  menu:items ( [ menu:label "Home" ; menu:href "/" ] ) ;
  menu:actions ( [ a menu:LanguageSwitcher ; menu:alternates (
    [ a menu:Alternate ; menu:lang "fr" ; menu:label "Français"@fr, "French"@en ; menu:href "/fr/" ; menu:flag "/img/fr.svg" ]
    [ a menu:Alternate ; menu:lang "en" ; menu:label "Anglais"@fr, "English"@en ; menu:flag "/img/en.svg" ]
  ) ] ) .`;
const LD = {
  '@context': MENU_CONTEXT_URL,
  '@type': 'Menu',
  items: [{ label: 'Home', href: '/' }],
  actions: [{ '@type': 'LanguageSwitcher', alternates: [
    { '@type': 'Alternate', lang: 'fr', label: { fr: 'Français', en: 'French' }, href: '/fr/', flag: '/img/fr.svg' },
    { '@type': 'Alternate', lang: 'en', label: { fr: 'Anglais', en: 'English' }, flag: '/img/en.svg' },
  ] }],
};

test('Turtle with flag and href-less alternate; JSON-LD equals Turtle', () => {
  const m = ttlToModel(TTL);
  assert.deepEqual(m.actions[0].alternates, [
    { lang: 'fr', label: { fr: 'Français', en: 'French' }, href: '/fr/', flag: '/img/fr.svg', current: false },
    { lang: 'en', label: { fr: 'Anglais', en: 'English' }, href: null, flag: '/img/en.svg', current: false },
  ]);
  assert.deepEqual(fromJsonLd(LD), m);
});

test('flag expands to the menu namespace and is declared in the vocabulary', () => {
  assert.ok(jsonldToTriples(LD).some((t) => t.p === M + 'flag'));
  const rd = (f) => readFileSync(new URL('../vocab/' + f, import.meta.url), 'utf8');
  assert.match(rd('menu.ttl'), /^menu:flag a /m);
  assert.equal(JSON.parse(rd('context.jsonld'))['@context'].flag, 'menu:flag');
});

// ---- render

const dom = (model, opts, extra = '') => {
  const d = new JSDOM('<!doctype html><html><body>' + renderMenuHtml(normalize(model), opts) + extra + '</body></html>');
  return d.window.document;
};

test('toggle: wrapper classes, aria, flag image, code, labels.language', () => {
  const d = dom(base(), { lang: 'fr' });
  const w = d.querySelector('.site-header__actions--top .eona-menu__lang');
  assert.ok(w.classList.contains('eona-menu__lang') && w.classList.contains('eona-menu__language'));
  const b = w.querySelector('button.site-header__lang.eona-menu__disclosure');
  assert.equal(b.getAttribute('aria-expanded'), 'false');
  assert.equal(b.getAttribute('aria-controls'), 'eona-menu-sub-a0');
  assert.equal(b.getAttribute('aria-label'), 'Language: Français');
  assert.equal(b.querySelector('.eona-menu__lang-code').textContent, 'FR');
  const img = b.querySelector('img.eona-menu__flag');
  assert.equal(img.getAttribute('alt'), '');
  assert.equal(img.getAttribute('src'), '/img/fr.svg');
  const no = dom(base([{ lang: 'de', label: 'Deutsch', href: '/de/' }]), { lang: 'de' });
  assert.equal(no.querySelector('.eona-menu__lang button img'), null);
  assert.equal(no.querySelector('.eona-menu__lang-code').textContent, 'DE');
  assert.equal(dom(base(), { lang: 'fr', labels: { language: 'Langue' } }).querySelector('.eona-menu__language button').getAttribute('aria-label'), 'Langue: Français');
});

test('items: links and buttons, aria-current, distinct ids', () => {
  const d = dom(base(), { lang: 'fr' });
  const top = d.querySelector('.site-header__actions--top .eona-menu__language');
  const a = top.querySelector('a.eona-menu__sublink[hreflang="fr"]');
  assert.equal(a.getAttribute('href'), '/fr/');
  assert.equal(a.getAttribute('lang'), 'fr');
  assert.equal(a.querySelector('img.eona-menu__flag').getAttribute('alt'), '');
  const btn = top.querySelector('button.eona-menu__sublink[data-menu-lang="en"]');
  assert.equal(btn.getAttribute('type'), 'button');
  assert.equal(btn.getAttribute('lang'), 'en');
  assert.equal(btn.hasAttribute('href'), false);
  assert.equal(btn.getAttribute('aria-label'), 'Anglais');
  assert.equal(top.querySelector('a[hreflang="de"] img'), null);
  assert.deepEqual([...top.querySelectorAll('[aria-current]')], [a]);
  const en = dom(base(), { lang: 'en' }).querySelector('.eona-menu__language [aria-current]');
  assert.equal(en.getAttribute('data-menu-lang'), 'en');
  const cur = dom(base(ALTS.map((x) => ({ ...x, current: x.lang === 'de' }))), { lang: 'fr' }).querySelector('.eona-menu__language [aria-current]');
  assert.equal(cur.getAttribute('hreflang'), 'de');
  const ids = [...d.querySelectorAll('.eona-menu__language button[aria-controls]')].map((x) => x.getAttribute('aria-controls'));
  assert.deepEqual([...ids].sort(), ['eona-menu-sub-a0', 'eona-menu-sub-a0-pill']);
  for (const id of ids) assert.ok(d.getElementById(id));
});

test('xss: flag and label are escaped', () => {
  const d = dom(base([{ lang: 'en', label: '<b>"x"</b>', flag: '/f.svg" onerror="x' }]), { lang: 'en' });
  assert.equal(d.querySelectorAll('.eona-menu__language [onerror]').length, 0);
  assert.equal(d.querySelector('.eona-menu__language b'), null);
  assert.equal(d.querySelector('.eona-menu__sublink').getAttribute('aria-label'), '<b>"x"</b>');
  assert.equal(d.querySelector('.eona-menu__flag').getAttribute('src'), '/f.svg" onerror="x');
});

// ---- behaviour

function setup({ hover = true, min = true } = {}) {
  const d = new JSDOM('<!doctype html><html><body>' + renderMenuHtml(normalize(base()), { lang: 'fr' }) + '<button id="out">o</button></body></html>');
  const win = d.window;
  win.matchMedia = (q) => ({ matches: q.includes('hover: none') ? !hover : q.includes('hover') ? hover : q.includes('min-width') ? min : false, addEventListener() {}, removeEventListener() {} });
  const root = win.document.querySelector('[data-eona-menu]');
  const h = enhance(root, { window: win, hoverDelay: 0 });
  const box = root.querySelector('.site-header__actions--top .eona-menu__language');
  return { win, doc: win.document, root, h, box, toggle: box.querySelector('.eona-menu__disclosure'), items: [...box.querySelectorAll('.eona-menu__sublink')] };
}
const key = (win, el, k) => el.dispatchEvent(new win.KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }));
const open = (s) => s.toggle.click();

test('button item dispatches eona-menu:language, closes, returns focus', () => {
  const s = setup();
  const seen = [];
  s.doc.addEventListener('eona-menu:language', (e) => seen.push(e.detail));
  open(s);
  assert.equal(s.toggle.getAttribute('aria-expanded'), 'true');
  s.items[1].click();
  assert.deepEqual(seen, [{ lang: 'en' }]);
  assert.equal(s.toggle.getAttribute('aria-expanded'), 'false');
  assert.equal(s.doc.activeElement, s.toggle);
});

test('link item does not dispatch', () => {
  const s = setup();
  const seen = [];
  s.doc.addEventListener('eona-menu:language', (e) => seen.push(e));
  s.doc.addEventListener('eona-menu:action', (e) => seen.push(e));
  open(s);
  s.items[0].addEventListener('click', (e) => e.preventDefault());
  s.items[0].click();
  assert.equal(seen.length, 0);
});

test('drawer: button item closes the drawer and focuses the menu toggle', () => {
  const s = setup({ min: false });
  s.h.setOpen(true);
  const pillBox = s.root.querySelector('.site-header__actions--pill .eona-menu__language');
  pillBox.querySelector('.eona-menu__disclosure').click();
  pillBox.querySelector('button.eona-menu__sublink').click();
  assert.equal(s.root.classList.contains('is-open'), false);
  assert.equal(s.doc.activeElement, s.root.querySelector('.eona-menu__toggle'));
});

test('keyboard: Escape, ArrowDown, Up/Down/Home/End across mixed items, outside pointerdown', () => {
  const s = setup();
  key(s.win, s.toggle, 'ArrowDown');
  assert.equal(s.toggle.getAttribute('aria-expanded'), 'true');
  assert.equal(s.doc.activeElement, s.items[0]);
  key(s.win, s.items[0], 'ArrowDown');
  assert.equal(s.doc.activeElement, s.items[1]);
  key(s.win, s.items[1], 'ArrowDown');
  assert.equal(s.doc.activeElement, s.items[2]);
  key(s.win, s.items[2], 'ArrowDown');
  assert.equal(s.doc.activeElement, s.items[0]);
  key(s.win, s.items[0], 'ArrowUp');
  assert.equal(s.doc.activeElement, s.items[2]);
  key(s.win, s.items[2], 'Home');
  assert.equal(s.doc.activeElement, s.items[0]);
  key(s.win, s.items[0], 'End');
  assert.equal(s.doc.activeElement, s.items[2]);
  key(s.win, s.items[2], 'Escape');
  assert.equal(s.toggle.getAttribute('aria-expanded'), 'false');
  assert.equal(s.doc.activeElement, s.toggle);
  open(s);
  s.doc.getElementById('out').dispatchEvent(new s.win.Event('pointerdown', { bubbles: true }));
  assert.equal(s.toggle.getAttribute('aria-expanded'), 'false');
});

test('hover opens with (hover: hover), not with hover: none', () => {
  let s = setup();
  s.box.dispatchEvent(new s.win.Event('mouseenter'));
  assert.equal(s.toggle.getAttribute('aria-expanded'), 'true');
  s = setup({ hover: false });
  s.box.dispatchEvent(new s.win.Event('mouseenter'));
  assert.equal(s.toggle.getAttribute('aria-expanded'), 'false');
});

test('keepState: open pill list and focused item survive a re-render', async () => {
  const s = setup();
  const holder = s.doc.createElement('div');
  s.doc.body.prepend(holder);
  s.root.remove();
  await mountMenu(holder, base(), { window: s.win, lang: 'fr' });
  const pill = () => holder.querySelector('.site-header__actions--pill .eona-menu__language');
  pill().querySelector('.eona-menu__disclosure').click();
  const items = () => [...pill().querySelectorAll('.eona-menu__sublink')];
  items()[1].focus();
  await mountMenu(holder, base(), { window: s.win, lang: 'en', keepState: true });
  assert.equal(pill().querySelector('.eona-menu__disclosure').getAttribute('aria-expanded'), 'true');
  assert.equal(s.doc.activeElement, items()[1]);
});

// ---- CSS

const flat = css.replace(/\/\*[^]*?\*\//g, '');
const rules = flat.split('}').map((r) => r.trim());
const rule = (sel) => rules.filter((r) => r.split('{')[0].split(',').map((x) => x.trim()).includes(sel)).join(';');
const minBlock = flat.slice(flat.indexOf('@media (min-width:1024px){'));

test('css: expanded colour, flag, card', () => {
  assert.match(rule('.eona-menu .eona-menu__language .site-header__lang[aria-expanded=true]'), /var\(--eona-menu-lang-active,#bfd1fe\)/);
  const f = rule('.eona-menu .eona-menu__flag');
  assert.match(f, /width:18px/);
  assert.match(f, /height:12px/);
  assert.match(f, /border-radius:2px/);
  assert.match(f, /object-fit:cover/);
  assert.match(minBlock, /\.eona-menu__language \.eona-menu__sub\{[^}]*top:calc\(100% \+ \.8rem\)/);
  assert.match(minBlock, /--eona-menu-lang-hover,var\(--eona-blue-royal\)/);
});

test('css: no-JS desktop opens the language list on hover and focus', () => {
  const sel = '.eona-menu:not(.is-enhanced) .eona-menu__language:is(:hover,:focus-within)>.eona-menu__sub';
  assert.ok(flat.split(sel).length >= 3, 'base rule and min-width rule');
  assert.ok(minBlock.includes(sel));
});

test('css: desktop dropdown follows eona-x.eu (card, no shadow, 1.5rem radius, other languages only)', () => {
  const sub = minBlock.match(/\.eona-menu \.eona-menu__language \.eona-menu__sub\{([^}]*)\}/)[1];
  assert.match(sub, /width:100%/);
  assert.match(sub, /padding:var\(--sh-px\)/);
  assert.match(sub, /border:0/);
  assert.match(sub, /box-shadow:none/);
  assert.match(sub, /border-radius:1\.5rem/);
  const link = minBlock.match(/\.eona-menu \.eona-menu__language \.eona-menu__sublink\{([^}]*)\}/)[1];
  assert.match(link, /display:flex/);
  assert.match(link, /gap:\.5rem/);
  assert.match(link, /font-size:1rem/);
  assert.match(link, /font-weight:500/);
  assert.match(link, /line-height:1\.5/);
  assert.match(link, /padding:0/);
  assert.match(css, /\.eona-menu__language \.site-header__lang \.eona-menu__flag\{border-radius:0\}/);
  assert.match(minBlock, /\.eona-menu__language li:has\(>\[aria-current\]\)\{display:none\}/);
});

// ---- exact live-site structure: chip > box(natural width) > toggle + card; code-only items
test('language markup: chip wraps a natural-width box holding toggle and card', () => {
  const html = renderMenuHtml(normalize(base()));
  const d = new JSDOM('<body>' + html + '</body>').window.document;
  const box = d.querySelector('.site-header__actions--top .eona-menu__language > .eona-menu__langbox');
  assert.ok(box);
  const [btn, ul] = box.children;
  assert.equal(btn.tagName, 'BUTTON');
  assert.equal(ul.tagName, 'UL');
  assert.ok(ul.classList.contains('eona-menu__sub'));
  assert.equal(btn.getAttribute('aria-controls'), ul.id);
});

test('language items show the upper-case code; the full name is the aria-label', () => {
  const d = new JSDOM('<body>' + renderMenuHtml(normalize(base())) + '</body>').window.document;
  const fr = d.querySelector('.site-header__actions--top a[hreflang=fr]');
  assert.equal(fr.textContent, 'FR');
  assert.equal(fr.getAttribute('aria-label'), 'French');
  const de = d.querySelector('.site-header__actions--top a[hreflang=de]');
  assert.equal(de.textContent, 'DE');
  assert.equal(de.getAttribute('aria-label'), 'Deutsch');
  assert.equal(fr.querySelector('.eona-menu__flag') !== null, true);
});

test('css: chip lives on the top language wrapper, not on the toggle', () => {
  const chip = css.match(/\.eona-menu \.site-header__actions--top \.eona-menu__language\{([^}]*)\}/)[1];
  assert.match(chip, /width:var\(--sh-w\)/);
  assert.match(chip, /padding:var\(--sh-pad\)/);
  assert.match(chip, /background:rgba\(0,0,0,\.25\)/);
  assert.match(chip, /blur\(1\.5rem\)/);
  assert.match(css, /\.eona-menu \.eona-menu__langbox\{[^}]*position:relative[^}]*flex:none/);
  const sub = minBlock.match(/\.eona-menu \.eona-menu__language \.eona-menu__sub\{([^}]*)\}/)[1];
  assert.match(sub, /left:0/);
  assert.match(sub, /width:100%/);
  assert.doesNotMatch(sub, /max-content/);
});
