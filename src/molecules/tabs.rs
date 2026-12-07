use yew::prelude::*;

/// One tab of [`Tabs`].
#[derive(Clone, PartialEq)]
pub struct TabItem {
    /// Stable name, used in the ids and in `data-tab`.
    pub name: AttrValue,
    pub label: AttrValue,
    pub selected: bool,
    pub disabled: bool,
}

/// A tablist followed by its [`crate::TabPanel`] children. Presentational: the
/// host does roving focus and arrow keys, and re-renders (or flips `aria-selected`,
/// `tabindex` and `hidden`) when the selection changes. Ids follow the
/// `CodeTabs` scheme: `{id}-tab-{name}` and `{id}-panel-{name}`.
#[derive(Properties, PartialEq)]
pub struct TabsProps {
    /// Id prefix, unique on the page.
    pub id: AttrValue,
    /// Accessible name of the tablist.
    pub label: AttrValue,
    pub tabs: Vec<TabItem>,
    /// `TabPanel` elements.
    #[prop_or_default]
    pub children: Children,
}

#[function_component(Tabs)]
pub fn tabs(props: &TabsProps) -> Html {
    let id = &props.id;
    html! {
        <div class="eona-tabs" id={id.clone()}>
            <div class="eona-tabs__list" role="tablist" aria-label={props.label.clone()}>
                { for props.tabs.iter().map(|t| html! {
                    <button
                        type="button"
                        role="tab"
                        class="eona-tabs__tab"
                        id={format!("{id}-tab-{}", t.name)}
                        aria-controls={format!("{id}-panel-{}", t.name)}
                        aria-selected={if t.selected { "true" } else { "false" }}
                        tabindex={if t.selected { "0" } else { "-1" }}
                        data-tab={t.name.clone()}
                        disabled={t.disabled}
                    >{ t.label.clone() }</button>
                }) }
            </div>
            { for props.children.iter() }
        </div>
    }
}
