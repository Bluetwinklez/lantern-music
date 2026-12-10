//! The sleep timer: pause playback after a while, or when the song ends.
//!
//! It pauses whatever Lantern Music is playing or controlling, on this computer
//! or on another device, the way the pause button would. The timer lives only
//! as long as the app: it is not saved.

use std::time::{Duration, Instant};

use crate::i18n::{Locale, gettext, ngettext};

/// The lengths the menu offers, in minutes.
pub const MINUTES: [u32; 7] = [5, 10, 15, 30, 45, 60, 90];

/// What the menu asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Pause after this many minutes.
    Minutes(u32),
    /// Pause when the current song ends.
    EndOfSong,
}

/// A running timer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SleepTimer {
    At(Instant),
    /// The song playing when the timer was set, by URI.
    EndOfSong(String),
}

impl SleepTimer {
    /// The timer `choice` starts at `now`; the end of the song needs one.
    pub fn start(choice: Choice, now: Instant, song: Option<String>) -> Option<Self> {
        match choice {
            Choice::Minutes(minutes) => {
                Some(Self::At(now + Duration::from_secs(u64::from(minutes) * 60)))
            }
            Choice::EndOfSong => song.map(Self::EndOfSong),
        }
    }

    /// Whether it is time to pause: the time has come, or another song (or
    /// none) has taken the timer's song's place.
    pub fn due(&self, now: Instant, song: Option<&str>) -> bool {
        match self {
            Self::At(deadline) => now >= *deadline,
            Self::EndOfSong(uri) => song != Some(uri.as_str()),
        }
    }

    /// How long until it pauses, when that is a time.
    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        match self {
            Self::At(deadline) => Some(deadline.saturating_duration_since(now)),
            Self::EndOfSong(_) => None,
        }
    }

    /// When to look again: at the deadline, or each second for the song.
    pub fn next_check(&self, now: Instant) -> Duration {
        self.remaining(now)
            .unwrap_or(Duration::from_secs(1))
            .min(Duration::from_secs(1))
    }

    /// What the button's tooltip says while it runs.
    pub fn status(&self, locale: Locale, now: Instant) -> String {
        match self.remaining(now) {
            Some(left) => {
                // Rounded up, so the last minute reads "1 minute".
                let minutes = left.as_secs().div_ceil(60).max(1);
                // Translators: The sleep timer's button while it runs. {time} is how long is left, such as "25 minutes".
                gettext(locale, "Sleep timer: pausing in {time}")
                    .replace("{time}", &minutes_label(locale, minutes))
            }
            None => gettext(locale, "Sleep timer: pausing at the end of this song").into(),
        }
    }
}

/// "{count} minutes", in the locale's plural form.
pub fn minutes_label(locale: Locale, minutes: u64) -> String {
    ngettext(
        locale,
        // Translators: A sleep timer length. Keep {count} exactly as written.
        "{count} minute",
        "{count} minutes",
        u32::try_from(minutes).unwrap_or(u32::MAX),
    )
    .replace("{count}", &minutes.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timed_one_pauses_at_its_deadline() {
        let now = Instant::now();
        let timer = SleepTimer::start(Choice::Minutes(15), now, None).unwrap();
        assert!(!timer.due(now, Some("spotify:track:a")));
        assert!(!timer.due(now + Duration::from_secs(14 * 60 + 59), None));
        assert!(timer.due(now + Duration::from_secs(15 * 60), Some("spotify:track:a")));
        assert_eq!(
            timer.remaining(now + Duration::from_secs(60)),
            Some(Duration::from_secs(14 * 60))
        );
        assert_eq!(timer.next_check(now), Duration::from_secs(1));
    }

    #[test]
    fn the_end_of_the_song_is_when_another_takes_its_place() {
        let now = Instant::now();
        let song = "spotify:track:a".to_string();
        let timer = SleepTimer::start(Choice::EndOfSong, now, Some(song.clone())).unwrap();
        assert!(!timer.due(now + Duration::from_secs(3600), Some(&song)));
        assert!(timer.due(now, Some("spotify:track:b")));
        assert!(timer.due(now, None));
        assert_eq!(timer.remaining(now), None);
    }

    #[test]
    fn the_end_of_the_song_needs_a_song() {
        assert_eq!(
            SleepTimer::start(Choice::EndOfSong, Instant::now(), None),
            None
        );
    }

    #[test]
    fn the_status_counts_whole_minutes_up() {
        let now = Instant::now();
        let timer = SleepTimer::start(Choice::Minutes(30), now, None).unwrap();
        assert_eq!(
            timer.status(Locale::English, now + Duration::from_secs(1)),
            "Sleep timer: pausing in 30 minutes"
        );
        assert_eq!(
            timer.status(Locale::English, now + Duration::from_secs(29 * 60 + 30)),
            "Sleep timer: pausing in 1 minute"
        );
        assert_eq!(minutes_label(Locale::English, 90), "90 minutes");
    }
}
