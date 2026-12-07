// Form components must stay interactive in React: `checked={false}` without an
// onChange makes React put the box back after every click. Mounts them in jsdom,
// clicks, and checks the state flips.
//
// Usage: node uncontrolled.mjs   (after `npm ci`; exits 1 on failure)

import { JSDOM } from 'jsdom';

import { buildReact } from './lib.mjs';

const dom = new JSDOM('<!doctype html><div id="r"></div>', { pretendToBeVisual: true });
for (const k of ['window', 'document', 'HTMLElement', 'Node', 'Event', 'MouseEvent']) {
  Object.defineProperty(globalThis, k, { value: dom.window[k], configurable: true });
}
Object.defineProperty(globalThis, 'navigator', { value: dom.window.navigator, configurable: true });
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const { createElement, act } = await import('react');
const { createRoot } = await import('react-dom/client');

let failed = 0;
const check = (ok, msg) => {
  if (!ok) failed += 1;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${msg}`);
};

for (const name of ['Checkbox', 'Switch']) {
  const C = await buildReact(name);
  const host = dom.window.document.getElementById('r');
  const errors = [];
  const orig = console.error;
  console.error = (...a) => errors.push(a.join(' '));
  const root = createRoot(host);
  await act(async () => root.render(createElement(C, { id: 'a', label: 'A' })));
  const input = host.querySelector('input');
  await act(async () => input.click());
  check(input.checked === true, `${name}: first click checks the box`);
  await act(async () => input.click());
  check(input.checked === false, `${name}: second click unchecks it`);
  console.error = orig;
  check(errors.length === 0, `${name}: React logged no controlled-input warning ${errors.join('|')}`);
  await act(async () => root.unmount());
}

const T = await buildReact('TextInput');
const host = dom.window.document.getElementById('r');
const root = createRoot(host);
await act(async () => root.render(createElement(T, { id: 't', value: 'init' })));
const input = host.querySelector('input');
check(input.value === 'init', 'TextInput: initial value rendered');
input.value = 'typed';
await act(async () => root.render(createElement(T, { id: 't', value: 'init' })));
check(host.querySelector('input').value === 'typed', 'TextInput: a re-render keeps what the user typed');
await act(async () => root.unmount());

const S = await buildReact('SearchInput');
const sroot = createRoot(host);
await act(async () => sroot.render(createElement(S, { id: 's', value: 'init' })));
const sinput = host.querySelector('input');
check(sinput.value === 'init', 'SearchInput: initial value rendered');
sinput.value = 'typed';
await act(async () => sroot.render(createElement(S, { id: 's', value: 'init' })));
check(host.querySelector('input').value === 'typed', 'SearchInput: a re-render keeps what the user typed');
await act(async () => sroot.unmount());

process.exit(failed ? 1 : 0);
