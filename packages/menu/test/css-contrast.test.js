// The chips must stay legible over any page background: they cannot be white-on-white.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const css = readFileSync(new URL('../menu.css', import.meta.url), 'utf8');
const rule = (sel) => css.split('}').find((r) => r.includes(sel + '{') || r.includes(sel + ',')) || '';
const mobileToggle = css.split('}').find((r) => r.includes('.eona-menu__toggle{display:inline-flex')) || '';

test('chip background is a themable navy glass, not translucent white', () => {
  assert.match(css, /--eona-menu-chip/);
  assert.match(css, /rgba\(9,\s*27,\s*59/);
});

test('scrolled pill and language chip use the chip background', () => {
  const r = rule('.eona-menu.is-scrolled .site-header__pill');
  assert.match(r, /var\(--eona-menu-chip/);
  assert.match(rule('.eona-menu.is-scrolled .site-header__lang'), /var\(--eona-menu-chip/);
});

test('mobile toggle uses the chip background', () => {
  assert.match(mobileToggle, /var\(--eona-menu-chip/);
});

test('account avatar is a round chip with a covering image', () => {
  const r = rule('.eona-menu .site-header__lang.eona-menu__avatar');
  assert.match(r, /min-width:2rem/);
  assert.match(r, /height:2rem/);
  assert.match(r, /border-radius:50%/);
  assert.match(r, /justify-content:center/);
  assert.match(r, /align-items:center/);
  assert.match(r, /padding:0/);
  assert.match(rule('.eona-menu .eona-menu__avatar img'), /object-fit:cover/);
});

test('sublink buttons look like the link variant', () => {
  const r = rule('.eona-menu button.eona-menu__sublink');
  assert.match(r, /border:0/);
  assert.match(r, /background:transparent/);
  assert.match(r, /width:100%/);
  assert.match(r, /text-align:left/);
  assert.match(r, /font:inherit/);
  assert.match(css, /\.eona-menu button:focus-visible/);
});

test('account dropdown is right aligned like the language switcher', () => {
  assert.match(rule('.eona-menu .eona-menu__lang .eona-menu__sub'), /right:0/);
});
