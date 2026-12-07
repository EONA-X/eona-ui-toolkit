//! Progress bundle (eona-x/backlog#1463): ProgressStep, ProgressStepper, SearchInput.

use eona_ui_toolkit::{
    FormField, ProgressStep, ProgressStepper, SearchInput, StepState, StepperOrientation,
    COMPONENTS_CSS,
};
use yew::prelude::*;

#[derive(Properties)]
struct Probe {
    f: fn() -> Html,
}
impl PartialEq for Probe {
    fn eq(&self, _: &Self) -> bool {
        true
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

fn block() -> &'static str {
    let a = "/* ==== app:progress (eona-x/backlog#1463) ==== */";
    let b = "/* ==== /app:progress ==== */";
    let i = COMPONENTS_CSS.find(a).expect("start marker") + a.len();
    let j = COMPONENTS_CSS.find(b).expect("end marker");
    &COMPONENTS_CSS[i..j]
}

#[tokio::test]
async fn progress_step_every_state() {
    type Case = (fn() -> Html, &'static str, &'static str, &'static str, bool);
    let cases: [Case; 5] = [
        (
            || html! { <ProgressStep title="T" state={StepState::Pending} /> },
            "pending",
            "",
            " (pending)",
            false,
        ),
        (
            || html! { <ProgressStep title="T" state={StepState::Current} /> },
            "current",
            "",
            " (current)",
            true,
        ),
        (
            || html! { <ProgressStep title="T" state={StepState::Success} /> },
            "success",
            "\u{2713}",
            " (completed)",
            false,
        ),
        (
            || html! { <ProgressStep title="T" state={StepState::Danger} /> },
            "danger",
            "\u{2715}",
            " (failed)",
            true,
        ),
        (
            || html! { <ProgressStep title="T" state={StepState::Warning} /> },
            "warning",
            "!",
            " (needs attention)",
            true,
        ),
    ];
    for (f, name, glyph, word, current) in cases {
        let h = render(f).await;
        assert!(
            h.contains(&format!(
                "class=\"eona-stepper__step eona-stepper__step--{name}\""
            )),
            "{h}"
        );
        assert!(
            h.contains(&format!(
                "<span aria-hidden=\"true\" class=\"eona-stepper__marker\">{glyph}</span>"
            )),
            "{h}"
        );
        assert!(
            h.contains(&format!(
                "<p class=\"eona-stepper__title\">T<span class=\"sr-only\">{word}</span></p>"
            )),
            "{h}"
        );
        assert_eq!(h.contains("aria-current=\"step\""), current, "{name}: {h}");
        assert!(!h.contains("eona-stepper__description"), "{h}");
    }
    let h = render(|| html! { <ProgressStep title="T" description="D" /> }).await;
    assert!(
        h.contains(r#"<p class="eona-stepper__description">D</p>"#),
        "{h}"
    );
    assert!(
        h.contains("eona-stepper__step--pending"),
        "default is pending: {h}"
    );
}

#[tokio::test]
async fn stepper_orientations() {
    let h = render(|| {
        html! {
            <ProgressStepper label="L">
                <ProgressStep title="One" /><ProgressStep title="Two" />
            </ProgressStepper>
        }
    })
    .await;
    assert!(
        h.contains(r#"<ol aria-label="L" class="eona-stepper">"#),
        "{h}"
    );
    assert!(h.find("One").unwrap() < h.find("Two").unwrap(), "{h}");
    let h = render(|| {
        html! {
            <ProgressStepper label="L" orientation={StepperOrientation::Vertical} />
        }
    })
    .await;
    assert!(
        h.contains(r#"class="eona-stepper eona-stepper--vertical""#),
        "{h}"
    );
}

#[tokio::test]
async fn edc_happy_path_render() {
    let h = render(|| {
        html! {
            <ProgressStepper label="Contract negotiation progress">
                <ProgressStep title="Initial" state={StepState::Success} />
                <ProgressStep title="Requested" state={StepState::Success} />
                <ProgressStep title="Offered" state={StepState::Success} />
                <ProgressStep title="Accepted" state={StepState::Success} />
                <ProgressStep title="Agreed" state={StepState::Current} />
                <ProgressStep title="Verified" />
                <ProgressStep title="Finalized" />
            </ProgressStepper>
        }
    })
    .await;
    assert_eq!(h.matches("<li ").count(), 7, "{h}");
    assert_eq!(h.matches("aria-current=\"step\"").count(), 1, "{h}");
}

#[tokio::test]
async fn search_input_default() {
    let h = render(|| html! { <SearchInput id="q" /> }).await;
    assert!(
        h.contains(r#"<div class="eona-search"><div class="eona-search__field">"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<span aria-hidden="true" class="eona-search__icon"></span>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"class="eona-input eona-search__input""#),
        "{h}"
    );
    assert!(h.contains(r#"id="q""#), "{h}");
    assert!(h.contains(r#"type="search""#), "{h}");
    assert!(h.contains(r#"placeholder="Search""#), "{h}");
    assert!(h.contains(r#"class="eona-search__clear""#), "{h}");
    assert!(h.contains(r#"data-clear="q""#), "{h}");
    assert!(h.contains(r#"aria-controls="q""#), "{h}");
    assert!(h.contains(r#"aria-label="Clear search""#), "{h}");
    assert!(h.contains("\u{2715}</button>"), "{h}");
    assert!(!h.contains("btn"), "{h}");
    assert!(!h.contains("disabled"), "{h}");
}

#[tokio::test]
async fn search_input_options() {
    let h = render(|| {
        html! {
            <SearchInput id="q" name="n" value="v" label="Search assets" described_by="q-help"
                placeholder="Find" clear_label="Reset" disabled=true />
        }
    })
    .await;
    assert!(h.contains(r#"name="n""#), "{h}");
    assert!(h.contains(r#"value="v""#), "{h}");
    assert!(h.contains(r#"aria-label="Search assets""#), "{h}");
    assert!(h.contains(r#"aria-describedby="q-help""#), "{h}");
    assert!(h.contains(r#"placeholder="Find""#), "{h}");
    assert!(h.contains(r#"aria-label="Reset""#), "{h}");
    assert_eq!(
        h.matches("disabled=\"disabled\"").count(),
        2,
        "input and clear: {h}"
    );
    let h = render(|| html! { <SearchInput id="q" submit_label="Go" /> }).await;
    assert!(h.contains(r#"class="btn btn-secondary""#), "{h}");
    assert!(h.contains(r#"type="submit""#), "{h}");
    assert!(h.contains(r#"data-size="compact""#), "{h}");
    assert!(h.contains(">Go</button>"), "{h}");
}

#[tokio::test]
async fn search_input_in_form_field() {
    let h = render(|| {
        html! {
            <FormField id="q" label="Search" help="Hint">
                <SearchInput id="q" described_by="q-help" />
            </FormField>
        }
    })
    .await;
    assert!(h.contains(r#"for="q""#), "{h}");
    assert!(h.contains(r#"id="q""#), "{h}");
    assert!(h.contains(r#"aria-describedby="q-help""#), "{h}");
    assert!(h.contains(r#"id="q-help""#), "{h}");
}

#[tokio::test]
async fn every_emitted_class_is_defined_in_components_css() {
    let pages = [
        render(|| {
            html! { <>
                <ProgressStepper label="a">
                    <ProgressStep title="a" description="d" state={StepState::Pending} />
                    <ProgressStep title="a" state={StepState::Current} />
                    <ProgressStep title="a" state={StepState::Success} />
                    <ProgressStep title="a" state={StepState::Danger} />
                    <ProgressStep title="a" state={StepState::Warning} />
                </ProgressStepper>
                <ProgressStepper label="b" orientation={StepperOrientation::Vertical} />
            </> }
        })
        .await,
        render(|| html! { <SearchInput id="q" submit_label="Go" /> }).await,
    ];
    let mut classes = std::collections::BTreeSet::new();
    for h in &pages {
        let mut rest = h.as_str();
        while let Some(i) = rest.find("class=\"") {
            rest = &rest[i + 7..];
            let end = rest.find('"').unwrap();
            for c in rest[..end].split_whitespace() {
                classes.insert(c.to_string());
            }
        }
    }
    assert!(classes.len() >= 15, "{classes:?}");
    for c in &classes {
        assert!(
            COMPONENTS_CSS.contains(&format!(".{c}")),
            "missing .{c} in components.css (#1463)"
        );
    }
}

#[test]
fn css_block_is_token_only() {
    let b = block();
    let bytes = b.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        if c == b'#' {
            let n = bytes.get(i + 1).copied().unwrap_or(b' ');
            assert!(
                !n.is_ascii_hexdigit(),
                "hex colour near {:?}",
                &b[i..(i + 8).min(b.len())]
            );
        }
    }
    for bad in ["rgb(", "rgba(", "hsl(", " white", " black"] {
        assert!(!b.contains(bad), "literal colour {bad}");
    }
    for need in [
        ":focus-visible",
        ":placeholder-shown",
        "@media (max-width: 720px)",
    ] {
        assert!(b.contains(need), "missing {need}");
    }
}
