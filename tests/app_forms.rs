//! Forms bundle of the application primitives (eona-x/backlog#1462).

use eona_ui_toolkit::*;
use yew::prelude::*;

struct Probe {
    f: fn() -> Html,
}
impl PartialEq for Probe {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Properties for Probe {
    type Builder = ();
    fn builder() -> Self::Builder {
        unreachable!()
    }
}
#[function_component]
fn Host(p: &Probe) -> Html {
    (p.f)()
}
async fn render(f: fn() -> Html) -> String {
    yew::ServerRenderer::<Host>::with_props(move || Probe { f })
        .hydratable(false)
        .render()
        .await
}

fn has(s: &str, needle: &str) {
    assert!(s.contains(needle), "missing `{needle}` in:\n{s}");
}
fn lacks(s: &str, needle: &str) {
    assert!(!s.contains(needle), "unexpected `{needle}` in:\n{s}");
}

// ---- Button ----
#[tokio::test]
async fn button_defaults_are_byte_identical() {
    assert_eq!(
        render(|| html! { <Button label="Go" /> }).await,
        r#"<button type="button" class="btn btn-primary">Go</button>"#
    );
    assert_eq!(
        render(|| html! { <Button label="Go" href="/x" /> }).await,
        r#"<a href="/x" class="btn btn-primary">Go</a>"#
    );
}
#[tokio::test]
async fn button_variants() {
    let s = render(|| html! { <Button label="a" variant={ButtonVariant::Secondary} /> }).await;
    has(&s, r#"class="btn btn-secondary""#);
    let s = render(|| html! { <Button label="a" variant={ButtonVariant::Plain} /> }).await;
    has(&s, r#"class="btn btn-plain""#);
    let s = render(|| html! { <Button label="a" variant={ButtonVariant::Danger} /> }).await;
    has(&s, r#"class="btn btn-danger""#);
    let s = render(|| html! { <Button label="a" variant={ButtonVariant::Ghost} /> }).await;
    has(&s, r#"class="btn btn-ghost""#);
}
#[tokio::test]
async fn button_flags() {
    let s = render(|| html! { <Button label="a" submit=true /> }).await;
    has(&s, r#"type="submit""#);
    let s = render(|| html! { <Button label="a" disabled=true /> }).await;
    has(&s, "disabled");
    let s = render(|| html! { <Button label="a" /> }).await;
    lacks(&s, "disabled");
    let s = render(|| html! { <Button label="a" variant={ButtonVariant::Danger} compact=true /> })
        .await;
    has(&s, r#"class="btn btn-danger btn-compact""#);
    let s = render(|| html! { <Button label="a" action="cancel" /> }).await;
    has(&s, r#"data-action="cancel""#);
    let s = render(|| html! { <Button label="a" /> }).await;
    lacks(&s, "data-action");
    let s =
        render(|| html! { <Button label="a" href="/x" disabled=true submit=true action="go" /> })
            .await;
    lacks(&s, "disabled");
    lacks(&s, "type=");
    has(&s, r#"data-action="go""#);
}

// ---- FormField ----
#[tokio::test]
async fn form_field_wiring() {
    let s = render(|| html! { <FormField id="cid" label="Contract" required=true help="Hint"><input id="cid" /></FormField> }).await;
    has(&s, r#"<div class="eona-field">"#);
    has(&s, r#"<label for="cid" class="eona-field__label">Contract"#);
    has(
        &s,
        r#"<span aria-hidden="true" class="eona-field__required">*</span>"#,
    );
    has(&s, r#"<div class="eona-field__control"><input id="cid""#);
    has(&s, r#"<p id="cid-help" class="eona-field__help">Hint</p>"#);
    lacks(&s, "eona-field__error");
    lacks(&s, "eona-field--invalid");
}
#[tokio::test]
async fn form_field_error_and_bare() {
    let s =
        render(|| html! { <FormField id="x" label="L" error="Bad"><input id="x" /></FormField> })
            .await;
    has(&s, r#"class="eona-field eona-field--invalid""#);
    has(&s, r#"<p id="x-error" class="eona-field__error">Bad</p>"#);
    lacks(&s, "eona-field__required");
    let s = render(|| html! { <FormField id="x" label="L"><input id="x" /></FormField> }).await;
    lacks(&s, "<p");
}
#[test]
fn described_by_cases() {
    assert_eq!(field_described_by("a", false, false), None);
    assert_eq!(
        field_described_by("a", true, false).as_deref(),
        Some("a-help")
    );
    assert_eq!(
        field_described_by("a", false, true).as_deref(),
        Some("a-error")
    );
    assert_eq!(
        field_described_by("a", true, true).as_deref(),
        Some("a-help a-error")
    );
}

// ---- TextInput ----
#[tokio::test]
async fn text_input_default_and_kinds() {
    let s = render(|| html! { <TextInput id="t" /> }).await;
    has(&s, r#"<input id="t" type="text" class="eona-input">"#);
    for (kind, lit) in [
        (TextInputKind::Email, "email"),
        (TextInputKind::Url, "url"),
        (TextInputKind::Password, "password"),
        (TextInputKind::Search, "search"),
        (TextInputKind::Number, "number"),
    ] {
        let s = match kind {
            TextInputKind::Email => {
                render(|| html! { <TextInput id="t" kind={TextInputKind::Email} /> }).await
            }
            TextInputKind::Url => {
                render(|| html! { <TextInput id="t" kind={TextInputKind::Url} /> }).await
            }
            TextInputKind::Password => {
                render(|| html! { <TextInput id="t" kind={TextInputKind::Password} /> }).await
            }
            TextInputKind::Search => {
                render(|| html! { <TextInput id="t" kind={TextInputKind::Search} /> }).await
            }
            _ => render(|| html! { <TextInput id="t" kind={TextInputKind::Number} /> }).await,
        };
        has(&s, &format!(r#"type="{lit}""#));
    }
    for n in [
        "name=",
        "value=",
        "placeholder=",
        "required",
        "disabled",
        "readonly",
        "aria-invalid",
        "aria-describedby",
        "eona-input--mono",
    ] {
        lacks(&s, n);
    }
}
#[tokio::test]
async fn text_input_options() {
    let s = render(|| html! { <TextInput id="t" name="n" value="v" placeholder="p" required=true disabled=true readonly=true invalid=true described_by="t-help" mono=true /> }).await;
    has(&s, r#"class="eona-input eona-input--mono""#);
    for n in [
        r#"name="n""#,
        r#"value="v""#,
        r#"placeholder="p""#,
        "required",
        "disabled",
        "readonly",
        r#"aria-invalid="true""#,
        r#"aria-describedby="t-help""#,
    ] {
        has(&s, n);
    }
}

// ---- Textarea ----
#[tokio::test]
async fn textarea_value_placement() {
    let s = render(|| html! { <Textarea id="a" name="n" value="hello" placeholder="p" mono=true invalid=true described_by="a-help" required=true /> }).await;
    println!("{s}");
    has(&s, r#"class="eona-input eona-textarea eona-input--mono""#);
    has(&s, r#"aria-invalid="true""#);
    has(&s, r#"aria-describedby="a-help""#);
    has(&s, ">hello</textarea>");
    let s = render(|| html! { <Textarea id="a" /> }).await;
    has(&s, r#"class="eona-input eona-textarea""#);
    lacks(&s, "aria-invalid");
}

// ---- Select ----
fn opts() -> Vec<SelectOption> {
    vec![
        SelectOption {
            value: "a".into(),
            label: "Alpha".into(),
            selected: true,
            disabled: false,
        },
        SelectOption {
            value: "b".into(),
            label: "Beta".into(),
            selected: false,
            disabled: true,
        },
    ]
}
#[tokio::test]
async fn select_options_and_placeholder() {
    let s = render(|| html! { <Select id="s" name="p" options={opts()} placeholder="Pick" required=true invalid=true described_by="s-help" /> }).await;
    has(&s, r#"class="eona-input eona-select""#);
    has(&s, r#"aria-invalid="true""#);
    has(&s, r#"aria-describedby="s-help""#);
    let ph = s
        .find(r#"<option value="">Pick</option>"#)
        .expect("placeholder");
    let first = s.find(r#"value="a""#).expect("first option");
    assert!(ph < first);
    has(
        &s,
        r#"<option value="a" selected="selected">Alpha</option>"#,
    );
    has(&s, r#"<option value="b" disabled="disabled">Beta</option>"#);
    let s = render(|| html! { <Select id="s" options={Vec::new()} /> }).await;
    lacks(&s, "<option");
    has(&s, "</select>");
}

// ---- Checkbox / Switch ----
#[tokio::test]
async fn checkbox_markup() {
    let s = render(|| html! { <Checkbox id="c" label="Scope" name="n" value="v" checked=true disabled=true described_by="c-help" /> }).await;
    has(&s, r#"<div class="eona-check">"#);
    has(&s, r#"class="eona-check__input""#);
    has(&s, r#"type="checkbox""#);
    for n in [
        r#"id="c""#,
        r#"name="n""#,
        r#"value="v""#,
        "checked",
        "disabled",
        r#"aria-describedby="c-help""#,
    ] {
        has(&s, n);
    }
    has(
        &s,
        r#"<label for="c" class="eona-check__label">Scope</label>"#,
    );
    let s = render(|| html! { <Checkbox id="c" label="Scope" /> }).await;
    for n in ["checked", "disabled", "name=", "aria-describedby"] {
        lacks(&s, n);
    }
}
#[tokio::test]
async fn switch_markup() {
    let s = render(|| html! { <Switch id="w" label="Proxy" name="n" checked=true disabled=true described_by="w-help" /> }).await;
    has(&s, r#"<div class="eona-switch">"#);
    has(&s, r#"type="checkbox""#);
    has(&s, r#"role="switch""#);
    has(&s, r#"<label for="w" class="eona-switch__label">"#);
    has(
        &s,
        r#"<span aria-hidden="true" class="eona-switch__track"><span class="eona-switch__thumb"></span></span>"#,
    );
    has(&s, r#"<span class="eona-switch__text">Proxy</span>"#);
    for n in [
        "checked",
        "disabled",
        r#"name="n""#,
        r#"aria-describedby="w-help""#,
    ] {
        has(&s, n);
    }
    let s = render(|| html! { <Switch id="w" label="Proxy" label_hidden=true /> }).await;
    has(&s, r#"class="eona-switch__text sr-only""#);
    lacks(&s, "checked");
    lacks(&s, "disabled");
}

// ---- FormSection / FormActions ----
#[tokio::test]
async fn form_section_markup() {
    let s = render(
        || html! { <FormSection title="Contract" description="Desc"><p>{"b"}</p></FormSection> },
    )
    .await;
    has(
        &s,
        r#"<fieldset class="eona-form-section"><legend class="eona-form-section__title">Contract</legend>"#,
    );
    has(&s, r#"<p class="eona-form-section__description">Desc</p>"#);
    has(
        &s,
        r#"<div class="eona-form-section__body"><p>b</p></div></fieldset>"#,
    );
    let s = render(|| html! { <FormSection title="T"></FormSection> }).await;
    lacks(&s, "__description");
}
#[tokio::test]
async fn form_actions_markup() {
    let s = render(|| html! { <FormActions><button>{"x"}</button></FormActions> }).await;
    has(
        &s,
        r#"<div class="eona-form-actions"><button>x</button></div>"#,
    );
    let s =
        render(|| html! { <FormActions align={FormActionsAlign::End}>{"x"}</FormActions> }).await;
    has(&s, r#"class="eona-form-actions eona-form-actions--end""#);
}

// ---- CSS ----
#[tokio::test]
async fn every_emitted_class_is_defined() {
    let renders = [
        render(|| html! { <Button label="a" variant={ButtonVariant::Danger} compact=true /> }).await,
        render(|| html! { <FormField id="x" label="L" required=true help="h" error="e"><TextInput id="x" mono=true /></FormField> }).await,
        render(|| html! { <Textarea id="a" mono=true /> }).await,
        render(|| html! { <Select id="s" options={opts()} /> }).await,
        render(|| html! { <Checkbox id="c" label="l" /> }).await,
        render(|| html! { <Switch id="w" label="l" label_hidden=true /> }).await,
        render(|| html! { <FormSection title="t" description="d">{"x"}</FormSection> }).await,
        render(|| html! { <FormActions align={FormActionsAlign::End}>{"x"}</FormActions> }).await,
    ];
    let mut classes = std::collections::BTreeSet::new();
    for r in &renders {
        for part in r.split("class=\"").skip(1) {
            for c in part.split('"').next().unwrap().split_whitespace() {
                classes.insert(c.to_string());
            }
        }
    }
    assert!(classes.len() > 20);
    for c in classes {
        assert!(
            COMPONENTS_CSS.contains(&format!(".{c}")),
            "class `{c}` not defined in COMPONENTS_CSS"
        );
    }
}

fn block() -> &'static str {
    let a = COMPONENTS_CSS
        .find("/* ==== app:forms (eona-x/backlog#1462) ==== */")
        .expect("start marker");
    let b = COMPONENTS_CSS
        .find("/* ==== /app:forms ==== */")
        .expect("end marker");
    &COMPONENTS_CSS[a..b]
}
#[test]
fn css_block_has_no_literal_colours() {
    // Skip the marker line: its `#1462` is an issue reference, not a colour.
    let b = block().split_once('\n').unwrap().1;
    let bytes = b.as_bytes();
    for (i, c) in b.char_indices() {
        if c == '#' {
            assert!(
                !bytes.get(i + 1).is_some_and(|x| x.is_ascii_hexdigit()),
                "hex colour at {i}"
            );
        }
    }
    for n in ["rgb(", "rgba(", "hsl(", " white", " black"] {
        assert!(!b.contains(n), "literal colour `{n}`");
    }
    assert!(b.contains(":focus-visible"));
    assert!(b.contains("prefers-reduced-motion"));
}
