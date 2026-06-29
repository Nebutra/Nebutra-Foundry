use warpui::assets::asset_cache::AssetSource;
use warpui::elements::{
    Align, Border, CacheOption, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment,
    Element, Flex, Image, MainAxisAlignment, MouseStateHandle, ParentElement, Radius, Text, Wrap,
};
use warpui::fonts::{Properties, Weight};
use warpui::ui_components::components::UiComponent;
use warpui::{AppContext, Entity, View, ViewContext, ViewHandle};

use super::settings_page::{
    MatchData, PageType, SettingsPageEvent, SettingsPageMeta, SettingsPageViewHandle,
    SettingsWidget,
};
use super::SettingsSection;
use crate::appearance::Appearance;
use crate::channel::ChannelState;
use crate::foundry_branding;
use crate::workspace::WorkspaceAction;

pub struct AboutPageView {
    page: PageType<Self>,
}

impl AboutPageView {
    pub fn new(_ctx: &mut ViewContext<AboutPageView>) -> Self {
        AboutPageView {
            page: PageType::new_monolith(AboutPageWidget::default(), None, false),
        }
    }
}

impl Entity for AboutPageView {
    type Event = SettingsPageEvent;
}

impl View for AboutPageView {
    fn ui_name() -> &'static str {
        "AboutPage"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        self.page.render(self, app)
    }
}

#[derive(Default)]
struct AboutPageWidget {
    copy_version_button_mouse_state: MouseStateHandle,
}

impl SettingsWidget for AboutPageWidget {
    type View = AboutPageView;

    fn search_terms(&self) -> &str {
        "about foundry nebutra version"
    }

    fn render(
        &self,
        _view: &AboutPageView,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let ui_font_family = appearance.ui_font_family();
        let active_text_color = theme.active_ui_text_color().into();
        let secondary_text_color = theme.nonactive_ui_text_color().into();

        let version = ChannelState::app_version().unwrap_or("v#.##.###");

        let logo = ConstrainedBox::new(
            Image::new(
                AssetSource::Bundled {
                    path: "bundled/svg/nebutra-foundry-logo.svg",
                },
                CacheOption::BySize,
            )
            .finish(),
        )
        .with_width(56.)
        .with_height(52.)
        .finish();

        let title = Text::new_inline(
            foundry_branding::SETTINGS_ABOUT_PRODUCT_NAME,
            ui_font_family,
            24.,
        )
        .with_color(active_text_color)
        .with_style(Properties::default().weight(Weight::Semibold))
        .finish();

        let description = Text::new(
            foundry_branding::SETTINGS_ABOUT_PRODUCT_DESCRIPTION,
            ui_font_family,
            13.,
        )
        .with_color(secondary_text_color)
        .with_line_height_ratio(1.35)
        .finish();

        let version_label = Text::new_inline(
            foundry_branding::SETTINGS_ABOUT_VERSION_LABEL,
            ui_font_family,
            12.,
        )
        .with_color(secondary_text_color)
        .finish();

        let version_text = Text::new_inline(version.to_string(), ui_font_family, 13.)
            .with_color(active_text_color)
            .finish();

        let copy_version_icon = appearance
            .ui_builder()
            .copy_button(16., self.copy_version_button_mouse_state.clone())
            .build()
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(WorkspaceAction::CopyVersion(version));
            })
            .finish();

        let version_row = Wrap::row()
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_children([
                Container::new(version_label)
                    .with_margin_top(16.)
                    .with_padding_right(10.)
                    .finish(),
                version_text,
                Container::new(copy_version_icon)
                    .with_margin_top(16.)
                    .with_padding_left(6.)
                    .finish(),
            ]);

        Align::new(
            ConstrainedBox::new(
                Container::new(
                    Flex::column()
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_child(logo)
                        .with_child(Container::new(title).with_margin_top(18.).finish())
                        .with_child(
                            Container::new(description)
                                .with_margin_top(8.)
                                .with_horizontal_padding(10.)
                                .finish(),
                        )
                        .with_child(version_row.finish())
                        .with_child(
                            Container::new(
                                Text::new(
                                    foundry_branding::SETTINGS_ABOUT_COPYRIGHT,
                                    ui_font_family,
                                    11.,
                                )
                                .with_color(secondary_text_color)
                                .with_line_height_ratio(1.35)
                                .finish(),
                            )
                            .with_margin_top(18.)
                            .with_horizontal_padding(16.)
                            .finish(),
                        )
                        .finish(),
                )
                .with_uniform_padding(32.)
                .with_background(theme.surface_overlay_1())
                .with_border(Border::all(1.).with_border_fill(theme.outline()))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
                .finish(),
            )
            .with_max_width(430.)
            .finish(),
        )
        .finish()
    }
}

impl SettingsPageMeta for AboutPageView {
    fn section() -> SettingsSection {
        SettingsSection::About
    }

    fn should_render(&self, _ctx: &AppContext) -> bool {
        true
    }

    fn update_filter(&mut self, query: &str, ctx: &mut ViewContext<Self>) -> MatchData {
        self.page.update_filter(query, ctx)
    }

    fn scroll_to_widget(&mut self, widget_id: &'static str) {
        self.page.scroll_to_widget(widget_id)
    }

    fn clear_highlighted_widget(&mut self) {
        self.page.clear_highlighted_widget();
    }
}

impl From<ViewHandle<AboutPageView>> for SettingsPageViewHandle {
    fn from(view_handle: ViewHandle<AboutPageView>) -> Self {
        SettingsPageViewHandle::About(view_handle)
    }
}
