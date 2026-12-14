# Daily Work Tracker

[Open the user guide](docs/USER_GUIDE.md) for setup, banking workflows, developer tools, backups and troubleshooting.

An offline Rust desktop app for tracking Incident and Change tickets. By default it stores tickets, deployment checklists, and saved filters in `%LOCALAPPDATA%\DailyWorkTracker\work-tracker.json` on Windows. SQLite is unnecessary.

## Build for 64-bit Windows

Run these commands on Windows with the stable Rust MSVC toolchain and the Visual Studio C++ build tools installed. Cargo downloads the project dependencies on the build machine. The compiled app runs offline.

```powershell
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release --target x86_64-pc-windows-msvc
```

Launch `target\x86_64-pc-windows-msvc\release\daily-work-tracker.exe` as your regular Windows user. Company-managed PCs may require approval to run a newly built executable.

## Storage settings

The app uses JSON and requires no SQLite installation. Open **Storage settings** in the sidebar or the **Tools** menu on either desktop platform.

1. Use **Backup now** to make a separate tracker backup before changing locations.
2. Choose **Browse** and select a dedicated empty folder on an approved drive, for example `D:\DailyWorkTracker` on Windows. Check the path and select **Move data**.
3. After verification the app uses the new folder immediately and on restart. **Open folder** shows the active folder. **Refresh** updates the size of the tracker and comparison history and the available space on that drive.

The move copies the tracker, including knowledge notes, and comparison history. It checks that the files match and can be read before switching. Windows tracker encryption is preserved. Keep `location.id` beside `work-tracker.json` so the app can recognize the folder. If the drive is unavailable or replaced, reconnect the original drive and select **Retry** or restart the app. The original files remain at the old location and no longer receive edits.

The profile folder stays at `%LOCALAPPDATA%\DailyWorkTracker` on Windows or `~/.local/share/DailyWorkTracker` on macOS. It holds the location settings in `storage.json`, appearance settings and the credential vault. Older backups and recovery snapshots stay in place. The tracker JSON limit remains 16 MiB.

**Choose backup folder** sets the starting directory for manual backups and the parent of Windows' automatic `daily-backups` folder when daily backups are enabled. Use a dedicated backup destination. **Use data folder** follows the active data location again. Manual tracker backups exclude comparison history and the credential vault.

## Appearance and language

Use the top-right theme button to switch between light and dark. Choose **English** or **ខ្មែរ** beside it. The app remembers both settings in `appearance.json` in your profile folder. Use **Tools** for file actions and the credential vault.

Ticket lists show up to 25 rows per page. Use **Previous** and **Next** after filtering or sorting. CSV exports include every matching ticket.

The editor and Markdown preview use Rustybuzz and embedded Noto Sans Khmer under the [SIL Open Font License](assets/OFL.txt). The local epaint 0.33.3 patch in `vendor/epaint` shapes Khmer runs while preserving Unicode cursor positions. Status drafts and CSV headers use English.

## Workspace and search

On windows at least 900 points wide, use **Collapse sidebar** to switch to icons. The top icon expands it again. This preference is saved locally. Narrower windows use a view selector and **Tools** instead. Opening an editor temporarily hides the sidebar.

The unfiltered **Dashboard** shows up to two highlights per section when space permits. **Work overview** shows up to 25 per section at any size. Active tickets are ordered by overdue status, priority and due date. Upcoming deployments cover today through the next six days. Recent activity uses saved development log entries, deployment history and completion dates. Select a row to open its ticket.

Use **Search**, **Ctrl+K** on Windows or **Cmd+K** on macOS from the ticket workspace. Search looks across all current tickets, independent of table filters. Each word can match a different field, including notes, modules, deployment plans and recorded versions. Enter opens the first ticket on the current results page or a matching tool when there are no tickets. Escape closes search. The recycle bin is separate and vault contents are never searched.

In WAR Inspector, **Save summary** records the two source names, time and status counts locally in `comparison-history.json`. Global search includes the latest 100 saved summaries. The file is plain text, separate from ticket backups, and excludes full paths and archive contents. Earlier comparisons cannot be reconstructed automatically.

## Daily workflow

On Apple Silicon Macs, open `target/macos/Daily Work Tracker.app` in Finder. By default the macOS build stores its JSON in `~/.local/share/DailyWorkTracker/work-tracker.json`. To move tickets and saved filters between Windows and macOS, use **Back Up Data** on the source computer and **Restore Data** on the destination.

1. Create an Incident or Change using **New Ticket**. Open details by clicking the Ticket ID.
2. Use **Quick Update** to edit progress, flag, remark, or due date.
3. Use **Upcoming Deployments** to review the upcoming seven days. Edit the four readiness items in a Change ticket's detail form.
4. Click **Copy Status Update**, review the editable draft, and copy it to Teams or email.
5. Use **Saved Filters** to keep commonly used views. Use **Tools** to export matching rows as CSV or to back up and restore the complete JSON data.

On **Today**, select a count to show its tickets. The count covers all of Today, and the table and CSV also apply your column filters. Select **Show All Today** to clear the count selection while keeping column filters. Count selections reset when you change views or apply a saved filter.

Ticket details render descriptions and notes as Markdown. In **Edit**, use **Write** to change the source and **Preview** to see the draft before saving. Headings, lists, tables, and code blocks render locally. Web links open only when selected. Images are excluded from the offline preview.

Use **Expand** beside a note to edit it in a larger window. **Code Block** wraps the entire note in a Markdown fence so Preview displays it as monospaced code with its line breaks and indentation. Select **Done** to return to the ticket and **Save** to keep your edits.

A restore replaces tickets, saved filters and productivity data after confirmation. When a live file exists, the app saves a recovery copy in the data folder first.
The live JSON file and JSON backups have a 16 MiB limit. A save that would exceed the limit keeps the previous file intact.

## Productivity

Open **Productivity** from the sidebar or use **Tools** on smaller windows. Dashboard shortcuts show note and schedule counts, reminders due now, and either the current timer or minutes logged today.

- **Knowledge Base** stores Markdown notes with a category, tags and a favorite flag. Search matches words across the title, body, category and tags. **Code Block** wraps the whole body. Select a linked ticket ID to open its details. Save your note before quitting or restoring a backup.
- **Recurring Tasks** creates a regular ticket with an automatically assigned ID on each daily, weekly or monthly occurrence. The ticket is due that day. Monthly dates use the last day of short months and return to the original day when possible. Reopening creates only the latest missed occurrence per schedule. Resume skips earlier paused dates. Removing a schedule keeps existing tickets.
- **Reminders** shows incomplete tickets from the start of their due date and custom alerts at local time. Snooze for ten minutes or dismiss. Changing the due date allows a new alert. The app checks while running and on reopening. There are no background notifications.
- **Work Timer** runs against one ticket at a time. A running timer continues across restarts. Pause before closing to exclude time away. **Stop and log** records at least one minute, rounding up, on the stop date. Daily totals include work logs on current tickets. **Discard** clears the timer without logging.

Saved productivity data travels with the tracker JSON and shares its 16 MiB limit. Backups pause the timer in the saved copy while leaving the live timer alone. Keep secrets in the separate credential vault.

### Organizing the Knowledge Base

Choose **Folder** to show a branch and all its subfolders. The starter folders include **Functional**, **Coding › L3**, **Coding › TAFJ Componentization**, **Correction Steps**, and **Query Scripts**. All are editable. Older note categories are also available.

- Select **New folder** and choose **Top level** or a parent folder. The current folder is selected by default.
- Select a folder and choose **Rename or move** to edit its name or parent. Notes and subfolders move together. Remove only empty folders.
- New notes inherit the selected folder. To move just one note, choose **Edit**, change **Folder**, then save. **All notes** clears the folder filter. Search and Favorites still apply.
- Folders are saved in tracker backups. They organize notes inside the app and do not create directories on disk.

## Credential Vault

Open **Credential Vault** from the dashboard and create a master password of at least 15 characters. Add entries under **Environment**, **Username**, and **Password**. Use **Reveal** for a 15-second view or **Copy** to use a password in another app. Copy writes to the system clipboard, where clipboard history may retain it. The vault locks when you return to tickets, switch away from the app window, or leave it idle for two minutes by default. Windows users can adjust the idle timeout in **Security settings**.

The app encrypts all three fields in `credentials.vault` in the profile folder, even after you move tracker data. To back it up, lock the vault and copy that encrypted file to a safe location. To move it to a new installation, quit the app and place the file in the destination profile folder. You need the original master password to unlock it. The app has no password recovery. Ticket backup, restore, and CSV export operate on ticket data separately.

### Maintaining vault storage

Keep serialization and cryptography in `src/vault/mod.rs` and desktop interaction in `src/vault/screen.rs`. Preserve the v1 header and key derivation parameters when reading existing files. Write only authenticated ciphertext to persistent storage and publish changes to the UI after the atomic write succeeds. Keep credentials outside ticket JSON, CSV, reports, and logs. Verify changes with the vault round-trip, wrong-password, tamper, and export path checks.

## Developer Toolbox

Choose **Developer Toolbox** in the sidebar or **Tools** menu. You can also search for a utility by name with **Ctrl+K** on Windows or **Cmd+K** on macOS. Select a utility from the left list or the dropdown on narrow windows. The toolbox keeps separate drafts until you return to tickets. Choose **XML to JSON** beside **XML formatter** in the utility list. The **WAR Inspector** button opens the archive viewer.

- **SQL formatter** previews SQL with two or four spaces and optional uppercase keywords. It never connects to a database or runs SQL. Check dialect-specific constructs, especially PL/SQL, before copying the preview.
- **Log viewer** scans a local UTF-8 file in the background. Enter a search term and press Enter, or use **Search / Refresh**. Severity filters look for matching words anywhere in a line. Case sensitivity applies to your query. Pages contain 100 matches with original line numbers. Use **Last** for the most recent matching lines in an append-only log. Refresh after the file changes. Each scan accepts up to two million matches and 1 MiB per line. Preview and **Copy page** include up to 8 KiB of each line, with truncation marked.
- **JSON formatter** validates and formats or minifies JSON. **XML formatter** indents element-only XML and declines mixed content or preserved whitespace. **WSDL viewer** lists the local XML structure, including operations and attributes. It does not follow imports.
- **Text compare** displays removed and added lines with minus and plus signs. Large inputs use line-number alignment. **Regex tester** reports the first 1,000 matches using Rust regular expressions and UTF-8 byte offsets.
- **Base64** converts UTF-8 text. **Timestamp** accepts Unix seconds, milliseconds or RFC 3339 timestamps and displays UTC and local time. Blank input uses the current time. **UUID generator** creates a random version 4 identifier. **SHA-256** hashes text or streams a selected file.

Text conversions accept up to 128 KiB per input, with a 32 KiB SQL limit. The log viewer and file checksum tool read files separately. All tools run locally. Copying output puts it on the system clipboard.

## WAR Inspector

Open **WAR Inspector** from the sidebar or **Tools**. Choose a WAR, JAR, EAR, ZIP or folder as **Current**. Select **Inspect** to browse it alone, or choose **New** and select **Compare**. The app reads files locally without executing them or unpacking them to disk. **Back to Tickets** closes the inspector and discards results.

- Filter by a path fragment such as `.xsd` or `WEB-INF/lib`. Click a path to see its size, SHA-256 and text when available. **Differences only** hides identical entries. In the text view it hides unchanged lines.
- Paths are case-sensitive. Comparison uses exact uncompressed bytes, regardless of extension. Added and removed are relative to Current. ZIP timestamps and compression do not affect individual entries. A nested JAR can itself be modified even when every child is identical. Nested paths use `library.jar!/path`.
- Choose **Structure** for XSD, XML and WSDL. This view matches local element names and identifiers, then compares attributes and text. XSD hints flag changes such as required fields and tighter length limits. Check the original text for order and namespace changes. The inspector does not resolve imports, validate schemas or prove compatibility.
- **Export CSV** writes all entry paths, statuses, sizes and SHA-256 values to a new file, independent of the filter. It excludes file contents. **SHA-256** shows the checksums of the selected archives.

The inspector reads stored and Deflate entries. Limits per source are 512 MiB for the archive, 512 MiB expanded including nested containers, 100,000 entries and four nested archive levels. Scanning holds data in memory. Folder scans skip symbolic links. Unsupported, corrupt or duplicate entries stop the scan. Disable **Include nested archives** to compare containers as ordinary files.

UTF-8 previews cover files up to 1 MiB and display the first 20,001 lines. Large comparisons align by line number. **Copy text** copies the full previewable file to the system clipboard. Structural previews use the XML formatter limits of 128 KiB and 32 levels. Binary files, including compiled Java classes, show sizes and hashes.

## XML to JSON on Windows and macOS

Open **Developer Toolbox → XML to JSON** or search for **XML to JSON**. Paste an XML 1.0 document, select **Convert**, and use **Copy JSON** to copy the formatted result. Conversion runs offline. Switching utilities preserves your XML and JSON until you return to tickets.

**Readable** is the default. Child elements become named fields, repeated names become arrays, and plain leaves become strings. Empty leaves are `""`. Attributes and namespace declarations appear under `@attributes`, with leaf text under `#text` when attributes are present. Mixed text and child elements use an ordered `#content` array. Choose **Detailed** to see the original ordered representation, including indentation whitespace. Text and attribute values remain strings. Input is limited to 128 KiB and 32 nested elements. Document type declarations are unsupported.

## Rust project layout

- `src/main.rs` launches the desktop app.
- `src/domain/` owns tickets, document validation, deployment rules, filters and status reports. These modules run without egui or file access.
- `src/storage/` handles local files, backups, CSV export, comparison history, preferences and Windows data protection.
- `src/tools/` contains the utility catalog, converters, log indexing and archive comparison.
- `src/app/` coordinates screens and user actions. Toolbox screens live in `src/app/toolbox/`.
- `src/ui/` shares themes, translation and fonts across screens.
- `src/vault/` isolates encrypted credentials and the vault screen.

Run `cargo test --locked` to exercise domain rules, storage, developer tools and headless UI interactions.

## Windows smoke test

- Create both ticket types, edit the details, and confirm they persist after restarting. Try a duplicate ID and a due date earlier than the start date.
- Check each column filter, apply a saved filter after relaunch, and verify Today and Upcoming Deployments include the right dates.
- Finish a Change's checklist and confirm it appears Ready. Copy an edited status draft and paste it into a text editor.
- Open a multiline CSV export in Excel. Back up the JSON, edit a ticket, restore the backup, and confirm the previous ticket and saved filters return.
- At 100% and 125% Windows scaling on a 1366 × 768 display, verify that the table and editor controls stay reachable. Navigate with Tab and Shift+Tab, check focus visibility, and verify custom control labels with Narrator.
