# @eona-x/ui-toolkit-menu

Fixed top menu in the style of the eona-x.eu header: standalone logo, glass pill with links and dropdown submenus, actions on the right. It collapses into the pill on scroll and becomes an off-canvas drawer below 1024px. Vanilla JS, no runtime dependencies. The menu is described in Turtle (resolved at build time) or JSON-LD (loaded at runtime).

Styling comes from `@eona-x/ui-toolkit-css` (`.site-header*`, `.pill-btn*`) plus `menu.css` from this package.

```html
<link rel="stylesheet" href="@eona-x/ui-toolkit-css/tokens.css">
<link rel="stylesheet" href="@eona-x/ui-toolkit-css/components.css">
<link rel="stylesheet" href="@eona-x/ui-toolkit-menu/menu.css">
```

`components.css` scopes every rule under `.eona-ui`, so the menu must sit inside an element with that class. The simplest way is `<body class="eona-ui">`, which also covers the `div` that auto-mount inserts at the top of `body`.

## Runtime: JSON-LD

```html
<script src="menu.js" data-src="/menu.jsonld"></script>
```

`dist/menu.js` is a classic script (about 9.8 KB gzipped). Attributes on its `<script>` tag:

| attribute | meaning |
|---|---|
| `data-src` | URL of the JSON or JSON-LD |
| `data-target` | CSS selector of the mount point. Default `[data-eona-menu-root]`, else a `div` is inserted first in `body` |
| `data-lang` | label language. Default `<html lang>`, then the menu's `lang` |
| `data-current="auto"` | mark the link matching `location.pathname` as current (origin, query and hash are ignored; items marked `external` never match) |
| `data-manual` | do not auto-mount, use `window.EonaMenu` |

Without `data-src`, the first `<script type="application/ld+json" data-eona-menu>` in the page is used, then an inlined config, then existing `[data-eona-menu]` markup (enhance only, for server-rendered output).

As a module:

```js
import { mountMenu } from '@eona-x/ui-toolkit-menu';
await mountMenu('#nav', '/menu.jsonld', { lang: 'fr', currentUrl: location.pathname });
```

### Options

`mountMenu(target, source, opts)` passes `opts` on to `enhance(root, opts)`. Each behaviour option has a `data-*` attribute on the `[data-eona-menu]` root as fallback (for server-rendered markup); the bundle takes `data-glow` on its own `<script>` tag.

| option | attribute | default | meaning |
|---|---|---|---|
| `breakpoint` | `data-breakpoint` | `1024` | width in px from which the menu is the desktop pill |
| `collapseOffset` | `data-collapse-offset` | `200` | scroll distance in px after which the header collapses (`is-scrolled`). `'auto'` is the default 200. Either way the value is clamped to what the page can scroll (see below) |
| `hoverDelay` | | `150` | ms before a hover-opened submenu closes |
| `glow` | `data-glow` | off | mouse-following highlight on the pill (`data-glow="false"` is off) |
| `keepState` | | `false` | `mountMenu` only: when it re-renders, carry over the drawer, open submenu and focus (see below) |
| `labels.language` | | `'Language'` | prefix of the language toggle's accessible name (`Language: Français`); `labels.menu` and `labels.submenu` work the same way |
| `window` | | `window` | window to use (tests, iframes) |

Exports: `mountMenu`, `loadMenu`, `renderMenuHtml`, `enhance`, `snapshot`, `restore`, `normalize`, `validate`, `fromJsonLd`, `jsonldToTriples`, `graphToModel`, `safeHref`, `pickLabel`, `escapeHtml`, `setAccount`, `MENU_CONTEXT`, `MENU_CONTEXT_URL`, `MenuError`.

## Build time: Turtle

```sh
npx eona-menu-ttl menu.ttl -o menu.json        # Turtle to normalized JSON
npx eona-menu-build --config menu.ttl --name eona-x   # dist/menu.eona-x.js, model inlined
```

`dist/menu.<name>.js` needs no fetch: it renders the menu on load. `--config` also accepts `.json` and `.jsonld`. Write site-relative hrefs as string literals (`menu:href "/fr/"`): an IRI such as `</fr/>` is resolved against the base, which is a `file:` URL when building from a file.

## Vocabulary

Namespace `https://eona-x.eu/ontology/ui-toolkit-menu#` (`vocab/menu.ttl`, the `eonax-ui-toolkit-menu` v0.2.0 ontology). The JSON-LD context is built in (`https://eona-x.eu/ontology/ui-toolkit-menu/context.jsonld`, also `vocab/context.jsonld`) and is never fetched.

Legacy alias: versions up to 0.10.x used `https://eona-x.eu/ns/menu#` and `https://eona-x.eu/ns/menu/context.jsonld`. The reader still accepts both and maps them to the terms above, so existing Turtle and JSON-LD files keep working; the context URL is not fetched either. Switch your files to the new namespace. The alias will be removed in 1.0.

- Classes: `Menu`, `Item`, `Logo`, `LinkAction`, `LanguageSwitcher`, `Alternate`, `AccountAction`, `AccountItem`.
- Menu: `lang`, `ariaLabel`, `breakpoint` (1024), `collapseOffset` (200; integer), `logo`, `items`, `actions`.
- Item: `label` (one per language), `href`, `current`, `external`, `children`. Maximum depth 2.
- Logo: `href`, `src`, `srcCompact`, `label`, `width`, `height`.
- Action: `LinkAction` (`label`, `href`, `variant` = `glass` or `solid`), `LanguageSwitcher` (`alternates`, each with `lang`, `label`, `href` (optional), `flag`, `current`; see below) or `AccountAction` (`label`, `initials`, `image`, `accountItems`, each with `label` and `href` or `action`; see below).
- Order: `items`, `children`, `actions`, `alternates` take an `rdf:List`. The singular forms (`item`, `child`, `action`, `alternate`) are unordered and sorted by `menu:order`.

```json
{
  "@context": "https://eona-x.eu/ontology/ui-toolkit-menu/context.jsonld",
  "@type": "Menu",
  "lang": "en",
  "items": [
    {"label": {"en": "News"}, "href": "/news/"},
    {"label": {"en": "Data space"}, "children": [{"label": {"en": "Docs"}, "href": "https://docs.eona-x.eu/", "external": true}]}
  ]
}
```

A plain JSON object in the normalized shape (`version: 1`) is accepted too.

## Language switcher

A `LanguageSwitcher` action shows the current language code (with its flag, if any) in a glass pill that opens a list of alternates. Each alternate has `lang` (BCP 47), `label`, optional `href`, optional `flag` (image URL) and `current`. With `href` the item is a link (`hreflang`, `lang`); without it, a button. Both can be mixed.

```json
{"@type": "LanguageSwitcher", "alternates": [
  {"@type": "Alternate", "lang": "fr", "label": {"fr": "Français", "en": "French"}, "href": "/fr/", "flag": "/img/fr.svg"},
  {"@type": "Alternate", "lang": "en", "label": {"fr": "Anglais", "en": "English"}, "flag": "/img/en.svg"}
]}
```

```turtle
[ a menu:LanguageSwitcher ; menu:alternates (
  [ a menu:Alternate ; menu:lang "fr" ; menu:label "Français"@fr ; menu:href "/fr/" ; menu:flag "/img/fr.svg" ]
  [ a menu:Alternate ; menu:lang "en" ; menu:label "English"@en ]
) ]
```

Clicking a button item closes the list and fires a bubbling `eona-menu:language` event with `detail.lang`. The toolkit does nothing else; the page decides. Link items just navigate and fire nothing.

```js
document.addEventListener('eona-menu:language', (e) => {
  setLanguage(e.detail.lang);
  mountMenu('#nav', model, { lang: e.detail.lang, keepState: true });
});
```

English and French flags (`en`, `fr`, also for tags such as `fr-CA`) are built in, 18x12, shown in the toggle and the list. `flag` (an image URL you host) overrides them and is the way to add other languages; a language without a flag shows only its code in upper case (`FR`). When switching at runtime, omit `current` from the model and pass the `lang` option: the current item is the one whose `lang` equals it (`mountMenu(..., {keepState: true, lang})` keeps the list open and the focus).

## Account action

An avatar button that opens a dropdown, for a signed-in user. It is an action like the link and the language switcher, in the top strip and in the pill, and it opens on hover, click and keyboard like the language switcher.

```js
{
  kind: 'account',
  label: {en: 'Account', fr: 'Compte'},          // accessible name of the avatar button
  initials: 'AB',                                // default '?'
  image: '/avatar.png',                          // optional, replaces the initials
  items: [
    {label: {en: 'Profile'}, href: '/me'},       // link
    {label: {en: 'Log out'}, action: 'logout'}   // button
  ]
}
```

An item has `label` and exactly one of `href` (a link, same rules as elsewhere) or `action` (a button id matching `[a-zA-Z0-9_-]+`). At least one item is required. `image` is checked like any href.

In JSON-LD:

```json
{"@type": "AccountAction", "label": {"en": "Account"}, "initials": "AB",
 "accountItems": [
   {"@type": "AccountItem", "label": {"en": "Profile"}, "href": "/me"},
   {"@type": "AccountItem", "label": {"en": "Log out"}, "action": "logout"}
 ]}
```

In Turtle:

```turtle
[ a menu:AccountAction ;
  menu:label "Account"@en ;
  menu:initials "AB" ;
  menu:accountItems (
    [ a menu:AccountItem ; menu:label "Profile"@en ; menu:href "/me" ]
    [ a menu:AccountItem ; menu:label "Log out"@en ; menu:action "logout" ]
  ) ]
```

Both go into the `menu:actions` / `actions` list. `menu:image` and `menu:initials` are optional.

Clicking an action button closes the dropdown, returns focus to the avatar and dispatches a bubbling `CustomEvent` from the button. The toolkit does not act on it:

```js
document.addEventListener('eona-menu:action', (e) => {
  if (e.detail.action === 'logout') location.assign('/logout');
});
```

The initials and image are usually known only at runtime. `setAccount(root, {initials, label, image})` updates every avatar inside the menu root, before or after `enhance`; omitted fields are left alone, `image: null` goes back to the initials. Text is set with `textContent` and `setAttribute`, the image through a created `<img>` and only if its href is safe. It returns the number of avatars updated. `enhance()` returns it as `setAccount({...})`, and `window.EonaMenu.setAccount(root, {...})` is available with the bundle.

```js
import { setAccount } from '@eona-x/ui-toolkit-menu';
setAccount(document.querySelector('[data-eona-menu]'), {initials: 'JD', label: 'Account of Jane Doe'});
```

Without JavaScript the avatar and the action buttons are hidden below the breakpoint; links stay.

## Behaviour and accessibility

- Disclosure buttons use `aria-expanded` and `aria-controls`. Escape closes and returns focus. Arrow keys, Home and End move between sublinks. Hover opens on pointer devices only.
- Drawer: focus moves into the panel, Tab is trapped between the toggle and the panel, Escape and link clicks close it, and `html` gets `eona-menu-lock`.
- Without JavaScript (no `.is-enhanced` on the root), above the breakpoint submenus open on hover and focus. Below it the menu is static: the toggle, the chevrons and the icon and language disclosure buttons are hidden (a parent item without a link keeps its label as an inactive button above its expanded submenu), the panel stays in the header flow, every submenu is expanded inline and the actions stay visible, so every link is reachable by tap and Tab; the header is in the page flow (`position: relative`) so it does not cover the content. The drawer rules apply only under `.is-enhanced`.
- Collapse threshold: the header collapses when `scrollY` exceeds `min(collapseOffset, max(scrollable height - viewport height - 8, 1))`, recomputed on scroll and resize. On a page taller than the offset plus a viewport this is the plain `collapseOffset`; on a short page it still fires before the bottom. The `collapseOffset` in a Turtle or JSON-LD model stays a positive integer; `'auto'` is accepted by the option and the attribute only.
- Hover glow (`glow: true`): a 40px soft white spot follows the mouse over `.site-header__pill`. `enhance` sets `--eona-menu-glow-x` and `--eona-menu-glow-y` (px, relative to the pill) and `is-glowing` on `pointermove` (mouse only, throttled with `requestAnimationFrame`) and removes the class on `pointerleave`. The spot is drawn by `menu.css` (`::before` under the links, colours from `--eona-white`). With `prefers-reduced-motion: reduce` or `(hover: none)` no listener is attached; `destroy()` removes listeners, class and variables. Calling `enhance` twice on the same root attaches one set of listeners.
- Submenus fade in and out over .5s on desktop (opacity, with `visibility` switched after the fade so closed submenus leave the tab order). Reduced motion turns the fade off.
- Re-rendering the header, for example on a language change, drops the drawer, the open submenu and the focus. `snapshot(root)` records them before the HTML is replaced and `restore(root, handle, snap)` reapplies them to the new root after `enhance`; `mountMenu(..., { keepState: true })` does both. The focus is matched by `id`, else by position among the links and buttons.

```js
const snap = snapshot(root);
root.parentNode.innerHTML = renderMenuHtml(model, { lang: 'fr' });
const root2 = document.querySelector('[data-eona-menu]');
restore(root2, enhance(root2), snap);
```

- Language switcher without JavaScript: button items are hidden and link items stay reachable; above the breakpoint the list opens on hover and keyboard focus.
- Reduced motion is honoured in CSS.

## Security

Every text node and attribute is HTML-escaped. Hrefs are limited to `http`, `https`, `mailto`, `tel` and scheme-less values; anything else (`javascript:`, `data:`, ...) fails validation. Remote JSON-LD contexts are never fetched.

## Background

At the top of a page on desktop the menu sits on a fixed navy strip. Once scrolled, and on mobile, the pill, language chip and hamburger use an opaque-ish navy glass so they stay legible over any page background. Override it with `--eona-menu-chip` (default `rgba(9,27,59,.82)`). The language switcher is a translucent dark glass pill; its open state and the hover colour of its items use `--eona-menu-lang-active` (default `--eona-logo-light-blue`) and `--eona-menu-lang-hover` (default `--eona-blue-action`).
