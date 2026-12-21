// Built-in en and fr flags for the language switcher; an explicit `flag` wins.
import test from 'node:test';
import assert from 'node:assert/strict';
import { JSDOM } from 'jsdom';
import { normalize } from '../src/model.js';
import { renderMenuHtml } from '../src/render.js';
import { FLAGS } from '../src/flags.js';

const doc = (alts, o) => new JSDOM('<body>' + renderMenuHtml(normalize({ items: [{ label: 'H', href: '/' }], actions: [{ kind: 'language', alternates: alts }] }), o) + '</body>').window.document;

test('FLAGS has en and fr as SVG data URIs', () => {
  assert.deepEqual(Object.keys(FLAGS).sort(), ['en', 'fr']);
  for (const v of Object.values(FLAGS)) assert.match(v, /^data:image\/svg\+xml,/);
});

test('en and fr get a built-in flag in the toggle and the list, sized 18x12', () => {
  const d = doc([{ lang: 'en', label: 'English', href: '/en/', current: true }, { lang: 'fr', label: 'Français', href: '/fr/' }]);
  const t = d.querySelector('.site-header__actions--top button.site-header__lang img.eona-menu__flag');
  assert.equal(t.getAttribute('src'), FLAGS.en);
  assert.equal(t.getAttribute('width'), '18');
  assert.equal(t.getAttribute('height'), '12');
  assert.equal(d.querySelector('.site-header__actions--top a[hreflang=fr] img.eona-menu__flag').getAttribute('src'), FLAGS.fr);
});

test('regional tags use the base language flag', () => {
  const d = doc([{ lang: 'fr-CA', label: 'Canadien', href: '/ca/', current: true }]);
  assert.equal(d.querySelector('img.eona-menu__flag').getAttribute('src'), FLAGS.fr);
});

test('an explicit flag wins; other languages stay without a flag', () => {
  const d = doc([{ lang: 'en', label: 'English', href: '/en/', current: true, flag: '/img/own.svg' }, { lang: 'de', label: 'Deutsch', href: '/de/' }]);
  assert.equal(d.querySelector('button.site-header__lang img').getAttribute('src'), '/img/own.svg');
  assert.equal(d.querySelector('a[hreflang=de] img'), null);
});
