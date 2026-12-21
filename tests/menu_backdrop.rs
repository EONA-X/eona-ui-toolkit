//! The dark backdrop above the transparent site header belongs to the hero: it is
//! anchored to the top of the document, so it scrolls away with the hero, and a page
//! without a hero gets dark glass chips instead of a band.
use eona_ui_toolkit::COMPONENTS_CSS;

/// The declaration block of the first rule whose selector list contains `selector`.
fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let start = css
        .find(selector)
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let open = css[start..].find('{').expect("a block") + start;
    let close = css[open..].find('}').expect("a closing brace") + open;
    &css[open + 1..close]
}

#[test]
fn the_backdrop_is_anchored_to_the_document_and_only_with_a_hero() {
    let block = rule(COMPONENTS_CSS, "html > body:has(.hero, .libhero, .hero-filter)::before {");
    assert!(block.contains("position: absolute"), "{block}");
    assert!(!block.contains("fixed"), "{block}");
    assert!(block.contains("top: 0"), "{block}");
    assert!(block.contains("var(--eona-navy-deep)"), "{block}");
}

#[test]
fn the_backdrop_is_not_painted_by_the_header_any_more() {
    assert!(
        !COMPONENTS_CSS.contains(".site-header::before"),
        "the viewport-fixed backdrop is gone"
    );
    assert!(!COMPONENTS_CSS.contains(".site-header.is-scrolled::before"));
}

#[test]
fn without_a_hero_the_chips_are_dark_glass() {
    let block = rule(
        COMPONENTS_CSS,
        "html > body:not(:has(.hero, .libhero, .hero-filter)) .site-header__lang {",
    );
    assert!(block.contains("--eona-menu-chip"), "{block}");
}
