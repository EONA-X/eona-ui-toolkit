use yew::prelude::*;

use crate::atoms::{
    Button, ButtonVariant, Checkbox, CopyableValue, DataTableBody, DataTableCell,
    DataTableCellKind, DataTableHead, DataTableHeading, DataTableRow, DataTableSort,
    DescriptionItem, ProgressStep, Select, SelectOption, SidebarNavItem, Skeleton, SkeletonShape,
    SkeletonWidth, Spinner, SpinnerSize, StatusLabel, StatusTone, StepState, Switch, TabPanel,
    TextInput, TextInputKind, Textarea,
};
use crate::molecules::{
    ActionMenu, ActionMenuItem, Alert, AlertVariant, AppModal, AppModalBody, AppModalFooter,
    Breadcrumb, BreadcrumbItem, Card, CardBody, CardFooter, CardFooterAlign, CardHeader,
    DescriptionLayout, DescriptionList, Drawer, EmptyState, FormActions, FormActionsAlign,
    FormField, FormSection, MenuAlign, MenuToggle, ModalSize, OverlayPlacement, PageHeader,
    Pagination, PaginationItem, PaginationItemKind, Popover, PopoverTrigger, ProgressStepper,
    SearchInput, SectionHead, SidebarNav, SidebarNavGroup, StepperOrientation, TabItem, Tabs,
    Toast, ToastPosition, ToastStack, Toolbar, ToolbarAlign, ToolbarGroup, Tooltip,
};
use crate::organisms::{
    AppMain, AppMasthead, AppShell, AppSidebar, DataTable, DataTableStatus, ShellSidebar,
};

use super::components_gallery::usage_example;

fn tab(name: &'static str, label: &'static str, selected: bool) -> TabItem {
    TabItem {
        name: name.into(),
        label: label.into(),
        selected,
        disabled: false,
    }
}

fn crumb(label: &'static str, href: Option<&'static str>, current: bool) -> BreadcrumbItem {
    BreadcrumbItem {
        label: label.into(),
        href: href.map(AttrValue::from),
        current,
    }
}

/// Application primitives (#1462 phase 0, #1463 phase 0b): shell, data, forms, feedback,
/// navigation, progress and overlays. Gallery controls are inert: hosts attach behaviour through the
/// class names and `data-*` hooks; only native `<details>` works here.
pub(crate) fn app_primitives() -> Html {
    html! { <>
        { app_shell_section() }
        { app_data_section() }
        { app_forms_section() }
        { app_feedback_section() }
        { app_nav_section() }
        { app_progress_section() }
        { app_overlay_section() }
    </> }
}

fn app_shell_section() -> Html {
    html! {
        <section class="block" id="app-shell">
            <div class="wrap">
                <SectionHead number="A1" kicker="application" title="Shell and layout" />
                <p class="section-intro">
                    { "The frame of a product page: masthead, sidebar navigation, main region, page header \
                       and toolbar. The sidebar toggle is a plain button; the host flips \
                       data-sidebar on the shell." }
                </p>
                { usage_example("usage-app-shell", &["AppShell", "AppMasthead", "AppSidebar", "SidebarNav", "SidebarNavGroup", "SidebarNavItem", "AppMain", "PageHeader", "Toolbar", "ToolbarGroup"], r##"<AppShell contained=true>
    <AppMasthead product="Dataspace" sidebar_id="gallery-sidebar">{ "Tenant" }</AppMasthead>
    <AppSidebar id="gallery-sidebar">
        <SidebarNav>
            <SidebarNavGroup title="Catalogue">
                <SidebarNavItem href="#" label="Assets" active=true />
                <SidebarNavItem href="#" label="Policies" />
            </SidebarNavGroup>
        </SidebarNav>
    </AppSidebar>
    <AppMain id="gallery-main">
        <PageHeader title="Assets" description="Everything you publish.">
            <Button label="New asset" />
        </PageHeader>
        <Toolbar label="Asset filters">
            <ToolbarGroup>{ "Filters" }</ToolbarGroup>
            <ToolbarGroup align={ToolbarAlign::End}>{ "Export" }</ToolbarGroup>
        </Toolbar>
    </AppMain>
</AppShell>"##, html! { <>
                    <div style="height:420px;border:1px solid var(--eona-border);border-radius:12px;overflow:hidden;">
                        <AppShell contained=true sidebar={ShellSidebar::Expanded} main_id="gallery-main">
                            <AppMasthead product="Dataspace" sidebar_id="gallery-sidebar" sidebar_expanded=true>
                                <StatusLabel label="Tenant: Eona-X" />
                            </AppMasthead>
                            <AppSidebar id="gallery-sidebar">
                                <SidebarNav>
                                    <SidebarNavGroup title="Catalogue">
                                        <SidebarNavItem href="#" label="Assets" active=true />
                                        <SidebarNavItem href="#" label="Policies" />
                                    </SidebarNavGroup>
                                    <SidebarNavGroup title="Exchange">
                                        <SidebarNavItem href="#" label="Negotiations" />
                                        <SidebarNavItem href="#" label="Transfers" />
                                    </SidebarNavGroup>
                                </SidebarNav>
                            </AppSidebar>
                            <AppMain id="gallery-main">
                                <PageHeader title="Assets" description="Everything you publish to the dataspace.">
                                    <Button label="New asset" compact=true />
                                </PageHeader>
                                <Toolbar label="Asset filters">
                                    <ToolbarGroup>
                                        <TextInput id="gallery-shell-search" kind={TextInputKind::Search} placeholder="Search assets" />
                                    </ToolbarGroup>
                                    <ToolbarGroup align={ToolbarAlign::End}>
                                        <Button label="Export" variant={ButtonVariant::Secondary} compact=true />
                                    </ToolbarGroup>
                                </Toolbar>
                            </AppMain>
                        </AppShell>
                    </div>
                </> }) }
                { usage_example("usage-app-card", &["Card", "CardHeader", "CardBody", "CardFooter", "Button"], r##"<Card>
    <CardHeader title="Flight schedule" />
    <CardBody>{ "1 204 records, updated daily." }</CardBody>
    <CardFooter align={CardFooterAlign::End}>
        <Button label="Cancel" variant={ButtonVariant::Secondary} />
        <Button label="Publish" />
    </CardFooter>
</Card>"##, html! { <>
                    <Card>
                        <CardHeader title="Flight schedule" />
                        <CardBody><p>{ "1 204 records, updated daily." }</p></CardBody>
                        <CardFooter align={CardFooterAlign::End}>
                            <Button label="Cancel" variant={ButtonVariant::Secondary} compact=true />
                            <Button label="Publish" compact=true />
                        </CardFooter>
                    </Card>
                </> }) }
            </div>
        </section>
    }
}

fn app_data_section() -> Html {
    html! {
        <section class="block" id="app-data">
            <div class="wrap">
                <SectionHead number="A2" kicker="application" title="Data display" />
                <p class="section-intro">
                    { "Table, pagination, description list, empty state and copyable value. Sorting and \
                       paging are the host's: buttons expose data-sort and data-page." }
                </p>
                { usage_example("usage-app-data", &["DataTable", "DataTableHead", "DataTableHeading", "DataTableBody", "DataTableRow", "DataTableCell", "Pagination", "PaginationItem"], r##"<DataTable caption="Assets">
    <DataTableHead>
        <DataTableHeading name="name" label="Name" sort={DataTableSort::Ascending} />
        <DataTableHeading name="records" label="Records" sort={DataTableSort::Unsorted} numeric=true />
    </DataTableHead>
    <DataTableBody>
        <DataTableRow row_id="a1">
            <DataTableCell kind={DataTableCellKind::RowHeader}>{ "Flight schedule" }</DataTableCell>
            <DataTableCell kind={DataTableCellKind::Numeric}>{ "1 204" }</DataTableCell>
        </DataTableRow>
    </DataTableBody>
</DataTable>
<Pagination summary="1 – 10">
    <PaginationItem label="Previous" page="prev" kind={PaginationItemKind::Previous} disabled=true />
    <PaginationItem label="1" page="1" current=true />
    <PaginationItem label="2" page="2" />
    <PaginationItem label="Next" page="next" kind={PaginationItemKind::Next} />
</Pagination>"##, html! { <>
                    <DataTable caption="Assets">
                        <DataTableHead>
                            <DataTableHeading name="name" label="Name" sort={DataTableSort::Ascending} />
                            <DataTableHeading name="records" label="Records" sort={DataTableSort::Unsorted} numeric=true />
                            <DataTableHeading name="actions" label="Actions" label_hidden=true />
                        </DataTableHead>
                        <DataTableBody>
                            <DataTableRow row_id="gallery-row-1">
                                <DataTableCell kind={DataTableCellKind::RowHeader}>{ "Flight schedule" }</DataTableCell>
                                <DataTableCell kind={DataTableCellKind::Numeric} label="Records">{ "1 204" }</DataTableCell>
                                <DataTableCell kind={DataTableCellKind::Actions}><Button label="Open" variant={ButtonVariant::Plain} compact=true /></DataTableCell>
                            </DataTableRow>
                            <DataTableRow row_id="gallery-row-2">
                                <DataTableCell kind={DataTableCellKind::RowHeader}>{ "Station list" }</DataTableCell>
                                <DataTableCell kind={DataTableCellKind::Numeric} label="Records">{ "86" }</DataTableCell>
                                <DataTableCell kind={DataTableCellKind::Actions}><Button label="Open" variant={ButtonVariant::Plain} compact=true /></DataTableCell>
                            </DataTableRow>
                        </DataTableBody>
                    </DataTable>
                    <DataTable caption="Loading" status={DataTableStatus::Loading} compact=true>
                        <DataTableHead><DataTableHeading name="name" label="Name" /></DataTableHead>
                    </DataTable>
                    <DataTable caption="Empty" status={DataTableStatus::Empty} status_text="No asset matches" compact=true>
                        <DataTableHead><DataTableHeading name="name" label="Name" /></DataTableHead>
                    </DataTable>
                    <Pagination summary="1 – 10">
                        <PaginationItem label="Previous" page="prev" kind={PaginationItemKind::Previous} disabled=true />
                        <PaginationItem label="1" page="1" current=true />
                        <PaginationItem label="2" page="2" />
                        <PaginationItem label="3" page="3" />
                        <PaginationItem label="Next" page="next" kind={PaginationItemKind::Next} />
                    </Pagination>
                </> }) }
                { usage_example("usage-app-data-details", &["DescriptionList", "DescriptionItem", "EmptyState", "CopyableValue"], r##"<DescriptionList layout={DescriptionLayout::Horizontal}>
    <DescriptionItem term="Provider">{ "Eona-X" }</DescriptionItem>
    <DescriptionItem term="Asset id"><CopyableValue value="urn:uuid:3f2c" /></DescriptionItem>
</DescriptionList>
<EmptyState title="No policy yet" body="Create your first policy to share data." />"##, html! { <>
                    <div class="gallery-row">
                        <DescriptionList layout={DescriptionLayout::Horizontal}>
                            <DescriptionItem term="Provider">{ "Eona-X" }</DescriptionItem>
                            <DescriptionItem term="Asset id"><CopyableValue value="urn:uuid:3f2c6a1e-7b2d-4d51" /></DescriptionItem>
                        </DescriptionList>
                        <EmptyState title="No policy yet" body="Create your first policy to share data.">
                            <Button label="New policy" compact=true />
                        </EmptyState>
                    </div>
                </> }) }
            </div>
        </section>
    }
}

fn app_forms_section() -> Html {
    html! {
        <section class="block" id="app-forms">
            <div class="wrap">
                <SectionHead number="A3" kicker="application" title="Forms" />
                <p class="section-intro">
                    { "Native controls in the product look. Value and checked are absent by default, so a \
                       React or Svelte host can drive them as controlled inputs." }
                </p>
                { usage_example("usage-app-forms", &["FormSection", "FormField", "TextInput", "Textarea", "Select", "SelectOption", "Checkbox", "Switch", "FormActions", "Button"], r##"<FormSection title="Asset" description="Shown in the catalogue.">
    <FormField id="gallery-asset-name" label="Name" required=true help="Unique per provider.">
        <TextInput id="gallery-asset-name" required=true />
    </FormField>
    <FormField id="gallery-asset-kind" label="Kind">
        <Select id="gallery-asset-kind" placeholder="Choose a kind">
            <SelectOption value="dataset" label="Dataset" />
            <SelectOption value="api" label="API" selected=true />
        </Select>
    </FormField>
    <Checkbox id="gallery-asset-public" label="Public" />
    <Switch id="gallery-asset-active" label="Active" checked=true />
</FormSection>
<FormActions align={FormActionsAlign::End}>
    <Button label="Cancel" variant={ButtonVariant::Secondary} />
    <Button label="Save" submit=true />
</FormActions>"##, html! { <>
                    <FormSection title="Asset" description="Shown in the catalogue.">
                        <FormField id="gallery-asset-name" label="Name" required=true help="Unique per provider.">
                            <TextInput id="gallery-asset-name" required=true described_by="gallery-asset-name-help" />
                        </FormField>
                        <FormField id="gallery-asset-id" label="Identifier" error="Already used.">
                            <TextInput id="gallery-asset-id" value="urn:uuid:3f2c" invalid=true mono=true />
                        </FormField>
                        <FormField id="gallery-asset-kind" label="Kind">
                            <Select id="gallery-asset-kind" placeholder="Choose a kind">
                                <SelectOption value="dataset" label="Dataset" />
                                <SelectOption value="api" label="API" selected=true />
                            </Select>
                        </FormField>
                        <FormField id="gallery-asset-desc" label="Description">
                            <Textarea id="gallery-asset-desc" placeholder="What does it contain?" />
                        </FormField>
                        <Checkbox id="gallery-asset-public" label="Public in the catalogue" />
                        <Switch id="gallery-asset-active" label="Active" checked=true />
                    </FormSection>
                    <FormActions align={FormActionsAlign::End}>
                        <Button label="Cancel" variant={ButtonVariant::Secondary} />
                        <Button label="Delete" variant={ButtonVariant::Danger} />
                        <Button label="Save" submit=true />
                    </FormActions>
                </> }) }
            </div>
        </section>
    }
}

fn app_feedback_section() -> Html {
    html! {
        <section class="block" id="app-feedback">
            <div class="wrap">
                <SectionHead number="A4" kicker="application" title="Feedback" />
                <p class="section-intro">
                    { "Alerts, toasts, status labels, spinner and skeleton placeholders. Dismiss buttons carry \
                       data-dismiss; animation stops under prefers-reduced-motion." }
                </p>
                { usage_example("usage-app-feedback", &["Alert", "Toast", "ToastStack", "StatusLabel", "Spinner", "Skeleton"], r##"<Alert title="Saved" variant={AlertVariant::Success}>{ "The asset is published." }</Alert>
<Alert title="Check the policy" variant={AlertVariant::Warning} dismissible=true />
<StatusLabel label="Active" tone={StatusTone::Success} />
<Spinner size={SpinnerSize::Small} />
<Skeleton shape={SkeletonShape::Line} width={SkeletonWidth::Half} />
<ToastStack inline=true>
    <Toast title="Transfer started" variant={AlertVariant::Info} />
</ToastStack>"##, html! { <>
                    <Alert title="Saved" variant={AlertVariant::Success}>{ "The asset is published." }</Alert>
                    <Alert title="Check the policy" variant={AlertVariant::Warning} dismissible=true>{ "Two rules overlap." }</Alert>
                    <Alert title="Negotiation failed" variant={AlertVariant::Danger} compact=true>{ "The counterparty refused." }</Alert>
                    <div class="gallery-row">
                        <StatusLabel label="Neutral" />
                        <StatusLabel label="Info" tone={StatusTone::Info} />
                        <StatusLabel label="Active" tone={StatusTone::Success} />
                        <StatusLabel label="Pending" tone={StatusTone::Warning} />
                        <StatusLabel label="Failed" tone={StatusTone::Danger} compact=true />
                    </div>
                    <div class="gallery-row">
                        <Spinner size={SpinnerSize::Small} />
                        <Spinner />
                        <Spinner size={SpinnerSize::Large} />
                    </div>
                    <div style="max-width:320px;">
                        <Skeleton shape={SkeletonShape::Circle} />
                        <Skeleton />
                        <Skeleton width={SkeletonWidth::ThreeQuarters} />
                        <Skeleton shape={SkeletonShape::Block} width={SkeletonWidth::Half} />
                    </div>
                    <ToastStack inline=true position={ToastPosition::BottomEnd}>
                        <Toast title="Transfer started" variant={AlertVariant::Info}>{ "Follow it in Transfers." }</Toast>
                    </ToastStack>
                </> }) }
            </div>
        </section>
    }
}

fn app_nav_section() -> Html {
    html! {
        <section class="block" id="app-nav">
            <div class="wrap">
                <SectionHead number="A5" kicker="application" title="Navigation" />
                <p class="section-intro">
                    { "Breadcrumb, tabs and an action menu. Tabs expose data-tab and data-tabs-id for the host; \
                       the menu opens natively through details." }
                </p>
                { usage_example("usage-app-nav", &["Breadcrumb", "Tabs", "TabPanel", "ActionMenu", "ActionMenuItem"], r##"<Breadcrumb items={vec![
    BreadcrumbItem { label: "Assets".into(), href: Some("#".into()), current: false },
    BreadcrumbItem { label: "Flight schedule".into(), href: None, current: true },
]} />
<Tabs id="gallery-tabs" label="Asset" tabs={tabs}>
    <TabPanel tabs_id="gallery-tabs" tab="overview" selected=true>{ "…" }</TabPanel>
    <TabPanel tabs_id="gallery-tabs" tab="policies">{ "…" }</TabPanel>
</Tabs>
<ActionMenu id="gallery-menu" label="Actions">
    <ActionMenuItem label="Edit" action="edit" />
    <ActionMenuItem label="Delete" action="delete" danger=true />
</ActionMenu>"##, html! { <>
                    <Breadcrumb items={vec![
                        crumb("Assets", Some("#"), false),
                        crumb("Flight schedule", None, true),
                    ]} />
                    <Tabs id="gallery-tabs" label="Asset" tabs={vec![
                        tab("overview", "Overview", true),
                        tab("policies", "Policies", false),
                        tab("history", "History", false),
                    ]}>
                        <TabPanel tabs_id="gallery-tabs" tab="overview" selected=true>
                            <p>{ "Overview content." }</p>
                        </TabPanel>
                        <TabPanel tabs_id="gallery-tabs" tab="policies">
                            <p>{ "Policies content." }</p>
                        </TabPanel>
                        <TabPanel tabs_id="gallery-tabs" tab="history">
                            <p>{ "History content." }</p>
                        </TabPanel>
                    </Tabs>
                    <div class="gallery-row">
                        <ActionMenu id="gallery-menu" label="Actions">
                            <ActionMenuItem label="Edit" action="edit" />
                            <ActionMenuItem label="Duplicate" action="duplicate" />
                            <ActionMenuItem label="Delete" action="delete" danger=true />
                        </ActionMenu>
                        <ActionMenu id="gallery-menu-kebab" label="Row actions" toggle={MenuToggle::Kebab} align={MenuAlign::End}>
                            <ActionMenuItem label="Open" action="open" />
                        </ActionMenu>
                    </div>
                </> }) }
            </div>
        </section>
    }
}

fn app_progress_section() -> Html {
    html! {
        <section class="block" id="app-progress">
            <div class="wrap">
                <SectionHead number="A6" kicker="application" title="Progress and search" />
                <p class="section-intro">
                    { "A stepper for negotiation and transfer status, and a search field with a clear button. \
                       The host maps its states to StepState; it clears the field on a click on \
                       data-clear and refocuses the input." }
                </p>
                { usage_example("usage-app-progress", &["ProgressStepper", "ProgressStep", "SearchInput"], r##"<ProgressStepper label="Contract negotiation progress">
    <ProgressStep title="Requested" state={StepState::Success} />
    <ProgressStep title="Offered" state={StepState::Current} description="Waiting for the provider" />
    <ProgressStep title="Agreed" />
</ProgressStepper>
<SearchInput id="gallery-search" label="Search assets" value="flight" submit_label="Search" />"##, html! { <>
                    <ProgressStepper label="Contract negotiation progress">
                        <ProgressStep title="Requested" state={StepState::Success} />
                        <ProgressStep title="Offered" state={StepState::Current} description="Waiting for the provider" />
                        <ProgressStep title="Agreed" />
                        <ProgressStep title="Finalized" />
                    </ProgressStepper>
                    <ProgressStepper label="Transfer failed" orientation={StepperOrientation::Vertical}>
                        <ProgressStep title="Requested" state={StepState::Success} />
                        <ProgressStep title="Started" state={StepState::Danger} description="Terminated by the provider" />
                        <ProgressStep title="Completed" />
                    </ProgressStepper>
                    <ProgressStepper label="Transfer suspended">
                        <ProgressStep title="Started" state={StepState::Warning} description="Suspended" />
                        <ProgressStep title="Completed" />
                    </ProgressStepper>
                    <div style="max-width:420px;">
                        <SearchInput id="gallery-search" label="Search assets" value="flight" submit_label="Search" />
                        <SearchInput id="gallery-search-empty" label="Search policies" />
                    </div>
                </> }) }
            </div>
        </section>
    }
}

fn app_overlay_section() -> Html {
    html! {
        <section class="block" id="app-overlay">
            <div class="wrap">
                <SectionHead number="A7" kicker="application" title="Overlays" />
                <p class="section-intro">
                    { "Popover, tooltip, drawer and application modal. The host toggles hidden and \
                       aria-expanded on data-popover-toggle, data-drawer-toggle and data-modal-open, and closes \
                       on data-dismiss. Tooltips work with CSS alone. The modal is closed here because it \
                       covers the page." }
                </p>
                { usage_example("usage-app-overlay", &["Popover", "Tooltip", "Drawer", "AppModal", "AppModalBody", "AppModalFooter", "Button"], r##"<Popover id="gallery-popover" trigger_label="What is a contract?" title="Contract" open=true>
    { "An agreement between a provider and a consumer." }
</Popover>
<Tooltip id="gallery-tip" text="Copy the identifier">{ "Asset id" }</Tooltip>
<div class="eona-drawer-frame">
    <div>{ "Main content" }</div>
    <Drawer id="gallery-drawer" title="Asset details" open=true inline=true>{ "…" }</Drawer>
</div>
<AppModal id="gallery-app-modal" title="Delete asset" size={ModalSize::Small}>
    <AppModalBody>{ "This cannot be undone." }</AppModalBody>
    <AppModalFooter>
        <Button label="Cancel" variant={ButtonVariant::Secondary} />
        <Button label="Delete" variant={ButtonVariant::Danger} />
    </AppModalFooter>
</AppModal>"##, html! { <>
                    <div class="gallery-row" style="padding-bottom:120px;">
                        <Popover id="gallery-popover" trigger_label="What is a contract?" title="Contract" open=true>
                            { "An agreement between a provider and a consumer." }
                        </Popover>
                        <Popover id="gallery-popover-help" trigger_label="Help" trigger={PopoverTrigger::Help} placement={OverlayPlacement::Right}>
                            { "Closed until the host opens it." }
                        </Popover>
                        <Tooltip id="gallery-tip" text="Copy the identifier">{ "Asset id" }</Tooltip>
                        <Tooltip id="gallery-tip-bottom" text="Opens below" placement={OverlayPlacement::Bottom}>{ "Hover or focus me" }</Tooltip>
                    </div>
                    <div class="eona-drawer-frame" style="min-height:220px;">
                        <div><p>{ "Main content stays beside the inline drawer." }</p></div>
                        <Drawer id="gallery-drawer" title="Asset details" open=true inline=true>
                            <p>{ "Flight schedule, 12 000 records." }</p>
                        </Drawer>
                    </div>
                    <div class="eona-drawer-frame" style="min-height:220px;">
                        <div class="gallery-row">
                            <button type="button" class="btn btn-secondary" data-drawer-toggle="gallery-drawer-overlay" aria-controls="gallery-drawer-overlay" aria-expanded="false">{ "Open drawer" }</button>
                        </div>
                        <Drawer id="gallery-drawer-overlay" title="Filters">
                            <p>{ "Overlay drawer, closed until the opener is used." }</p>
                        </Drawer>
                    </div>
                    <div class="gallery-row">
                        <button type="button" class="btn btn-secondary" data-modal-open="gallery-app-modal" aria-controls="gallery-app-modal" aria-haspopup="dialog">{ "Delete asset" }</button>
                    </div>
                    <AppModal id="gallery-app-modal" title="Delete asset" size={ModalSize::Small}>
                        <AppModalBody><p>{ "This cannot be undone." }</p></AppModalBody>
                        <AppModalFooter>
                            <Button label="Cancel" variant={ButtonVariant::Secondary} />
                            <Button label="Delete" variant={ButtonVariant::Danger} />
                        </AppModalFooter>
                    </AppModal>
                </> }) }
            </div>
        </section>
    }
}
