# Insightful Reminder

A cross-platform background app that monitors your activity and reminds you to clock in after long breaks.

## How It Works

1. **Monitors idle time** using native OS APIs (keyboard/mouse activity)
2. **Detects long inactivity** (default: 30 minutes)
3. **Tracks resumed activity** when you return
4. **Sends notification** if you've been active for 10+ minutes without another break

## Build & Run

```bash
cargo build --release
./target/release/insightful-reminder
```

For testing with shorter thresholds, edit `src/main.rs`:
```rust
let long_inactivity_threshold: u64 = 2 * 60;  // 2 minutes for testing
let active_reminder_threshold: u64 = 1 * 60;  // 1 minute for testing
```

## Running at Startup (macOS)

Create `~/Library/LaunchAgents/com.insightful.reminder.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.insightful.reminder</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Users/YOUR_USERNAME/Documents/OSS/insightful-reminder/target/release/insightful-reminder</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/insightful-reminder.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/insightful-reminder.err</string>
</dict>
</plist>
```

Then:
```bash
launchctl load ~/Library/LaunchAgents/com.insightful.reminder.plist
```

## Customization

Edit thresholds in `src/main.rs`:
- `long_inactivity_threshold`: Idle time before considering it a "break" (default 30 min)
- `active_reminder_threshold`: Active time before reminder (default 10 min)
- `poll_interval`: Check frequency (default 30 sec)

## Dependencies

- `user-idle`: Native idle time detection (Mac/Windows/Linux)
- `notify-rust`: Cross-platform desktop notifications
