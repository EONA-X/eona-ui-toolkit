use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum FormActionsAlign {
    Start,
    End,
}

impl FormActionsAlign {
    fn class(self) -> Option<&'static str> {
        match self {
            FormActionsAlign::Start => None,
            FormActionsAlign::End => Some("eona-form-actions--end"),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct FormActionsProps {
    #[prop_or(FormActionsAlign::Start)]
    pub align: FormActionsAlign,
    #[prop_or_default]
    pub children: Children,
}

/// Button row at the foot of a form.
#[function_component(FormActions)]
pub fn form_actions(props: &FormActionsProps) -> Html {
    html! {
        <div class={classes!("eona-form-actions", props.align.class())}>{ for props.children.iter() }</div>
    }
}
