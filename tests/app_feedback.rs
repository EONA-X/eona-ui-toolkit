//! Feedback bundle (eona-x/backlog#1462): Alert, Toast, ToastStack, Spinner, StatusLabel, Skeleton.

use eona_ui_toolkit::{
    Alert, AlertVariant, Skeleton, SkeletonShape, SkeletonWidth, Spinner, SpinnerSize, StatusLabel,
    StatusTone, Toast, ToastPosition, ToastStack, COMPONENTS_CSS,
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
    let a = "/* ==== app:feedback (eona-x/backlog#1462) ==== */";
    let b = "/* ==== /app:feedback ==== */";
    let i = COMPONENTS_CSS.find(a).expect("start marker") + a.len();
    let j = COMPONENTS_CSS.find(b).expect("end marker");
    &COMPONENTS_CSS[i..j]
}

// ---- Alert

#[tokio::test]
async fn alert_default_is_info_status() {
    let h = render(|| html! { <Alert title="T">{"B"}</Alert> }).await;
    assert!(
        h.contains(r#"<div role="status" class="eona-alert eona-alert--info">"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<span aria-hidden="true" class="eona-alert__icon">i</span>"#),
        "{h}"
    );
    assert!(
        h.contains(
            r#"<p class="eona-alert__title"><span class="sr-only">Info alert: </span>T</p>"#
        ),
        "{h}"
    );
    assert!(
        h.contains(r#"<div class="eona-alert__body">B</div>"#),
        "{h}"
    );
    assert!(!h.contains("eona-alert__dismiss"));
    assert!(!h.contains("eona-alert--compact"));
}

#[tokio::test]
async fn alert_variants() {
    let s = render(|| html! { <Alert title="T" variant={AlertVariant::Success} /> }).await;
    assert!(
        s.contains(r#"role="status" class="eona-alert eona-alert--success""#),
        "{s}"
    );
    assert!(
        s.contains("✓</span>") && s.contains("Success alert: "),
        "{s}"
    );
    let w = render(|| html! { <Alert title="T" variant={AlertVariant::Warning} /> }).await;
    assert!(
        w.contains(r#"role="alert" class="eona-alert eona-alert--warning""#),
        "{w}"
    );
    assert!(
        w.contains(">!</span>") && w.contains("Warning alert: "),
        "{w}"
    );
    let d = render(|| html! { <Alert title="T" variant={AlertVariant::Danger} /> }).await;
    assert!(
        d.contains(r#"role="alert" class="eona-alert eona-alert--danger""#),
        "{d}"
    );
    assert!(
        d.contains("✕</span>") && d.contains("Danger alert: "),
        "{d}"
    );
}

#[tokio::test]
async fn alert_dismiss_and_compact() {
    let h = render(|| html! { <Alert title="T" dismissible=true compact=true /> }).await;
    assert!(
        h.contains("eona-alert eona-alert--info eona-alert--compact"),
        "{h}"
    );
    assert!(h.contains(
        r#"<button type="button" data-dismiss="alert" aria-label="Dismiss" class="eona-alert__dismiss">✕</button>"#
    ), "{h}");
    let c = render(|| html! { <Alert title="T" dismissible=true dismiss_label="Fermer" /> }).await;
    assert!(c.contains(r#"aria-label="Fermer""#), "{c}");
}

#[tokio::test]
async fn alert_body_wrapper_always_present() {
    let h = render(|| html! { <Alert title="T" /> }).await;
    assert!(h.contains(r#"<div class="eona-alert__body"></div>"#), "{h}");
}

// ---- Toast

#[tokio::test]
async fn toast_wraps_a_full_alert_dismissible_by_default() {
    let h =
        render(|| html! { <Toast title="Saved" variant={AlertVariant::Success}>{"ok"}</Toast> })
            .await;
    assert!(
        h.starts_with(
            r#"<div class="eona-toast"><div role="status" class="eona-alert eona-alert--success">"#
        ),
        "{h}"
    );
    assert!(h.contains(r#"data-dismiss="alert""#), "{h}");
    assert!(!h.contains("data-toast"), "{h}");
    assert!(h.contains("ok"));
}

#[tokio::test]
async fn toast_id_and_not_dismissible() {
    let h = render(|| html! { <Toast title="T" id="t1" dismissible=false /> }).await;
    assert!(h.contains(r#"data-toast="t1""#), "{h}");
    assert!(!h.contains("eona-alert__dismiss"), "{h}");
}

// ---- ToastStack

#[tokio::test]
async fn toast_stack_positions_inline_label() {
    let h = render(|| html! { <ToastStack><span>{"x"}</span></ToastStack> }).await;
    assert!(h.contains(r#"<section aria-label="Notifications" aria-live="polite" aria-relevant="additions" class="eona-toast-stack eona-toast-stack--top-end">"#), "{h}");
    assert!(h.contains(r#"aria-live="polite""#) && h.contains(r#"aria-relevant="additions""#), "{h}");
    let b = render(|| html! { <ToastStack position={ToastPosition::BottomEnd} /> }).await;
    assert!(b.contains("eona-toast-stack--bottom-end"));
    let tc = render(|| html! { <ToastStack position={ToastPosition::TopCenter} /> }).await;
    assert!(tc.contains("eona-toast-stack--top-center"));
    let bc = render(|| html! { <ToastStack position={ToastPosition::BottomCenter} inline=true label="Alerts" /> }).await;
    assert!(
        bc.contains("eona-toast-stack--bottom-center eona-toast-stack--inline"),
        "{bc}"
    );
    assert!(bc.contains(r#"aria-label="Alerts""#));
}

// ---- Spinner

#[tokio::test]
async fn spinner_default_and_sizes() {
    let h = render(|| html! { <Spinner /> }).await;
    assert!(h.contains(r#"<span role="status" class="eona-spinner eona-spinner--md"><span aria-hidden="true" class="eona-spinner__ring"></span><span class="sr-only">Loading…</span></span>"#), "{h}");
    let s = render(|| html! { <Spinner size={SpinnerSize::Small} label="Wait" /> }).await;
    assert!(
        s.contains("eona-spinner--sm") && s.contains(">Wait<"),
        "{s}"
    );
    let l = render(|| html! { <Spinner size={SpinnerSize::Large} /> }).await;
    assert!(l.contains("eona-spinner--lg"));
}

// ---- StatusLabel

#[tokio::test]
async fn status_label_tones_and_compact() {
    let d = render(|| html! { <StatusLabel label="INITIAL" /> }).await;
    assert_eq!(
        d,
        r#"<span class="eona-status eona-status--neutral">INITIAL</span>"#
    );
    let i = render(|| html! { <StatusLabel label="A" tone={StatusTone::Info} /> }).await;
    assert!(i.contains("eona-status--info"));
    let s = render(|| html! { <StatusLabel label="A" tone={StatusTone::Success} /> }).await;
    assert!(s.contains("eona-status--success"));
    let w = render(|| html! { <StatusLabel label="A" tone={StatusTone::Warning} /> }).await;
    assert!(w.contains("eona-status--warning"));
    let x =
        render(|| html! { <StatusLabel label="A" tone={StatusTone::Danger} compact=true /> }).await;
    assert!(
        x.contains(r#"class="eona-status eona-status--danger eona-status--compact""#),
        "{x}"
    );
}

// ---- Skeleton

#[tokio::test]
async fn skeleton_shapes_and_widths() {
    let d = render(|| html! { <Skeleton /> }).await;
    assert_eq!(
        d,
        r#"<span aria-hidden="true" class="eona-skeleton eona-skeleton--line eona-skeleton--w-100"></span>"#
    );
    let b = render(
        || html! { <Skeleton shape={SkeletonShape::Block} width={SkeletonWidth::ThreeQuarters} /> },
    )
    .await;
    assert!(
        b.contains("eona-skeleton--block eona-skeleton--w-75"),
        "{b}"
    );
    let c =
        render(|| html! { <Skeleton shape={SkeletonShape::Circle} width={SkeletonWidth::Half} /> })
            .await;
    assert!(
        c.contains("eona-skeleton--circle eona-skeleton--w-50"),
        "{c}"
    );
    let q = render(|| html! { <Skeleton width={SkeletonWidth::Quarter} /> }).await;
    assert!(q.contains("eona-skeleton--w-25"));
}

// ---- CSS coverage

#[tokio::test]
async fn every_emitted_class_is_defined_in_components_css() {
    let pages = [
        render(|| html! {
            <ToastStack position={ToastPosition::BottomCenter} inline=true>
                <Toast title="T" id="x" variant={AlertVariant::Warning}>{"b"}</Toast>
                <Alert title="T" dismissible=true compact=true variant={AlertVariant::Danger} />
                <Alert title="T" variant={AlertVariant::Success} />
            </ToastStack>
        }).await,
        render(|| html! { <ToastStack position={ToastPosition::TopEnd} /> }).await,
        render(|| html! { <ToastStack position={ToastPosition::TopCenter} /> }).await,
        render(|| html! { <ToastStack position={ToastPosition::BottomEnd} /> }).await,
        render(|| html! { <><Spinner size={SpinnerSize::Small} /><Spinner /><Spinner size={SpinnerSize::Large} /></> }).await,
        render(|| html! { <>
            <StatusLabel label="a" /><StatusLabel label="a" tone={StatusTone::Info} />
            <StatusLabel label="a" tone={StatusTone::Success} /><StatusLabel label="a" tone={StatusTone::Warning} />
            <StatusLabel label="a" tone={StatusTone::Danger} compact=true />
            <Skeleton /><Skeleton shape={SkeletonShape::Block} width={SkeletonWidth::ThreeQuarters} />
            <Skeleton shape={SkeletonShape::Circle} width={SkeletonWidth::Half} /><Skeleton width={SkeletonWidth::Quarter} />
            <Alert title="t" />
        </> }).await,
    ];
    let mut classes = std::collections::BTreeSet::new();
    for h in &pages {
        let mut rest = h.as_str();
        while let Some(i) = rest.find("class=\"") {
            rest = &rest[i + 7..];
            let end = rest.find('"').unwrap();
            for c in rest[..end].split_whitespace() {
                if c.starts_with("eona-") {
                    classes.insert(c.to_string());
                }
            }
        }
    }
    assert!(classes.len() >= 25, "{classes:?}");
    for c in &classes {
        assert!(
            COMPONENTS_CSS.contains(&format!(".{c}")),
            "missing .{c} in components.css (#1462)"
        );
    }
}

#[test]
fn keyframes_are_in_components_css() {
    assert!(COMPONENTS_CSS.contains("@keyframes eona-spin"));
    assert!(COMPONENTS_CSS.contains("@keyframes eona-pulse"));
}

#[test]
fn feedback_block_lint() {
    let b = block();
    assert!(b.len() > 500, "block is empty");
    let bytes = b.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        if c == b'#' {
            let n = bytes.get(i + 1).copied().unwrap_or(b' ');
            assert!(
                !n.is_ascii_hexdigit(),
                "hex colour near {}",
                &b[i..(i + 8).min(b.len())]
            );
        }
    }
    for bad in ["rgb(", "rgba(", "hsl(", " white", " black"] {
        assert!(!b.contains(bad), "literal colour {bad:?}");
    }
    assert!(b.contains(":focus-visible"));
    assert!(b.contains("prefers-reduced-motion"));
}
