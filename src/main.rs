use std::time::{Duration, Instant};
use std::thread::sleep;
use user_idle::UserIdle;
use notify_rust::{Notification, Timeout};

fn main() {
    // Configurable thresholds (in seconds)
    let long_inactivity_threshold: u64 = 1 * 60;  // 1 minute
    let active_reminder_threshold: u64 = 1 * 60;  // 1 minute
    let poll_interval = Duration::from_secs(30);    // Check every 30 seconds

    let mut in_long_inactivity = false;
    let mut resume_time: Option<Instant> = None;

    println!("Insightful Reminder running... Press Ctrl+C to quit.");

    loop {
        let idle_duration = match UserIdle::get_time() {
            Ok(duration) => duration.as_seconds(),
            Err(e) => {
                eprintln!("Error getting idle time: {:?}", e);
                0
            }
        };

        if idle_duration > long_inactivity_threshold {
            // Entered long inactivity
            if !in_long_inactivity {
                println!("Detected long inactivity.");
                in_long_inactivity = true;
                resume_time = None;
            }
        } else if in_long_inactivity {
            // Resumed from long inactivity
            println!("Activity resumed.");
            in_long_inactivity = false;
            resume_time = Some(Instant::now());
        } else if let Some(start) = resume_time {
            // Monitoring active period
            let active_duration = start.elapsed().as_secs();
            if active_duration > active_reminder_threshold && idle_duration < 60 {
                // Still active after threshold → remind
                println!("Sending reminder after {} seconds active.", active_duration);
                match Notification::new()
                    .summary("Insightful Reminder")
                    .body("Hey Chief, Have you clocked in?")
                    .appname("Insightful Reminder")
                    .icon("clock")
                    .timeout(Timeout::Milliseconds(10000))
                    .show()
                {
                    Ok(_) => println!("Notification sent successfully"),
                    Err(e) => eprintln!("Notification error: {:?}", e),
                }

                // Reset to avoid spamming
                resume_time = None;
            } else if idle_duration > 60 {
                // Went inactive again during monitoring → reset
                println!("Activity paused during monitoring.");
                resume_time = None;
            }
        }

        sleep(poll_interval);
    }
}
