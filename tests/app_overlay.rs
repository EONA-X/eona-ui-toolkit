//! Overlay bundle (eona-x/backlog#1463): Popover, Tooltip, Drawer, AppModal, AppModalBody, AppModalFooter.

use eona_ui_toolkit::{
    AppModal, AppModalBody, AppModalFooter, Drawer, Modal, ModalSize, OverlayPlacement, Popover,
    PopoverTrigger, Tooltip, COMPONENTS_CSS,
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
    let a = "/* ==== app:overlay (eona-x/backlog#1463) ==== */";
    let b = "/* ==== /app:overlay ==== */";
    let i = COMPONENTS_CSS.find(a).expect("start marker") + a.len();
    let j = COMPONENTS_CSS.find(b).expect("end marker");
    &COMPONENTS_CSS[i..j]
}

#[tokio::test]
async fn popover_default() {
    let h = render(|| html! { <Popover id="p" trigger_label="Info">{"Body"}</Popover> }).await;
    assert!(
        h.contains(r#"class="eona-popover eona-popover--bottom""#),
        "#1463 {h}"
    );
    assert!(h.contains(r#"class="eona-popover__trigger""#), "#1463 {h}");
    assert!(h.contains(r#"aria-expanded="false""#), "#1463 {h}");
    assert!(h.contains(">Info</button>"), "#1463 {h}");
    assert!(
        h.contains(r#"class="eona-popover__bubble""#) && h.contains("hidden"),
        "#1463 {h}"
    );
    assert!(
        h.contains(r#"role="dialog""#) && h.contains(r#"aria-label="Info""#),
        "#1463 {h}"
    );
    assert!(!h.contains("eona-popover__title"), "#1463 {h}");
    assert!(!h.contains("aria-modal"), "#1463 {h}");
    assert!(
        h.contains(r#"data-dismiss="popover""#) && h.contains(r#"aria-label="Close""#),
        "#1463 {h}"
    );
    assert!(
        h.contains(r#"<div class="eona-popover__body">Body</div>"#),
        "#1463 {h}"
    );
}

#[tokio::test]
async fn popover_open_help_title_and_every_placement() {
    let h = render(|| html! { <Popover id="p" trigger_label="Info" open={true} /> }).await;
    assert!(h.contains(r#"aria-expanded="true""#), "#1463 {h}");
    assert!(!h.contains("hidden"), "#1463 {h}");
    let h = render(|| {
        html! { <Popover id="p" trigger_label="What is this" trigger={PopoverTrigger::Help} title="Policy" /> }
    })
    .await;
    assert!(h.contains("eona-popover__trigger--help"), "#1463 {h}");
    assert!(h.contains(r#"aria-label="What is this""#), "#1463 {h}");
    assert!(
        h.contains(r#"<span aria-hidden="true">?</span>"#),
        "#1463 {h}"
    );
    assert!(
        h.contains(r#"<p class="eona-popover__title">Policy</p>"#),
        "#1463 {h}"
    );
    let t =
        render(|| html! { <Popover id="p" trigger_label="x" placement={OverlayPlacement::Top} /> })
            .await;
    assert!(t.contains("eona-popover eona-popover--top"), "#1463 {t}");
    let l = render(
        || html! { <Popover id="p" trigger_label="x" placement={OverlayPlacement::Left} /> },
    )
    .await;
    assert!(l.contains("eona-popover eona-popover--left"), "#1463 {l}");
    let r = render(
        || html! { <Popover id="p" trigger_label="x" placement={OverlayPlacement::Right} /> },
    )
    .await;
    assert!(r.contains("eona-popover eona-popover--right"), "#1463 {r}");
}

#[tokio::test]
async fn popover_a11y() {
    let h = render(|| html! { <Popover id="pop-1" trigger_label="Info" /> }).await;
    assert!(h.contains(r#"aria-controls="pop-1""#), "#1463 {h}");
    assert!(h.contains(r#"data-popover-toggle="pop-1""#), "#1463 {h}");
    assert!(h.contains(r#"id="pop-1""#), "#1463 {h}");
}

#[tokio::test]
async fn tooltip_default_and_unfocusable() {
    let h = render(|| html! { <Tooltip id="t" text="did:web:x">{"did:web:..."}</Tooltip> }).await;
    assert!(
        h.contains(r#"class="eona-tooltip eona-tooltip--top""#),
        "#1463 {h}"
    );
    assert!(
        h.contains(r#"<button type="button" aria-describedby="t" class="eona-tooltip__anchor">"#),
        "#1463 {h}"
    );
    assert!(!h.contains("tabindex"), "#1463 {h}");
    assert!(
        h.contains(r#"role="tooltip""#) && h.contains(r#"id="t""#),
        "#1463 {h}"
    );
    assert!(h.contains(">did:web:x</span>"), "#1463 {h}");
    let u = render(|| html! { <Tooltip id="t" text="x" focusable={false}>{"a"}</Tooltip> }).await;
    assert!(!u.contains("tabindex"), "#1463 {u}");
    assert!(
        u.contains(r#"<span aria-describedby="t" class="eona-tooltip__anchor">"#),
        "#1463 {u}"
    );
    let b =
        render(|| html! { <Tooltip id="t" text="x" placement={OverlayPlacement::Bottom} /> }).await;
    assert!(b.contains("eona-tooltip--bottom"), "#1463 {b}");
    let r =
        render(|| html! { <Tooltip id="t" text="x" placement={OverlayPlacement::Right} /> }).await;
    assert!(r.contains("eona-tooltip--right"), "#1463 {r}");
    let l =
        render(|| html! { <Tooltip id="t" text="x" placement={OverlayPlacement::Left} /> }).await;
    assert!(l.contains("eona-tooltip--left"), "#1463 {l}");
}

#[tokio::test]
async fn drawer_default_inline_open() {
    let h = render(|| html! { <Drawer id="d" title="CEL">{"B"}</Drawer> }).await;
    assert!(
        h.contains(r#"class="eona-drawer""#) && h.contains("hidden"),
        "#1463 {h}"
    );
    assert!(!h.contains("eona-drawer--inline"), "#1463 {h}");
    assert!(h.contains(r#"aria-labelledby="d-title""#), "#1463 {h}");
    assert!(h.contains(r#"id="d-title""#), "#1463 {h}");
    assert!(
        h.contains(r#"data-dismiss="drawer""#) && h.contains(r#"aria-label="Close""#),
        "#1463 {h}"
    );
    assert!(
        h.contains(r#"<div class="eona-drawer__body">B</div>"#),
        "#1463 {h}"
    );
    let o = render(|| html! { <Drawer id="d" title="CEL" open={true} inline={true} /> }).await;
    assert!(!o.contains("hidden"), "#1463 {o}");
    assert!(o.contains("eona-drawer eona-drawer--inline"), "#1463 {o}");
}

#[tokio::test]
async fn app_modal_default_sizes_dismissible() {
    let h = render(|| {
        html! { <AppModal id="m" title="T"><AppModalBody>{"b"}</AppModalBody><AppModalFooter>{"f"}</AppModalFooter></AppModal> }
    })
    .await;
    assert!(
        h.contains(r#"class="eona-modal""#) && h.contains("hidden"),
        "#1463 {h}"
    );
    assert!(
        h.contains("eona-modal__dialog eona-modal__dialog--md"),
        "#1463 {h}"
    );
    assert!(h.contains(r#"role="dialog""#), "#1463 {h}");
    assert!(h.contains(r#"aria-modal="true""#), "#1463 {h}");
    assert!(h.contains(r#"aria-labelledby="m-title""#), "#1463 {h}");
    assert!(h.contains(r#"tabindex="-1""#), "#1463 {h}");
    assert!(h.contains(r#"id="m-title""#), "#1463 {h}");
    assert!(h.contains(r#"data-dismiss="modal""#), "#1463 {h}");
    assert!(
        h.contains(r#"<div class="eona-modal__body">b</div>"#),
        "#1463 {h}"
    );
    assert!(
        h.contains(r#"<footer class="eona-modal__footer">f</footer>"#),
        "#1463 {h}"
    );
    let s = render(|| html! { <AppModal id="m" title="T" size={ModalSize::Small} open={true} dismissible={false} /> }).await;
    assert!(s.contains("eona-modal__dialog--sm"), "#1463 {s}");
    assert!(!s.contains("eona-modal__close"), "#1463 {s}");
    assert!(!s.contains("hidden"), "#1463 {s}");
    let l = render(|| html! { <AppModal id="m" title="T" size={ModalSize::Large} /> }).await;
    assert!(l.contains("eona-modal__dialog--lg"), "#1463 {l}");
}

#[tokio::test]
async fn app_modal_does_not_touch_marketing_modal() {
    let h = render(|| html! { <Modal id="m" title="T">{"x"}</Modal> }).await;
    assert!(h.contains(r#"class="modal""#), "#1463 {h}");
    assert!(h.contains(r#"data-close-modal="m""#), "#1463 {h}");
    assert!(!h.contains("eona-modal"), "#1463 {h}");
}

#[tokio::test]
async fn every_emitted_class_is_defined_in_components_css() {
    let mut all = String::new();
    all += &render(
        || html! { <Popover id="p" trigger_label="x" title="t" open={true}>{"b"}</Popover> },
    )
    .await;
    all += &render(|| html! { <Popover id="p" trigger_label="x" trigger={PopoverTrigger::Help} placement={OverlayPlacement::Top} /> }).await;
    all += &render(
        || html! { <Popover id="p" trigger_label="x" placement={OverlayPlacement::Left} /> },
    )
    .await;
    all += &render(
        || html! { <Popover id="p" trigger_label="x" placement={OverlayPlacement::Right} /> },
    )
    .await;
    all += &render(
        || html! { <Tooltip id="t" text="x" placement={OverlayPlacement::Bottom}>{"a"}</Tooltip> },
    )
    .await;
    all +=
        &render(|| html! { <Tooltip id="t" text="x" placement={OverlayPlacement::Left} /> }).await;
    all +=
        &render(|| html! { <Tooltip id="t" text="x" placement={OverlayPlacement::Right} /> }).await;
    all += &render(|| html! { <Tooltip id="t" text="x" /> }).await;
    all += &render(|| html! { <Drawer id="d" title="t" inline={true} /> }).await;
    all += &render(|| html! { <AppModal id="m" title="t" size={ModalSize::Small}><AppModalBody>{"b"}</AppModalBody><AppModalFooter /></AppModal> }).await;
    all += &render(|| html! { <AppModal id="m" title="t" size={ModalSize::Large} /> }).await;
    let mut n = 0;
    for chunk in all.split("class=\"").skip(1) {
        let val = chunk.split('"').next().unwrap();
        for c in val.split_whitespace().filter(|c| c.starts_with("eona-")) {
            n += 1;
            assert!(
                COMPONENTS_CSS.contains(&format!(".{c}")),
                "#1463 .{c} missing from components.css"
            );
        }
    }
    assert!(n > 20, "#1463 collected only {n} classes");
    assert!(
        COMPONENTS_CSS.contains(".eona-drawer-frame"),
        "#1463 .eona-drawer-frame missing"
    );
}

#[test]
fn css_block_is_token_only() {
    let b = block();
    let bytes = b.as_bytes();
    for (i, w) in bytes.windows(2).enumerate() {
        assert!(
            !(w[0] == b'#' && w[1].is_ascii_hexdigit()),
            "#1463 hex colour at {i}"
        );
    }
    for bad in ["rgb(", "rgba(", "hsl(", " white", " black"] {
        assert!(!b.contains(bad), "#1463 literal colour {bad}");
    }
    for need in [
        ":focus-visible",
        "@keyframes eona-",
        "prefers-reduced-motion",
        "[hidden]",
        "[data-dismissed]",
    ] {
        assert!(b.contains(need), "#1463 missing {need}");
    }
}
