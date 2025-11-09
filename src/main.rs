use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::thread::sleep;
use user_idle::UserIdle;
use notify_rust::{Notification, Timeout};
use clap::Parser;
use signal_hook::consts::SIGUSR1;
use signal_hook::flag;

#[derive(Parser, Debug)]
#[command(name = "insightful-reminder")]
#[command(about = "A reminder app that notifies you after periods of inactivity", long_about = None)]
struct Args {
    /// Send a test notification and exit
    #[arg(short, long)]
    test: bool,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,
}

/// Sends a reminder notification
fn send_reminder(verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    if verbose {
        println!("[DEBUG] Sending notification...");
    }
    
    match Notification::new()
        .summary("Insightful Reminder")
        .body("Hey Chief, Have you clocked in?")
        .appname("Insightful Reminder")
        .icon("clock")
        .timeout(Timeout::Milliseconds(10000))
        .show()
    {
        Ok(_) => {
            println!("Notification sent successfully");
            Ok(())
        }
        Err(e) => {
            eprintln!("Notification error: {:?}", e);
            Err(Box::new(e))
        }
    }
}

fn main() {
    let args = Args::parse();

    // If --test flag is set, send notification and exit
    if args.test {
        println!("Sending test notification...");
        match send_reminder(args.verbose) {
            Ok(_) => {
                println!("Test notification sent successfully!");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("Failed to send test notification: {}", e);
                std::process::exit(1);
            }
        }
    }

    // Set up signal handler for manual notification trigger (SIGUSR1)
    let notify_flag = Arc::new(AtomicBool::new(false));
    flag::register(SIGUSR1, Arc::clone(&notify_flag))
        .expect("Error setting signal handler");

    // Configurable thresholds (in seconds)
    let long_inactivity_threshold: u64 = 1 * 60;  // 1 minute
    let active_reminder_threshold: u64 = 1 * 60;  // 1 minute
    let poll_interval = Duration::from_secs(30);    // Check every 30 seconds

    let mut in_long_inactivity = false;
    let mut resume_time: Option<Instant> = None;

    println!("Insightful Reminder running... Press Ctrl+C to quit.");
    println!("To manually trigger a notification, send SIGUSR1 signal:");
    println!("  kill -USR1 {}", std::process::id());

    loop {
        // Check if signal was received to manually trigger notification
        if notify_flag.swap(false, Ordering::Relaxed) {
            println!("\n[MANUAL TRIGGER] Sending notification via signal...");
            let _ = send_reminder(args.verbose);
        }

        let idle_duration = match UserIdle::get_time() {
            Ok(duration) => duration.as_seconds(),
            Err(e) => {
                eprintln!("Error getting idle time: {:?}", e);
                0
            }
        };

        if args.verbose {
            println!(
                "[DEBUG] Idle: {}s | In long inactivity: {} | Resume time: {:?}",
                idle_duration,
                in_long_inactivity,
                resume_time.map(|t| t.elapsed().as_secs())
            );
        }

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
                let _ = send_reminder(args.verbose);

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
