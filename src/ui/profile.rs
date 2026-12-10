//! The signed-in account's profile, opened from the avatar menu: the
//! account's name and picture, its followers, its public playlists, the
//! artists it follows, and its top artists and songs.
//!
//! Everything here comes from reads Lantern Music already makes: `/me` for the
//! header, the Library's playlists and followed artists, and Home's top
//! artists and songs (the `user-top-read` scope).

use egui::Vec2;

use crate::api::models::{Playlist, pick_image};
use crate::app::App;
use crate::i18n::{gettext, ngettext};
use crate::model::{Action, Page};
use crate::theme::{self, Icon};

use super::widgets;

/// The side of the profile picture.
const AVATAR: f32 = 128.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let Some(user) = app.user.clone() else {
        ui.add_space(24.0);
        widgets::loading_row(ui, &palette, app.locale);
        return;
    };

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(AVATAR), egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            let url = pick_image(&user.images, app.art_px(AVATAR));
            if url.is_some() {
                widgets::paint_cover(
                    ui,
                    &palette,
                    url,
                    rect,
                    AVATAR / 2.0,
                    Icon::User,
                    Some(app.backend.art()),
                );
            } else {
                ui.painter()
                    .circle_filled(rect.center(), AVATAR / 2.0, palette.accent);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    initial(user.name()),
                    theme::bold(52.0),
                    palette.on_accent,
                );
            }
        }
        ui.add_space(20.0);
        ui.vertical(|ui| {
            ui.add_space(AVATAR / 2.0 - 40.0);
            theme::text(
                ui,
                gettext(app.locale, "Profile"),
                theme::semibold(13.0),
                palette.secondary,
            );
            theme::text(ui, user.name(), theme::bold(34.0), palette.text);
            let details = details(app, &user);
            if !details.is_empty() {
                ui.add_space(2.0);
                theme::text(ui, details, theme::regular(14.0), palette.secondary);
            }
        });
    });
    ui.add_space(20.0);

    let public = public_playlists(app, &user.id);
    if !public.is_empty() {
        widgets::shelf(
            ui,
            &palette,
            "profile-public-playlists",
            &gettext(app.locale, "Public playlists"),
            |ui| super::home::playlist_cards(app, ui, "profile-playlist-menu", &public),
        );
    }
    following(app, ui);
    super::home::top_artists(app, ui);
    super::home::top_tracks(app, ui);
}

/// The plan and followers under the name, as one line.
fn details(app: &App, user: &crate::api::models::User) -> String {
    let mut parts = Vec::new();
    if let Some(product) = user
        .product
        .as_deref()
        .filter(|product| !product.is_empty())
    {
        parts.push(capitalize(product));
    }
    if let Some(followers) = &user.followers {
        parts.push(follower_count(app.locale, followers.total));
    }
    let public = public_playlists(app, &user.id).len();
    if public > 0 {
        parts.push(
            app.locale
                .playlist_count(u32::try_from(public).unwrap_or(u32::MAX)),
        );
    }
    parts.join(" • ")
}

/// "{count} followers", in the locale's plural form.
pub fn follower_count(locale: crate::i18n::Locale, total: u64) -> String {
    ngettext(
        locale,
        // Translators: {count} is the number of people who follow an artist.
        "{count} follower",
        "{count} followers",
        u32::try_from(total).unwrap_or(u32::MAX),
    )
    .replace("{count}", &crate::util::format_count(total))
}

/// The account's own playlists that anyone can see, in Library order.
pub fn public_playlists(app: &App, user_id: &str) -> Vec<Playlist> {
    app.library
        .playlists
        .get()
        .map(|playlists| {
            playlists
                .iter()
                .filter(|playlist| playlist.owned_by(user_id) && playlist.public == Some(true))
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// The artists the account follows, as cards.
fn following(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let artists = app.library.artists.items.clone();
    if artists.is_empty() {
        return;
    }
    widgets::shelf(
        ui,
        &palette,
        "profile-following",
        &gettext(app.locale, "Artists you follow"),
        |ui| {
            for artist in &artists {
                let context_here =
                    app.playing_context_uri().as_deref() == Some(artist.uri.as_str());
                let playing_here = context_here && app.believed_playing();
                let card_art = app.art_px(widgets::CARD_ART);
                let card = widgets::card(
                    ui,
                    app,
                    pick_image(&artist.images, card_art),
                    &artist.name,
                    &gettext(app.locale, "Artist"),
                    widgets::CardCover::portrait(playing_here),
                );
                if card.play {
                    if context_here {
                        app.actions.push(Action::TogglePlay);
                    } else {
                        app.actions.push(Action::PlayContext {
                            uri: artist.uri.clone(),
                            offset_uri: None,
                            offset_index: None,
                        });
                    }
                }
                if card.clicked {
                    app.actions
                        .push(Action::Open(Page::Artist(artist.id.clone())));
                }
                fastframe_ui::Menu::new()
                    .id(ui.make_persistent_id(("profile-following-menu", &artist.uri)))
                    .show_context(&card.response, |ui| {
                        widgets::context_menu_items(ui, app, &artist.uri, &artist.name, None);
                    });
            }
        },
    );
}

fn initial(name: &str) -> String {
    name.chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string()
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follower_counts_keep_the_whole_number() {
        let english = crate::i18n::Locale::English;
        assert_eq!(follower_count(english, 1), "1 follower");
        assert_eq!(follower_count(english, 0), "0 followers");
    }

    #[test]
    fn initials_and_plans_read_well() {
        assert_eq!(initial("ada"), "A");
        assert_eq!(initial(""), "?");
        assert_eq!(capitalize("premium"), "Premium");
    }
}
