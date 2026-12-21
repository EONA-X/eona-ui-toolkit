use yew::prelude::*;

use crate::atoms::{PillButton, PillButtonKind};

#[derive(Clone, PartialEq)]
pub struct SiteNavLink {
    pub href: AttrValue,
    pub label: AttrValue,
    pub current: bool,
}

impl SiteNavLink {
    pub fn new(href: &'static str, label: &'static str, current: bool) -> Self {
        Self { href: href.into(), label: label.into(), current }
    }
}

/// Top bar shared by every portal page, built like eona-x.eu's `#en-tete`: a
/// standalone logo, a glass pill (25% black, 24px blur) holding the links, and a
/// standalone language chip on the right. Fixed at `top: 2rem`, `top: 0` once
/// `.is-scrolled`.
///
/// Past 200px of scroll (>= 1024px, driven by `site-header.js` or the menu
/// package) the standalone logo and actions fade out and the hidden copies inside
/// the pill fade in. The pill is a three-column grid: logo stuck left, links
/// centred, actions stuck right (`.site-header__logo--pill`, `.site-header__links`,
/// `.site-header__actions--pill`). Sizes follow the live site's clamps, see the
/// `.site-header` custom properties in `components.css`.
///
/// `show_login` reserves room for a future login control and is `false` by
/// default; the `.site-header__actions*` wrappers always render so the scroll
/// script has stable elements. The "EN" mark is a plain span: this portal has
/// one language, so there is nothing to switch.
#[derive(Properties, PartialEq)]
pub struct SiteHeaderProps {
    pub links: Vec<SiteNavLink>,
    #[prop_or_default]
    pub show_login: bool,
}

#[function_component(SiteHeader)]
pub fn site_header(props: &SiteHeaderProps) -> Html {
    html! {
        <header class="site-header">
            <div class="wrap site-header__wrap">
                <a class="site-header__logo site-header__logo--top" href="index.html" aria-label="EONA-X">
                    <img src="logo/logo-transparent.svg" alt="" width="38" height="36" />
                </a>
                <nav class="site-header__pill" aria-label="Developer portal">
                    <a class="site-header__logo site-header__logo--pill" href="index.html" aria-label="EONA-X">
                        <img src="logo/logo-transparent.svg" alt="" width="28" height="27" />
                    </a>
                    <div class="site-header__links">
                        { for props.links.iter().map(|link| {
                            let current: Option<AttrValue> = link.current.then(|| AttrValue::from("page"));
                            html! {
                                <a class="site-header__link" href={link.href.clone()} aria-current={current}>
                                    { &link.label }
                                </a>
                            }
                        }) }
                    </div>
                    <div class="site-header__actions site-header__actions--pill">
                        <span class="site-header__lang">{ "EN" }</span>
                        if props.show_login {
                            <PillButton label="Log in" kind={PillButtonKind::GlassLight} disabled=true />
                        }
                    </div>
                </nav>
                <div class="site-header__actions site-header__actions--top">
                    <span class="site-header__lang">{ "EN" }</span>
                    if props.show_login {
                        <PillButton label="Log in" kind={PillButtonKind::GlassLight} disabled=true />
                    }
                </div>
            </div>
        </header>
    }
}
