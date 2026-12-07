use yew::prelude::*;

/// A panel of [`crate::Tabs`]. Its ids mirror the tab ids built by `Tabs`
/// (`{tabs_id}-panel-{tab}` and `{tabs_id}-tab-{tab}`). Hidden unless
/// `selected`; the host flips `hidden` when the selection changes.
#[derive(Properties, PartialEq)]
pub struct TabPanelProps {
    /// The `id` given to the owning `Tabs`.
    pub tabs_id: AttrValue,
    /// The `name` of the matching `TabItem`.
    pub tab: AttrValue,
    /// Shows the panel.
    #[prop_or(false)]
    pub selected: bool,
    pub children: Children,
}

#[function_component(TabPanel)]
pub fn tab_panel(props: &TabPanelProps) -> Html {
    html! {
        <div
            class="eona-tabs__panel"
            role="tabpanel"
            id={format!("{}-panel-{}", props.tabs_id, props.tab)}
            aria-labelledby={format!("{}-tab-{}", props.tabs_id, props.tab)}
            data-tab={props.tab.clone()}
            tabindex="0"
            hidden={!props.selected}
        >{ for props.children.iter() }</div>
    }
}
