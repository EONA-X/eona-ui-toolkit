//! The `Switch` off track must stay distinguishable from the on track in dark
//! mode (WCAG 1.4.11). There both `--eona-text-muted` and `--eona-accent` are
//! lavender, so a filled off track equals the checked track. Dark therefore
//! draws the off track as an outline: transparent fill, 1px muted ring, muted
//! thumb. The values come from three tokens, not a `data-theme` selector in
//! `components.css`, because `xtask` scopes every component rule under
//! `.eona-ui` and that would put the attribute selector below the scope root.

use eona_ui_toolkit::{COMPONENTS_CSS, TOKENS_CSS};

fn dark_block() -> &'static str {
    let a = TOKENS_CSS.find(":root[data-theme=\"dark\"] {").expect("dark block");
    let rest = &TOKENS_CSS[a..];
    &rest[..rest.find("\n}").expect("dark block end")]
}

fn light_part() -> &'static str {
    &TOKENS_CSS[..TOKENS_CSS.find(":root[data-theme=\"dark\"] {").unwrap()]
}

fn decl(css: &str, name: &str) -> String {
    let i = css.find(&format!("{name}:")).unwrap_or_else(|| panic!("{name} not declared"));
    let rest = &css[i + name.len() + 1..];
    rest[..rest.find(';').unwrap()].trim().to_string()
}

fn rule(selector: &str) -> &'static str {
    let i = COMPONENTS_CSS.find(selector).unwrap_or_else(|| panic!("no rule {selector}"));
    let rest = &COMPONENTS_CSS[i..];
    let open = rest.find('{').unwrap();
    &rest[open..rest.find('}').unwrap()]
}

#[test]
fn dark_off_track_is_an_outline() {
    let d = dark_block();
    assert_eq!(decl(d, "--eona-switch-off-track"), "transparent");
    assert_eq!(decl(d, "--eona-switch-off-ring"), "var(--eona-text-muted)");
    assert_eq!(decl(d, "--eona-switch-off-thumb"), "var(--eona-text-muted)");
}

#[test]
fn light_off_track_is_unchanged() {
    let l = light_part();
    assert_eq!(decl(l, "--eona-switch-off-track"), "var(--eona-text-muted)");
    assert_eq!(decl(l, "--eona-switch-off-ring"), "transparent");
    assert_eq!(decl(l, "--eona-switch-off-thumb"), "var(--eona-surface-raised)");
}

#[test]
fn track_reads_the_tokens_without_changing_size() {
    let t = rule(".eona-switch__track {");
    assert!(t.contains("background: var(--eona-switch-off-track)"), "{t}");
    assert!(t.contains("box-shadow: inset 0 0 0 1px var(--eona-switch-off-ring)"), "{t}");
    assert!(!t.contains("border:"), "a border would change the track size: {t}");
    assert!(t.contains("width: 40px; height: 24px"), "{t}");
    assert!(rule(".eona-switch__thumb {").contains("background: var(--eona-switch-off-thumb)"));
}

#[test]
fn checked_state_stays_accent_without_ring() {
    let t = rule(".eona-switch__input:checked + .eona-switch__label .eona-switch__track");
    assert!(t.contains("background: var(--eona-accent)"), "{t}");
    assert!(t.contains("box-shadow: none"), "{t}");
    let th = rule(".eona-switch__input:checked + .eona-switch__label .eona-switch__thumb");
    assert!(th.contains("background: var(--eona-accent-contrast)"), "{th}");
}

#[test]
fn focus_and_disabled_survive() {
    assert!(rule(".eona-switch__input:focus-visible + .eona-switch__label .eona-switch__track")
        .contains("outline: 2px solid var(--eona-accent)"));
    assert!(rule(".eona-switch__input:disabled + .eona-switch__label").contains("opacity: .55"));
}
