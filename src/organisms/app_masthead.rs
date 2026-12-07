use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AppMastheadProps {
    pub product: AttrValue,
    #[prop_or(AttrValue::from("/"))]
    pub home_href: AttrValue,
    #[prop_or(AttrValue::from("logo/logo-transparent.svg"))]
    pub logo_src: AttrValue,
    /// Id of the sidebar the toggle button controls. No toggle when absent.
    #[prop_or_default]
    pub sidebar_id: Option<AttrValue>,
    /// Initial `aria-expanded`. Defaults to false to match `ShellSidebar::Auto`, which
    /// hides the sidebar below 1024px; hosts set it from the viewport or from an
    /// explicit `ShellSidebar` state, and write it back on every toggle.
    #[prop_or(false)]
    pub sidebar_expanded: bool,
    #[prop_or(AttrValue::from("Toggle navigation"))]
    pub toggle_label: AttrValue,
    /// Right-hand area: tenant, theme toggle, logout.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(AppMasthead)]
pub fn app_masthead(props: &AppMastheadProps) -> Html {
    let toggle = props.sidebar_id.as_ref().map(|id| {
        html! {
            <button type="button" class="eona-shell__toggle" data-shell-toggle={id.clone()}
                aria-controls={id.clone()}
                aria-expanded={if props.sidebar_expanded { "true" } else { "false" }}
                aria-label={props.toggle_label.clone()}>
                <span class="eona-shell__toggle-bars" aria-hidden="true"></span>
            </button>
        }
    });
    html! {
        <header class="eona-shell__masthead">
            { toggle }
            <a class="eona-shell__brand" href={props.home_href.clone()}>
                <img class="eona-shell__logo" src={props.logo_src.clone()} alt="" />
                <span class="eona-shell__product">{ &props.product }</span>
            </a>
            <div class="eona-shell__actions">{ for props.children.iter() }</div>
        </header>
    }
}
