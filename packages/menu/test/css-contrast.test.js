// The chips follow eona-x.eu: 25% black glass, 1.5rem blur, no border.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const css = readFileSync(new URL('../menu.css', import.meta.url), 'utf8');
const rule = (sel) => css.split('}').find((r) => r.includes(sel + '{') || r.includes(sel + ',')) || '';
const mobileToggle = css.split('}').find((r) => r.includes('.eona-menu__toggle{display:inline-flex')) || '';

test('mobile toggle uses the same 25% black glass as the pill', () => {
  assert.match(mobileToggle, /background:rgba\(0,0,0,\.25\)/);
  assert.match(mobileToggle, /blur\(1\.5rem\)/);
  assert.doesNotMatch(mobileToggle, /border:1px/);
});

test('no navy chip token is left', () => {
  assert.doesNotMatch(css, /--eona-menu-chip/);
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
