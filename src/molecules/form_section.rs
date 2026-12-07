use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FormSectionProps {
    pub title: AttrValue,
    #[prop_or_default]
    pub description: Option<AttrValue>,
    #[prop_or_default]
    pub children: Children,
}

/// A titled group of fields: a `<fieldset>` with a `<legend>`.
#[function_component(FormSection)]
pub fn form_section(props: &FormSectionProps) -> Html {
    html! {
        <fieldset class="eona-form-section">
            <legend class="eona-form-section__title">{ &props.title }</legend>
            if let Some(d) = &props.description {
                <p class="eona-form-section__description">{ d.clone() }</p>
            }
            <div class="eona-form-section__body">{ for props.children.iter() }</div>
        </fieldset>
    }
}
