use yew::prelude::*;

/// Sidebar state, read by the CSS through `data-sidebar`.
#[derive(Clone, Copy, PartialEq)]
pub enum ShellSidebar {
    /// Visible on wide screens, hidden below 1024px.
    Auto,
    Expanded,
    Collapsed,
}

impl ShellSidebar {
    fn attr(self) -> &'static str {
        match self {
            ShellSidebar::Auto => "auto",
            ShellSidebar::Expanded => "expanded",
            ShellSidebar::Collapsed => "collapsed",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct AppShellProps {
    #[prop_or(ShellSidebar::Auto)]
    pub sidebar: ShellSidebar,
    /// Id of the [`crate::AppMain`] the skip link targets.
    #[prop_or(AttrValue::from("main"))]
    pub main_id: AttrValue,
    #[prop_or(AttrValue::from("Skip to content"))]
    pub skip_label: AttrValue,
    /// Fit inside a parent box instead of the viewport (previews, embeds).
    #[prop_or(false)]
    pub contained: bool,
    #[prop_or_default]
    pub children: Children,
}

/// Application frame: masthead, sidebar and main grid. Hosts toggle the sidebar
/// by flipping `data-sidebar` (see `data-shell-toggle` on [`crate::AppMasthead`]).
#[function_component(AppShell)]
pub fn app_shell(props: &AppShellProps) -> Html {
    let class = if props.contained {
        "eona-shell eona-shell--contained"
    } else {
        "eona-shell"
    };
    html! {
        <div class={class} data-sidebar={props.sidebar.attr()}>
            <a class="eona-shell__skip" href={format!("#{}", props.main_id)}>{ &props.skip_label }</a>
            { for props.children.iter() }
        </div>
    }
}
