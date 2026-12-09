//! Eye break reminder implementing the 20-20-20 rule.

use std::{
    env,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use notify_rust::Notification;

/// Look away every 20 minutes.
const REMINDER_INTERVAL: Duration = Duration::from_secs(20 * 60);

/// Keep looking at something at least 20 feet away for 20 seconds.
const BREAK_DURATION: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug)]
enum NotificationKind {
    Break,
    BreakCompleted,
}

impl NotificationKind {
    fn appname(self) -> &'static str {
        match self {
            Self::Break => "Eye break",
            Self::BreakCompleted => "Eye break completed",
        }
    }

    fn summary(self) -> &'static str {
        match self {
            Self::Break => "Time to take a break!",
            Self::BreakCompleted => "You may continue now!",
        }
    }

    fn body(self) -> &'static str {
        match self {
            Self::Break => "Look away at least 20 feet for 20 seconds :D",
            Self::BreakCompleted => "20 seconds is up! Continue what you were doing :D",
        }
    }

    fn image_file(self) -> &'static str {
        match self {
            Self::Break => "take_break.gif",
            Self::BreakCompleted => "break_done.gif",
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return;
    }

    check_assets();

    if args.iter().any(|arg| arg == "--test") {
        send_notification(NotificationKind::Break);
        send_notification(NotificationKind::BreakCompleted);
        return;
    }

    run_forever();
}

fn print_help() {
    println!(
        "Eye break reminder (20-20-20)\n\
         \n\
         USAGE:\n    eye_break [--test]\n\
         \n\
         OPTIONS:\n\
         \x20   --test    Send both notifications now instead of scheduling reminders\n\
         \x20   --help    Show this help\n\
         \n\
         With no options, reminders are sent every 20 minutes."
    );
}

fn project_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn asset_path(file_name: &str) -> String {
    project_dir()
        .join("assets")
        .join(file_name)
        .to_string_lossy()
        .into_owned()
}

fn check_assets() {
    for kind in [NotificationKind::Break, NotificationKind::BreakCompleted] {
        let image_path = asset_path(kind.image_file());
        if !Path::new(&image_path).is_file() {
            eprintln!("warning: notification image not found: {image_path}");
        }
    }
}

/// Send one fresh notification. `id(0)` sends `replaces_id=0`, asking the
/// notification server to create a new notification instead of replacing an old one.
fn send_notification(kind: NotificationKind) -> Option<u32> {
    let image_path = asset_path(kind.image_file());

    let mut notification = Notification::new();
    notification
        .appname(kind.appname())
        .summary(kind.summary())
        .body(kind.body())
        .icon(&image_path)
        .image_path(&image_path)
        .sound_name("message-new-instant")
        .id(0); // replaces_id=0: create a unique notification; never overwrite another.

    match notification.show() {
        Ok(handle) => {
            let id = handle.id();
            println!("sent {kind:?} notification (server id {id})");
            Some(id)
        }
        Err(error) => {
            // Keep the timer alive if the notification service is temporarily unavailable.
            eprintln!("failed to send {kind:?} notification: {error}");
            None
        }
    }
}

fn sleep_until(target: Instant) {
    let now = Instant::now();
    if target > now {
        thread::sleep(target - now);
    }
}

fn run_forever() -> ! {
    let mut next_reminder = Instant::now() + REMINDER_INTERVAL;

    println!(
        "Eye break reminder running: every {} minutes, {}-second break.",
        REMINDER_INTERVAL.as_secs() / 60,
        BREAK_DURATION.as_secs()
    );

    loop {
        sleep_until(next_reminder);

        let break_started = Instant::now();
        println!("Sending eye break reminder.");
        send_notification(NotificationKind::Break);

        sleep_until(break_started + BREAK_DURATION);
        send_notification(NotificationKind::BreakCompleted);

        next_reminder += REMINDER_INTERVAL;

        // If notification delivery or system sleep made us late, skip missed
        // reminders rather than sending a burst of overdue notifications.
        let now = Instant::now();
        while next_reminder <= now {
            next_reminder += REMINDER_INTERVAL;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_matches_20_20_20() {
        assert_eq!(REMINDER_INTERVAL, Duration::from_secs(20 * 60));
        assert_eq!(BREAK_DURATION, Duration::from_secs(20));
    }

    #[test]
    fn break_notification_matches_requested_content() {
        let kind = NotificationKind::Break;
        assert_eq!(kind.appname(), "Eye break");
        assert_eq!(kind.summary(), "Time to take a break!");
        assert_eq!(kind.body(), "Look away at least 20 feet for 20 seconds :D");
        assert_eq!(kind.image_file(), "take_break.gif");
    }

    #[test]
    fn completed_notification_matches_requested_content() {
        let kind = NotificationKind::BreakCompleted;
        assert_eq!(kind.appname(), "Eye break completed");
        assert_eq!(kind.summary(), "You may continue now!");
        assert_eq!(
            kind.body(),
            "20 seconds is up! Continue what you were doing :D"
        );
        assert_eq!(kind.image_file(), "break_done.gif");
    }

    #[test]
    fn notifications_have_distinct_identity_and_artwork() {
        let break_kind = NotificationKind::Break;
        let completed_kind = NotificationKind::BreakCompleted;

        assert_ne!(break_kind.appname(), completed_kind.appname());
        assert_ne!(break_kind.summary(), completed_kind.summary());
        assert_ne!(break_kind.body(), completed_kind.body());
        assert_ne!(break_kind.image_file(), completed_kind.image_file());
    }

    #[test]
    fn requested_assets_exist() {
        for kind in [NotificationKind::Break, NotificationKind::BreakCompleted] {
            let path = asset_path(kind.image_file());
            assert!(Path::new(&path).is_file(), "missing asset: {path}");
        }
    }

    #[test]
    fn sleep_until_returns_immediately_for_elapsed_targets() {
        let started = Instant::now();
        sleep_until(started);
        assert!(started.elapsed() < Duration::from_millis(100));
    }
}
