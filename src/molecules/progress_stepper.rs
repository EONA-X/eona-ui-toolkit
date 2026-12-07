use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum StepperOrientation {
    Horizontal,
    Vertical,
}

impl StepperOrientation {
    fn class(self) -> &'static str {
        match self {
            StepperOrientation::Horizontal => "eona-stepper",
            StepperOrientation::Vertical => "eona-stepper eona-stepper--vertical",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ProgressStepperProps {
    /// Accessible name, e.g. "Contract negotiation progress".
    pub label: AttrValue,
    #[prop_or(StepperOrientation::Horizontal)]
    pub orientation: StepperOrientation,
    /// `ProgressStep` items.
    #[prop_or_default]
    pub children: Children,
}

/// An ordered list of `ProgressStep`s. Horizontal steppers stack on narrow screens.
#[function_component(ProgressStepper)]
pub fn progress_stepper(props: &ProgressStepperProps) -> Html {
    html! {
        <ol class={props.orientation.class()} aria-label={props.label.clone()}>
            { for props.children.iter() }
        </ol>
    }
}
