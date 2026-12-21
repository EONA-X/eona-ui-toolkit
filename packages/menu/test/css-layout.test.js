// The header matches eona-x.eu: 25% black glass, 24px blur, and a three-column pill
// (logo left, links centred, actions right) once the outer pieces are gathered into it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const base = readFileSync(new URL('../../css/components.css', import.meta.url), 'utf8');
const menu = readFileSync(new URL('../menu.css', import.meta.url), 'utf8');
const body = (css, sel) => {
  const m = css.match(new RegExp('(?:^|[{}])\\s*' + sel.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\s*\\{([^}]*)\\}'));
  assert.ok(m, 'missing rule ' + sel);
  return m[1];
};

test('pill and language chip are 25% black glass with a 1.5rem blur and no border', () => {
  for (const sel of ['.eona-ui .site-header__pill', '.eona-ui .site-header__lang']) {
    const r = body(base, sel);
    assert.match(r, /background:\s*rgba\(0,\s*0,\s*0,\s*\.25\)/, sel);
    assert.match(r, /blur\(1\.5rem\)/, sel);
    assert.doesNotMatch(r, /border:\s*1px/, sel);
  }
});

test('the scrolled state does not repaint the chips', () => {
  assert.doesNotMatch(menu, /is-scrolled \.site-header__pill/);
  assert.doesNotMatch(menu, /rgba\(9,\s*27,\s*59/);
});

test('pill is a three-column grid with left / centre / right alignment', () => {
  assert.match(body(base, '.eona-ui .site-header__pill'), /display:\s*grid/);
  assert.match(body(base, '.eona-ui .site-header__pill'), /grid-template-columns:\s*auto minmax\(0,\s*1fr\) auto/);
  assert.match(body(base, '.eona-ui .site-header__logo--pill'), /justify-self:\s*start/);
  assert.match(body(base, '.eona-ui .site-header__links'), /justify-self:\s*center/);
  assert.match(body(base, '.eona-ui .site-header__actions--pill'), /justify-self:\s*end/);
});

test('header row is three columns: logo, centred pill, actions on the right', () => {
  const r = body(base, '.eona-ui .site-header > .site-header__wrap');
  assert.match(r, /grid-template-columns:\s*1fr auto 1fr/);
  assert.match(r, /padding:\s*0 48px/);
});

test('dimensions come from the live site clamps', () => {
  assert.match(base, /--sh-w:\s*clamp\(5\.2083rem/);
  assert.match(base, /--sh-pad:\s*clamp\(\.41667rem/);
  assert.match(body(base, '.eona-ui .site-header__logo--top'), /width:\s*var\(--sh-w\)/);
  assert.match(body(base, '.eona-ui .site-header__logo--top'), /aspect-ratio:\s*68\s*\/\s*64/);
  assert.match(body(base, '.eona-ui .site-header.is-scrolled .site-header__logo--pill'), /width:\s*3\.125rem/);
});

test('below 1024px the pill is a flex box, so the drawer and the stacked layout keep working', () => {
  const i = base.indexOf('@media (max-width: 1023px) {\n  .eona-ui .site-header__pill');
  assert.ok(i > 0);
  assert.match(base.slice(i, i + 200), /display:\s*flex/);
});
