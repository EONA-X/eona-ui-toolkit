use crate::atoms::{Button, ButtonVariant};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SearchInputProps {
    pub id: AttrValue,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    /// Initial text (uncontrolled: React `defaultValue`).
    #[prop_or_default]
    pub value: Option<AttrValue>,
    /// Always set: the clear button hides through `:placeholder-shown`.
    #[prop_or(AttrValue::Static("Search"))]
    pub placeholder: AttrValue,
    /// `aria-label` when the field is not inside a `FormField` (which labels it through `for=id`).
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or(AttrValue::Static("Clear search"))]
    pub clear_label: AttrValue,
    /// Renders a submit `Button` with this label.
    #[prop_or_default]
    pub submit_label: Option<AttrValue>,
}

/// Search field with a clear button (replaces PatternFly `SearchInput`).
///
/// The host wraps it in its own `<form role="search">` when it submits. With a
/// visible label use `<FormField id="q" label="Search"><SearchInput id="q" /></FormField>`.
///
/// Clear contract: on a click on `[data-clear="{id}"]` the host empties `#id`,
/// dispatches an `input` event and refocuses the input.
#[function_component(SearchInput)]
pub fn search_input(props: &SearchInputProps) -> Html {
    html! {
        <div class="eona-search">
            <div class="eona-search__field">
                <span class="eona-search__icon" aria-hidden="true"></span>
                <input
                    class="eona-input eona-search__input"
                    id={props.id.clone()}
                    type="search"
                    name={props.name.clone()}
                    value={props.value.clone()}
                    placeholder={props.placeholder.clone()}
                    aria-label={props.label.clone()}
                    aria-describedby={props.described_by.clone()}
                    disabled={props.disabled}
                />
                <button
                    type="button"
                    class="eona-search__clear"
                    data-clear={props.id.clone()}
                    aria-controls={props.id.clone()}
                    aria-label={props.clear_label.clone()}
                    disabled={props.disabled}
                >{ "\u{2715}" }</button>
            </div>
            if let Some(s) = &props.submit_label {
                <Button label={s.clone()} variant={ButtonVariant::Secondary} submit=true compact=true />
            }
        </div>
    }
}
