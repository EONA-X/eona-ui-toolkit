use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum StepState {
    Pending,
    Current,
    Success,
    Danger,
    Warning,
}

impl StepState {
    fn class(self) -> &'static str {
        match self {
            StepState::Pending => "eona-stepper__step eona-stepper__step--pending",
            StepState::Current => "eona-stepper__step eona-stepper__step--current",
            StepState::Success => "eona-stepper__step eona-stepper__step--success",
            StepState::Danger => "eona-stepper__step eona-stepper__step--danger",
            StepState::Warning => "eona-stepper__step eona-stepper__step--warning",
        }
    }
    fn glyph(self) -> &'static str {
        match self {
            StepState::Pending => "",
            StepState::Current => "",
            StepState::Success => "\u{2713}",
            StepState::Danger => "\u{2715}",
            StepState::Warning => "!",
        }
    }
    fn word(self) -> &'static str {
        match self {
            StepState::Pending => " (pending)",
            StepState::Current => " (current)",
            StepState::Success => " (completed)",
            StepState::Danger => " (failed)",
            StepState::Warning => " (needs attention)",
        }
    }
    fn current(self) -> Option<&'static str> {
        match self {
            StepState::Current | StepState::Danger | StepState::Warning => Some("step"),
            StepState::Pending | StepState::Success => None,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ProgressStepProps {
    pub title: AttrValue,
    #[prop_or_default]
    pub description: Option<AttrValue>,
    #[prop_or(StepState::Pending)]
    pub state: StepState,
}

/// One step of a `ProgressStepper` (replaces PatternFly `ProgressStepperStep`;
/// its `Default` maps to `Current`).
///
/// Recommended mapping for EDC states. It lives in the host; the component does
/// no string matching. Take the happy-path list (negotiation: Initial,
/// Requested, Offered, Accepted, Agreed, Verified, Finalized; transfer: as in
/// edc-web-components `transfer_process_status.rs`):
///
/// - steps before the reached state -> `Success`
/// - the reached state -> `Current`, or `Success` when it is the last state
/// - later steps -> `Pending`
/// - TERMINATED -> `Danger` on the reached step
/// - SUSPENDED -> `Warning` on the reached step
#[function_component(ProgressStep)]
pub fn progress_step(props: &ProgressStepProps) -> Html {
    html! {
        <li class={props.state.class()} aria-current={props.state.current()}>
            <span class="eona-stepper__marker" aria-hidden="true">{ props.state.glyph() }</span>
            <div class="eona-stepper__text">
                <p class="eona-stepper__title">
                    { &props.title }
                    <span class="sr-only">{ props.state.word() }</span>
                </p>
                if let Some(d) = &props.description {
                    <p class="eona-stepper__description">{ d.clone() }</p>
                }
            </div>
        </li>
    }
}
