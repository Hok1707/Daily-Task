# Daily Work Tracker

An offline Rust desktop app for tracking Incident and Change tickets. It stores tickets, deployment checklists, and saved filters in `%LOCALAPPDATA%\DailyWorkTracker\work-tracker.json` on Windows. SQLite is unnecessary.

## Build for 64-bit Windows

Run these commands on Windows with the stable Rust MSVC toolchain and the Visual Studio C++ build tools installed. Cargo downloads the project dependencies on the build machine. The compiled app runs offline.

```powershell
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release --target x86_64-pc-windows-msvc
```

Launch `target\x86_64-pc-windows-msvc\release\daily-work-tracker.exe` as your regular Windows user. Company-managed PCs may require approval to run a newly built executable.

## Daily workflow

On Apple Silicon Macs, open `target/macos/Daily Work Tracker.app` in Finder. The macOS build stores its JSON in `~/.local/share/DailyWorkTracker/work-tracker.json`. To move tickets and saved filters between Windows and macOS, use **Back Up Data** on the source computer and **Restore Data** on the destination.

1. Create an Incident or Change using **New Ticket**. Open details by clicking the Ticket ID.
2. Use **Quick Update** to edit progress, flag, remark, or due date.
3. Use **Upcoming Deployments** to review the upcoming seven days. Edit the four readiness items in a Change ticket's detail form.
4. Click **Copy Status Update**, review the editable draft, and copy it to Teams or email.
5. Use **Saved Filters** to keep commonly used views. Use **Files** to export matching rows as CSV or to back up and restore the complete JSON data.

On **Today**, select a count to show its tickets. The count covers all of Today, and the table and CSV also apply your column filters. Select **Show All Today** to clear the count selection while keeping column filters. Count selections reset when you change views or apply a saved filter.

Ticket details render descriptions and notes as Markdown. In **Edit**, use **Write** to change the source and **Preview** to see the draft before saving. Headings, lists, tables, and code blocks render locally. Web links open only when selected. Images are excluded from the offline preview.

Use **Expand** beside a note to edit it in a larger window. **Code Block** wraps the entire note in a Markdown fence so Preview displays it as monospaced code with its line breaks and indentation. Select **Done** to return to the ticket and **Save** to keep your edits.

A restore replaces tickets and saved filters after confirmation. When a live file exists, the app saves a recovery copy in the data folder first.
The live JSON file and JSON backups have a 16 MiB limit. A save that would exceed the limit keeps the previous file intact.

## Credential Vault

Open **Credential Vault** from the dashboard and create a master password of at least 15 characters. Add entries under **Environment**, **Username**, and **Password**. Use **Reveal** for a 15-second view or **Copy** to use a password in another app. Copy writes to the system clipboard, where clipboard history may retain it. The vault locks when you return to tickets, switch away from the app window, or leave it idle for two minutes.

The app encrypts all three fields in `credentials.vault` beside the ticket JSON. To back it up, lock the vault and copy that encrypted file to a safe location. To move it to a new installation, quit the app and place the file in the destination data folder. You need the original master password to unlock it. The app has no password recovery. Ticket backup, restore, and CSV export operate on ticket data separately.

### Maintaining vault storage

Keep serialization and cryptography in `src/vault/mod.rs` and desktop interaction in `src/vault/screen.rs`. Preserve the v1 header and key derivation parameters when reading existing files. Write only authenticated ciphertext to persistent storage and publish changes to the UI after the atomic write succeeds. Keep credentials outside ticket JSON, CSV, reports, and logs. Verify changes with the vault round-trip, wrong-password, tamper, and export path checks.

## Windows smoke test

- Create both ticket types, edit the details, and confirm they persist after restarting. Try a duplicate ID and a due date earlier than the start date.
- Check each column filter, apply a saved filter after relaunch, and verify Today and Upcoming Deployments include the right dates.
- Finish a Change's checklist and confirm it appears Ready. Copy an edited status draft and paste it into a text editor.
- Open a multiline CSV export in Excel. Back up the JSON, edit a ticket, restore the backup, and confirm the previous ticket and saved filters return.
- At 100% and 125% Windows scaling on a 1366 × 768 display, verify that the table and editor controls stay reachable. Navigate with Tab and Shift+Tab, check focus visibility, and verify custom control labels with Narrator.
