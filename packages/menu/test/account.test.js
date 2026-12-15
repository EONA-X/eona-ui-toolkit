// The account action from Turtle, JSON-LD and raw triples.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ttlToModel } from '../lib/ttl.js';
import { fromJsonLd, jsonldToTriples, MENU_CONTEXT_URL } from '../src/jsonld.js';
import { graphToModel } from '../src/rdf.js';
import { normalize } from '../src/model.js';
import { MenuError } from '../src/errors.js';

const TTL = `
@prefix menu: <https://eona-x.eu/ontology/ui-toolkit-menu#> .
<urn:m> a menu:Menu ;
  menu:items ( [ menu:label "Home" ; menu:href "/" ] ) ;
  menu:actions (
    [ a menu:AccountAction ;
      menu:label "Compte"@fr, "Account"@en ;
      menu:initials "AB" ;
      menu:image "/me.png" ;
      menu:accountItems (
        [ a menu:AccountItem ; menu:label "Profil"@fr, "Profile"@en ; menu:href "/me" ]
        [ a menu:AccountItem ; menu:label "Sortir"@fr, "Log out"@en ; menu:action "logout" ]
      ) ]
  ) .`;

const LD = {
  '@context': MENU_CONTEXT_URL,
  '@type': 'Menu',
  items: [{ label: 'Home', href: '/' }],
  actions: [{
    '@type': 'AccountAction',
    label: { fr: 'Compte', en: 'Account' },
    initials: 'AB',
    image: '/me.png',
    accountItems: [
      { '@type': 'AccountItem', label: { fr: 'Profil', en: 'Profile' }, href: '/me' },
      { '@type': 'AccountItem', label: { fr: 'Sortir', en: 'Log out' }, action: 'logout' },
    ],
  }],
};

const EXPECTED = { id: 'a0', kind: 'account', label: { fr: 'Compte', en: 'Account' }, initials: 'AB', image: '/me.png', items: [
  { label: { fr: 'Profil', en: 'Profile' }, href: '/me', action: null },
  { label: { fr: 'Sortir', en: 'Log out' }, href: null, action: 'logout' }] };

test('Turtle account action', () => {
  assert.deepEqual(ttlToModel(TTL).actions, [EXPECTED]);
});

test('JSON-LD account action equals Turtle', () => {
  assert.deepEqual(fromJsonLd(LD).actions, [EXPECTED]);
  assert.deepEqual(fromJsonLd(LD), ttlToModel(TTL));
});

test('account action alongside language switcher and link, order kept', () => {
  const ttl = TTL.replace('menu:actions (', 'menu:actions ( [ a menu:LinkAction ; menu:label "L" ; menu:href "/l" ] [ a menu:LanguageSwitcher ; menu:alternates ( [ menu:lang "en" ; menu:label "EN" ; menu:href "/en/" ] ) ]');
  assert.deepEqual(ttlToModel(ttl).actions.map((a) => a.kind), ['link', 'language', 'account']);
});

test('account defaults: no initials, no image', () => {
  const ttl = TTL.replace('menu:initials "AB" ;', '').replace('menu:image "/me.png" ;', '');
  const a = ttlToModel(ttl).actions[0];
  assert.equal(a.initials, '?');
  assert.equal(a.image, null);
});

test('account invalid sources are rejected by the model', () => {
  assert.throws(() => ttlToModel(TTL.replace('menu:action "logout"', 'menu:action "logout" ; menu:href "/x"')), MenuError);
  assert.throws(() => ttlToModel(TTL.replace('menu:action "logout"', 'menu:action "a b"')), MenuError);
  assert.throws(() => ttlToModel(TTL.replace('menu:image "/me.png"', 'menu:image "javascript:x"')), MenuError);
  assert.throws(() => ttlToModel(TTL.replace(/menu:accountItems \([\s\S]*\) \]/, 'menu:accountItems ( ) ]')), MenuError);
  assert.throws(() => ttlToModel(TTL.replace(/menu:accountItems \([\s\S]*\) \]/, '')), MenuError);
});

test('JSON-LD terms expand to the menu namespace', () => {
  const M = 'https://eona-x.eu/ontology/ui-toolkit-menu#';
  const ts = jsonldToTriples(LD);
  const has = (p) => ts.some((t) => t.p === M + p);
  for (const p of ['initials', 'image', 'accountItems', 'label', 'href', 'action']) assert.ok(has(p), p);
  assert.ok(ts.some((t) => t.o.value === M + 'AccountAction'));
  assert.ok(ts.some((t) => t.o.value === M + 'AccountItem'));
});

test('graphToModel reads account items from the list only, untyped items are fine', () => {
  const m = graphToModel(jsonldToTriples({ ...LD, actions: [{ '@type': 'AccountAction', label: 'A', accountItems: [{ label: 'X', action: 'x' }] }] }));
  assert.equal(m.actions[0].kind, 'account');
  assert.deepEqual(normalize(m).actions[0].items, [{ label: { '': 'X' }, href: null, action: 'x' }]);
});

test('vocab and context declare the new terms', () => {
  const rd = (f) => readFileSync(new URL('../vocab/' + f, import.meta.url), 'utf8');
  const v = rd('menu.ttl');
  for (const t of ['AccountAction', 'AccountItem', 'initials', 'image', 'accountItems']) assert.match(v, new RegExp('^menu:' + t + ' a ', 'm'), t);
  const ctx = JSON.parse(rd('context.jsonld'))['@context'];
  assert.equal(ctx.AccountAction, 'menu:AccountAction');
  assert.equal(ctx.initials, 'menu:initials');
  assert.equal(ctx.accountItems['@container'], '@list');
});
