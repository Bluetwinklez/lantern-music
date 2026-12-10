//! The theme store dialog: browse Spicetify themes, see their colour
//! schemes as swatches, and install them as palettes.

use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Stroke};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, Loadable};
use crate::spicetify::{self, Scheme};
use crate::theme::{self, Icon};
use crate::theme_store::StoreTheme;

/// The colours a scheme's swatches show, in the order Spotify draws them.
const SWATCHES: [&str; 5] = ["main", "sidebar", "card", "text", "button"];

pub fn show(app: &mut App, ctx: &egui::Context) {
    let palette = app.palette;
    let locale = app.locale;
    let frame = Frame::new()
        .fill(palette.overlay)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(theme::RADIUS + 4))
        .inner_margin(Margin::same(24))
        .shadow(egui::epaint::Shadow {
            offset: [0, 10],
            blur: 40,
            spread: 0,
            color: palette.shadow,
        });
    let window = ctx.content_rect().size();
    let width = (window.x - 96.0).clamp(320.0, 640.0);
    let height = (window.y - 260.0).clamp(160.0, 520.0);
    let response = egui::Modal::new(egui::Id::unique("theme-store"))
        .frame(frame)
        .backdrop_color(Color32::from_black_alpha(if palette.dark { 150 } else { 80 }))
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                theme::text(
                    ui,
                    gettext(locale, "Theme store"),
                    theme::bold(20.0),
                    palette.text,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let close = gettext(locale, "Close");
                    if theme::icon_button(ui, Icon::X, 18.0, palette.secondary, palette.text, &close)
                        .on_hover_text(close.as_ref())
                        .clicked()
                    {
                        app.actions.push(Action::CloseDialog);
                    }
                    let loading = matches!(app.theme_store.catalog, Loadable::Loading);
                    let refresh = gettext(locale, "Refresh");
                    if !loading
                        && theme::icon_button(ui, Icon::Refresh, 18.0, palette.secondary, palette.text, &refresh)
                            .on_hover_text(refresh.as_ref())
                            .clicked()
                    {
                        app.actions.push(Action::ReloadThemeStore);
                    }
                });
            });
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(gettext(
                        locale,
                        "Colour schemes from Spicetify themes on GitHub. Only their colours are used: their styles and extensions do not apply to Lantern Music.",
                    ))
                    .font(theme::regular(13.0))
                    .color(palette.secondary),
                )
                .wrap(),
            );
            ui.add_space(10.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.theme_store.filter)
                    .hint_text(gettext(locale, "Filter themes"))
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(10.0);

            let themes = match &app.theme_store.catalog {
                Loadable::NotLoaded | Loadable::Loading => {
                    ui.horizontal(|ui| {
                        theme::spinner(ui, 16.0, palette.secondary);
                        theme::subtle(ui, &palette, &gettext(locale, "Loading themes from GitHub…"));
                    });
                    return;
                }
                Loadable::Failed(error) => {
                    let error = error.clone();
                    theme::text(
                        ui,
                        gettext(locale, "Couldn't load the themes: {error}").replace("{error}", &error),
                        theme::regular(13.0),
                        palette.danger,
                    );
                    ui.add_space(8.0);
                    if theme::pill_button(ui, &palette, &gettext(locale, "Try again"), true).clicked() {
                        app.actions.push(Action::ReloadThemeStore);
                    }
                    return;
                }
                Loadable::Loaded(themes) => themes.clone(),
            };
            let filter = app.theme_store.filter.clone();
            let shown: Vec<&StoreTheme> = themes.iter().filter(|theme| theme.matches(&filter)).collect();
            if shown.is_empty() {
                theme::subtle(ui, &palette, &gettext(locale, "No theme matches."));
                return;
            }
            egui::ScrollArea::vertical()
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for store_theme in shown {
                        theme_card(app, ui, store_theme);
                        ui.add_space(8.0);
                    }
                });
        });
    app.dialog_rect = Some(response.response.rect);
    if response.should_close() {
        app.actions.push(Action::CloseDialog);
    }
}

fn theme_card(app: &mut App, ui: &mut egui::Ui, store_theme: &StoreTheme) {
    let palette = app.palette;
    let locale = app.locale;
    Frame::new()
        .fill(palette.surface)
        .corner_radius(CornerRadius::same(theme::RADIUS))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::text(
                    ui,
                    store_theme.name.clone(),
                    theme::semibold(15.0),
                    palette.text,
                );
                let badge = if store_theme.official {
                    gettext(locale, "Official").into_owned()
                } else {
                    format!("★ {}", store_theme.stars)
                };
                theme::text(ui, badge, theme::regular(12.0), palette.secondary);
            });
            let by = if store_theme.authors.is_empty() {
                store_theme.repo.clone()
            } else {
                format!("{} · {}", store_theme.authors.join(", "), store_theme.repo)
            };
            theme::text(ui, by, theme::regular(12.0), palette.dim);
            if !store_theme.description.is_empty() && store_theme.description != store_theme.name {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&store_theme.description)
                            .font(theme::regular(13.0))
                            .color(palette.secondary),
                    )
                    .wrap(),
                );
            }
            ui.add_space(6.0);
            let key = store_theme.key();
            match app.theme_store.schemes.get(&key) {
                None | Some(Loadable::NotLoaded) => {
                    if theme::soft_button(
                        ui,
                        &palette,
                        Some(Icon::Eye),
                        &gettext(locale, "Show colours"),
                        false,
                    )
                    .clicked()
                    {
                        app.actions
                            .push(Action::LoadThemeSchemes(store_theme.clone()));
                    }
                }
                Some(Loadable::Loading) => {
                    ui.horizontal(|ui| {
                        theme::spinner(ui, 14.0, palette.secondary);
                        theme::subtle(ui, &palette, &gettext(locale, "Loading colours…"));
                    });
                }
                Some(Loadable::Failed(error)) => {
                    let error = error.clone();
                    ui.horizontal_wrapped(|ui| {
                        theme::text(
                            ui,
                            gettext(locale, "Couldn't load the colours: {error}")
                                .replace("{error}", &error),
                            theme::regular(12.0),
                            palette.danger,
                        );
                        if theme::soft_button(
                            ui,
                            &palette,
                            Some(Icon::Refresh),
                            &gettext(locale, "Try again"),
                            false,
                        )
                        .clicked()
                        {
                            app.theme_store.schemes.remove(&key);
                            app.actions
                                .push(Action::LoadThemeSchemes(store_theme.clone()));
                        }
                    });
                }
                Some(Loadable::Loaded(schemes)) => {
                    let schemes = schemes.clone();
                    for scheme in &schemes {
                        scheme_row(app, ui, store_theme, scheme);
                    }
                    if schemes.len() > 1 {
                        ui.add_space(4.0);
                        if theme::soft_button(
                            ui,
                            &palette,
                            Some(Icon::Plus),
                            &gettext(locale, "Install all"),
                            false,
                        )
                        .clicked()
                        {
                            app.actions.push(Action::InstallThemeSchemes {
                                theme: store_theme.name.clone(),
                                schemes,
                            });
                        }
                    }
                }
            }
        });
}

fn scheme_row(app: &mut App, ui: &mut egui::Ui, store_theme: &StoreTheme, scheme: &Scheme) {
    let palette = app.palette;
    let locale = app.locale;
    ui.horizontal(|ui| {
        let side = 18.0;
        for key in SWATCHES {
            let Some(rgb) = scheme.colors.get(key) else {
                continue;
            };
            let (rect, _) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::hover());
            ui.painter().rect(
                rect,
                CornerRadius::same(4),
                Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                Stroke::new(1.0, palette.outline),
                egui::StrokeKind::Inside,
            );
        }
        ui.add_space(6.0);
        theme::text(ui, scheme.name.clone(), theme::regular(13.0), palette.text);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let file = spicetify::file_name(&store_theme.name, &scheme.name);
            if app.theme_store.installed.contains(&file) {
                theme::subtle(ui, &palette, &gettext(locale, "Installed"));
            } else if theme::soft_button(ui, &palette, None, &gettext(locale, "Install"), false)
                .clicked()
            {
                app.actions.push(Action::InstallThemeSchemes {
                    theme: store_theme.name.clone(),
                    schemes: vec![scheme.clone()],
                });
            }
        });
    });
}
