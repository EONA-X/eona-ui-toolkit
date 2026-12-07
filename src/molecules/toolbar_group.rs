use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ToolbarAlign {
    Start,
    /// Pushed to the right edge of the toolbar.
    End,
}

impl ToolbarAlign {
    fn class(self) -> &'static str {
        match self {
            ToolbarAlign::Start => "eona-toolbar__group",
            ToolbarAlign::End => "eona-toolbar__group eona-toolbar__group--end",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ToolbarGroupProps {
    #[prop_or(ToolbarAlign::Start)]
    pub align: ToolbarAlign,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ToolbarGroup)]
pub fn toolbar_group(props: &ToolbarGroupProps) -> Html {
    html! { <div class={props.align.class()}>{ for props.children.iter() }</div> }
}
