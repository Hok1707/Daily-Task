# Daily Work Tracker user guide

**Windows x64 and Apple Silicon macOS · Phase 6.1**

Use this guide to track incidents and changes, keep technical notes, compare release packages and manage local data. The app works offline and uses JSON. You do not need to install SQLite, Java or Rust to run the packaged app.

## Find a task

| I want to… | Go to |
|---|---|
| Launch the app or switch languages | [First launch](#first-launch) |
| Use Drive D or choose a backup folder | [Storage settings](#storage-settings) |
| Protect my work or recover a backup | [Backup and restore](#backup-and-restore) |
| Create, update or recover a ticket | [Tickets](#tickets) |
| Find work, save filters or export CSV | [Dashboard and search](#dashboard-and-search) |
| Review a release or prepare a report | [Deployments and reporting](#deployments-and-reporting) |
| Organize L3, TAFJ and functional notes | [Knowledge Base](#knowledge-base) |
| Schedule work, set alerts or log time | [Recurring tasks, reminders and time](#recurring-tasks-reminders-and-time) |
| Check a WAR, folder or XSD change | [WAR Inspector](#war-inspector) |
| Format SQL, read logs or convert XML | [Developer Toolbox](#developer-toolbox) |
| Store credentials separately | [Credential Vault](#credential-vault) |
| Resolve a problem or check limits | [Troubleshooting](#troubleshooting) |

## First launch

| Platform | Start the app | Search shortcut |
|---|---|---|
| Windows x64 | Extract `Daily-Work-Tracker-Windows-x64.zip` into an approved folder. Run `daily-work-tracker.exe` from the extracted folder. | **Ctrl+K** |
| Apple Silicon Mac | Open `Daily Work Tracker.app` in Finder. In the project, it is in `target/macos/`. | **Cmd+K** |

If your company blocks the executable, request approval from IT. Use approved locations for work files and backups. The examples below use fictional identifiers. Keep customer information, production credentials and unredacted banking records out of examples, exports and notes.

1. Use **Light** or **Dark** at the top right. Choose **English** or **ខ្មែរ**. The app remembers these choices. This guide uses English button names.
2. Use the sidebar to change screens. **Collapse sidebar** switches to icons. The top icon expands it again. On smaller windows, use the view selector and **Tools**. The menu can also appear as **Files**.
3. Open **Storage settings** to check where your data will go. See [Storage settings](#storage-settings) before moving it.
4. Select **New Ticket**. Enter `CHG-DEMO-01` and `Review the payment schema`, choose **Change**, then **Save**.
5. Open **Work Timer**, select that ticket and choose **Start timer**. After the review, choose **Stop and log**. Check **Logged today**.
6. Open **Knowledge Base**, choose **Coding › TAFJ Componentization**, select **New note**, link the ticket and save a short finding. Open the linked ID to return to the ticket.

### Platform differences

Both builds include tickets, saved filters, productivity tools, WAR Inspector, Developer Toolbox, storage settings and the vault.

| Task | Windows | macOS |
|---|---|---|
| Enter a module | Select from the list. Maintain it in **Module settings**. | Type the module name. |
| Record work | **Development Log**, manual minutes and **Work Timer** | **Remark** and **Work Timer** |
| Review deployments | Upcoming list, checklist and **Deployment Center** | Upcoming list and checklist |
| Report on work | Status draft, CSV, **Daily log report** and **Analytics** | Status draft and CSV |
| Recover edits | Ticket draft recovery and **Move to recycle bin** | Save before leaving the editor. Existing recycled tickets can be restored. |
| Protect tracker data | Optional Windows encryption and automatic daily backups | Manual tracker backups |
| Protect credentials | Encrypted vault with adjustable idle timeout | Encrypted vault with a two-minute idle timeout |

## Storage settings

**Moving the executable does not move your data.** Open **Storage settings** from the sidebar or **Tools**. Check **Data location**, **Tracker and history** and **Available space**. **Refresh** updates the readings. **Open folder** opens the active data directory.

### Move working data to Drive D

1. Save open edits. Select **Backup now** and save a separate copy in an approved location.
2. Create an empty folder such as `D:\DailyWorkTracker`. On macOS, choose an empty folder on an approved volume.
3. Select **Browse**, choose the empty folder and check the displayed destination.
4. Select **Move data**. Wait for **Verified. New saves use the selected folder.**
5. Select **Open folder**. Check a known ticket and note, restart the app and confirm that **Data location** still shows the new folder.

The app copies the tracker and saved comparison history, verifies the copies, then switches locations. The originals stay where they were and stop receiving updates. Earlier backups stay in place. A move preserves existing Windows tracker encryption.

Keep `location.id` and `writer.lock` with the moved data. If the drive is missing or a different volume takes its drive letter, reconnect the original drive and select **Retry** or restart. Avoid creating a replacement tracker at that path.

### What lives where

The default profile is `%LOCALAPPDATA%\DailyWorkTracker` on Windows and `~/.local/share/DailyWorkTracker` on macOS. Initially, the profile is also the data folder. On a Mac, use **Finder → Go → Go to Folder** to enter the path.

| File | Location after moving | Contents |
|---|---|---|
| `work-tracker.json` | Active data folder | Tickets, logs, saved filters, recycled tickets, knowledge folders and notes, schedules, reminders and timer |
| `comparison-history.json` | Active data folder, if used | Saved WAR comparison summaries in plain text |
| `storage.json` and `appearance.json` | Profile | Location choices, display preferences and applicable Windows settings |
| `credentials.vault` | Profile, if created | Separately encrypted vault |

The **16 MiB** limit applies to the tracker JSON as a whole. Choosing a larger drive gives you more disk space but leaves this limit unchanged. Knowledge Base folders are logical categories. File attachments and screenshot storage are unavailable in this release.

## Backup and restore

### Make a backup

1. Open **Storage settings → Choose backup folder**. Pick a dedicated, approved destination. **Use data folder** resets the destination to follow the active data folder.
2. Select **Backup now**, or use **Tools → Back Up Data**. Check the location in the save dialog and give the file a dated name, such as `tracker-2026-12-14.json`.
3. Confirm that the file exists. Keep a separate approved copy on another device if your policy permits. Two partitions of the same disk can fail together.

A tracker backup includes saved productivity data. It excludes unsaved ticket drafts, vault contents, settings and comparison history. A running timer is paused in the backup copy and continues running in the live app. Back up the [vault](#credential-vault) separately. If you need comparison summaries, close the app and copy `comparison-history.json` separately.

### Windows security settings

Open **Tools → Security settings**.

- Enable **Automatic daily backups** and set **Daily backups to keep** from 1 to 90. The app performs checks while running and stores dated files under `daily-backups` in the chosen backup location. Older managed copies rotate out.
- To protect the tracker with your Windows profile, select **Encrypt ticket storage with Windows**, then **Enable encryption**. This applies to the live tracker and future tracker backups. Earlier copies, CSV exports and comparison history retain their existing formats.
- Encrypted tracker backups require the same Windows user profile. **Save as plain JSON** changes the protection of the live tracker. Follow your organization's policy before changing this setting or transferring data. A Mac cannot directly restore a Windows-encrypted backup.

### Restore or transfer tracker data

> **Restore replaces the current tracker.** It does not merge tickets or notes. Save unfinished work and back up the destination first.

1. On the destination computer, open **Tools → Restore Data** and choose the tracker backup.
2. Review the filename and replacement warning. Cancel if you need to preserve an unsaved note.
3. Confirm **Restore data**. When a live file exists, the app saves a `recovery-*.json` copy in the active data folder before replacement.
4. Check a known ticket, saved view, knowledge note and timer. Resume a restored timer only when you return to that work.

## Tickets

### Create an Incident or Change

1. Select **New Ticket**. Enter a unique **Ticket ID** and a **Description**. Leading and trailing spaces and differences in letter case do not distinguish duplicate IDs.
2. Choose **Ticket Type**, **Module** and **Start Date**. Use **Set** to add optional dates or **Clear** to remove them. **Due Date** must be on or after the start date.
3. Set **Priority** and **Status**. Use **Blocked** or **Waiting** when work depends on someone else. **Completed** sets progress to 100% and clears the flag.
4. Complete the fields for your ticket type, review **Preview** and select **Save**.

| Type | Example | Record |
|---|---|---|
| Incident | `INC-DEMO-01` · Payment enquiry returns no rows | **Root Cause**, **Resolution Note** and relevant business flow |
| Change | `CHG-DEMO-01` · Review a payment XSD | **Solution Design**, **Package**, **Unit Testing** and **Deployment Checklist** |

Review the warning before changing a populated ticket's type. Copy any type-specific information you need to retain first.

### Update and recover work

- Select a ticket ID to view its details. Choose **Edit** for a full update. Use **Quick Update** for due date, progress, priority, status and a work note.
- Use **Write** for Markdown source and **Preview** to review it. **Expand** opens a larger note editor. **Code Block** wraps the whole field. **Done** returns to the form. Select **Save** to persist the ticket.
- On Windows, add a **Development Log** entry with a category, minutes and a note. Open **Saved entries** to edit or delete entries. Save the ticket to keep those changes. Review a recovered draft before saving it.
- On Windows, **Module settings** lets you add, rename or delete modules. A rename updates existing references. Reassign tickets before deleting an in-use module.
- To recycle a ticket on Windows, open its details in view mode and choose **Move to recycle bin**. Stop its timer first. To recover it, open **Tools → Recycle bin**, find the ticket and choose **Restore ticket**. Resolve any conflicting active ID first.

## Dashboard and search

| View | What it shows |
|---|---|
| **Dashboard / Today** | Active tickets that have started, plus tickets due or scheduled for deployment today |
| **All Tickets** | Current tickets, including completed and future work |
| **Deployments / Upcoming Deployments** | Today and the next six days |
| **Work overview** | Up to 25 items per section, including priorities, upcoming deployments and recent activity |

Select a dashboard count to narrow the list. **Show All Today** clears the selected count while keeping column filters. Use **Clear Filters** to clear those filters. Select a row in **Work overview** to open its ticket.

### Find a ticket or utility

From the ticket workspace, select **Search** or press **Ctrl+K** on Windows or **Cmd+K** on macOS. Try `Payment UAT`. Words can match separate ticket fields. Global search ignores the current table filters and also finds utilities and saved comparison summaries. Press **Enter** to open the first matching ticket on the page or a matching tool when there are no tickets. **Esc** closes search.

Use **Knowledge Base → Search** for standalone articles and **Recycle bin** for recycled tickets. Vault contents stay outside search.

### Save a view or export a list

1. Open **Filters**. Set a module, ticket type, date range, progress range or other column criteria. Choose a sort column and direction.
2. Open **Saved Filters**, enter a unique name such as `Payment changes`, then choose **Save Current View**.
3. Use **Apply** to reopen it. Use **Replace with Current View**, **Rename to Entered Name** or **Delete** to maintain saved views.
4. Select **Tools → Export CSV**. The file includes every matching row, even when the table spans several 25-row pages. Review the filters and selected dashboard count before sharing it.

## Deployments and reporting

For a Change, enter **Deployment Date** and update **Package ready**, **Unit tests passed**, **Deployment approved** and **Rollback steps documented**. Choose **Pending**, **Done** or **Not applicable** for each. **Ready** means no checklist item remains pending.

**On Windows**, expand **Deployment plan** in the ticket editor. Enter the environment, package version, SQL script and rollback instructions. Set a deployment date before using **Record deployment** or **Record rollback**. Record post-deployment checks, review **Deployment history** and save. These controls record events. They do not execute SQL or deploy a package.

Open **Deployment Center** on Windows to browse months, filter by environment or readiness and select a day. **Show full month** clears the day selection. **Today** returns to the current date.

| Output | How to use it |
|---|---|
| Status update | From Today or Deployments, choose **Status Update** or **Copy Status Update**. Review active work, blocked or waiting tickets and upcoming deployments. Edit the draft and select **Copy**. Table filters do not restrict this report. |
| Daily log report · Windows | Select **Tools → Daily log report**, choose a date, review the draft and select **Copy** or **Export Markdown**. Changing the date rebuilds the draft. |
| Analytics · Windows | Open **Analytics** to review open tickets, recorded completions, workload by module, time by ticket, deployments and overdue trends. |

Status drafts and CSV headers use English. Review copied text and exports for sensitive details before sharing.

## Knowledge Base

Open **Knowledge Base** from the sidebar, dashboard or **Tools**. Use it for reusable technical knowledge. Keep the history of a specific incident in its ticket and link the note to that ticket.

### Choose or edit a folder

| Example folder | What to keep there |
|---|---|
| **Functional › Payment** | Business flows, expected results and validation rules |
| **Coding › L3 › Routines** | Routine purpose, inputs, outputs and sanitized snippets |
| **Coding › TAFJ Componentization › Java Hooks** | Class and hook notes, dependencies and test scenarios |
| **Coding › XML / XSD / WSDL** | Interface contracts and schema review notes |
| **Correction Steps › Reconciliation** | Approved procedure references, prerequisites and checks |
| **Query Scripts › Oracle SQL** | Reviewed query examples and expected output |
| **Error & Solution**, **COB & Batch**, **Deployment Guides** | Troubleshooting notes, batch observations and release checklists |

Other starter folders include **Technical Architecture**, **Business Rules**, **SOP & Documentation** and **Personal Notes**. All starter folders are editable. Existing free-text categories also appear in the folder picker.

1. Select **Folder** to show notes in that folder and its descendants. **All notes** clears the folder selection. Search terms and the **Favorites** filter stay active.
2. Select **New folder**. Enter a name, choose **Top level** or a parent and select **Save**. For example, under **Coding › L3**, create **Reusable examples**.
3. To reorganize a branch, select the folder and choose **Rename or move**. Update the name or parent, then save. Its notes and subfolders move together.
4. To move one note, select **Edit**, change **Folder** and save. Choose **Uncategorized** to remove its folder assignment.
5. To delete a folder, first move its notes and subfolders. Select **Remove folder** and confirm. Folder changes do not move files on disk.

Names must be distinct within the same parent, ignoring letter case. The character `›` separates folder levels. A slash may appear in a name.

### Write and retrieve an article

1. Select the destination folder and choose **New note**. The new note inherits that folder.
2. Enter a title and tags, optionally select a ticket and mark **Favorite**. Paste Markdown into **Write** and inspect **Preview**.
3. Select **Save**, then expand the note title to read it. Select its linked ticket ID to open the ticket.
4. Find the article using words from its title, folder path, tags or body. For example, try `TAFJ validation`. Each word may match a different field.
5. Use **Edit** to update the note or **Remove** to delete it after confirmation. The ticket recycle bin does not restore deleted notes.

**Example article to paste into a note**

````markdown
## Payment schema review

- Module — Payment
- Environment — UAT
- Related change — CHG-DEMO-01
- Component — TAFJ validation hook

### What changed
The reference field became required in the candidate XSD.

### Example input
```xml
<Payment><Reference>DEMO-001</Reference></Payment>
```

### Checks
- Compare the old and new XSD in WAR Inspector.
- Record the expected result with and without Reference.
- Link the approved test evidence and rollback procedure.
````

Use a Markdown fence around a single excerpt as shown above. **Code Block** wraps the entire body. Save before quitting or restoring data.

## Recurring tasks, reminders and time

### Schedule a recurring task

1. Open **Recurring Tasks**. Enter a task such as `Review weekly batch exceptions`.
2. Choose **First date** and **Daily**, **Weekly** or **Monthly**. Select **Add schedule**.
3. Check **Last created** and look for an automatically numbered `AUTO-` ticket in **All Tickets**. Each occurrence creates a separate ticket due on its scheduled day.
4. Use **Pause** and **Resume** to skip planned breaks. **Remove** stops the schedule and keeps its existing tickets.

A monthly task starting January 31 falls on February 28 in a non-leap year and returns to March 31. If the app was closed for several occurrences, it creates only the latest missed ticket per schedule. Earlier dates deliberately skipped while paused stay skipped.

### Set or dismiss a reminder

- **Automatic alerts** appear for incomplete tickets from the start of their due date. Choose **Review** on the banner or open **Reminders**.
- **Custom alerts** use local time. Enter a message, date, hour and minute, then select **Add reminder**. Review future items under **Upcoming**.
- Under **Due now**, choose **Snooze 10 min** or **Dismiss**. Dismissing a ticket alert leaves the ticket open. A different due date can trigger a new alert. Dismissing a custom alert removes it.

The app checks while running and shows missed alerts when reopened. It cannot notify you while completely closed.

### Track time against a ticket

1. Open **Work Timer**, select a ticket and choose **Start timer**. Only one timer can run at a time.
2. Choose **Pause** before a break, then **Resume**. A running timer counts time while the app is closed. A paused timer stays paused.
3. Choose **Stop and log** to append time to the ticket, or **Discard** and confirm to abandon the session.
4. Check **Logged today**. The app rounds up to whole minutes with a one-minute minimum and records the session on the date you stop it. A session from 23:50 to 00:10 is recorded on the second day. Stop at midnight and restart to split it across days.

The dashboard shows the current timer or today's logged minutes. Daily totals include work logs on current tickets. Avoid entering the same time manually a second time.

## WAR Inspector

### Compare two releases or folders

1. Open **WAR Inspector** directly or from **Developer Toolbox**.
2. Under **Current**, choose **Archive** for a WAR, JAR, EAR or ZIP, or **Folder** for a directory. This is the baseline.
3. For a single source, leave **New (optional)** empty and choose **Inspect**. For comparison, set **New (optional)** to the candidate archive or folder and select **Compare**. An archive can be compared with an unpacked folder.
4. Enable **Include nested archives** to inspect files inside libraries. Disable it to treat nested archives as individual files. Run the scan again after changing the selection.
5. Select **Differences only** and filter by a path fragment such as `.xsd`, `WEB-INF/lib` or `Payment`. Select a path to inspect its contents or metadata.
6. Use **Export CSV** for the full report or **Save summary** for a searchable record. Save any output you need before returning to tickets.

| Result | Meaning |
|---|---|
| Present | Found during a single-source inspection |
| Added | Only in New |
| Removed | Only in Current |
| Modified | Same path, different file bytes |
| Identical | Same path and same file bytes |

Paths are case-sensitive. Files of any extension, including extensionless files, are compared by uncompressed content. A renamed file can appear as one removal and one addition. A repackaged JAR may have a different checksum even if all files inside it are identical. A nested path looks like `WEB-INF/lib/payments.jar!/schemas/payment.xsd`.

### Review an XSD change

Select a modified schema. Start with **Text** and enable **Differences only** to isolate changed lines. Then choose **Structure** to review elements, attributes and text. Check any hints about required fields or tighter length limits against the original text, including namespace and ordering changes.

For example, a change from `minOccurs="0"` to `minOccurs="1"` deserves a test with the field omitted. The inspector does not follow imports, validate schemas or establish compatibility. Use your approved schema and integration tests before release.

### Keep evidence

- **SHA-256** shows archive checksums. Individual entries show sizes and hashes. Binary files such as Java classes have no source preview.
- **Copy text** copies the full previewable file. Review its contents before sharing.
- **Export CSV** writes all entry paths, statuses, sizes and hashes to a new file, regardless of filters. File contents are excluded.
- **Save summary** retains source names, time and counts for the latest 100 comparisons. Find them through global search. A summary cannot reopen the old comparison. Keep the original inputs if you need to repeat it.

## Developer Toolbox

Choose a utility from the left list or the dropdown on a narrow window. Switching utilities preserves separate drafts until you return to tickets. Save or copy any needed result first. **Open text** loads a local input where available. **Clear** resets the selected editor.

| Utility | How to use it |
|---|---|
| **SQL formatter** | Paste SQL, choose **Four spaces** or leave the two-space default, optionally enable **Uppercase keywords**, then **Format**. Check PL/SQL and dialect-specific syntax. The tool never connects to a database or executes the script. |
| **Log viewer** | Choose **Open log**, enter a search term, select severity and case options, then press Enter or **Search / Refresh**. Use **Last** for recent matches and **Copy page** to copy the visible results. Refresh after the file changes. Severity matches words anywhere on a line. |
| **JSON formatter** | Paste JSON and select **Format** to validate and indent it. Enable **Minify** for compact output. |
| **XML formatter** | Select **Format** for element-only XML. Mixed content or preserved whitespace may prevent reformatting. |
| **XML to JSON** | Select **Readable** or **Detailed**, then **Convert** and **Copy JSON**. See the example below. |
| **WSDL viewer** | Paste the local WSDL and choose **Convert** to list structure, operations and attributes. Imported documents are not fetched. |
| **Text compare** | Enter both texts or use **Open text** and **Open second**. Select **Compare**. Minus marks removals and plus marks additions. **Differences only** hides unchanged lines. |
| **Regex tester** | Enter the input and **Pattern**, optionally select **Ignore case**, then **Find matches**. Results use Rust regex syntax and UTF-8 byte offsets. |
| **Base64** | Enter UTF-8 text and select **Encode**, or enable **Decode** for the reverse operation. Base64 provides no confidentiality. |
| **Timestamp** | Enter Unix seconds, select **Milliseconds** for millisecond input, or paste an RFC 3339 timestamp. Choose **Convert** for UTC and local time. Leave the input empty for the current time. |
| **UUID generator** | Select **Generate** to create a random version 4 UUID, then copy it. |
| **SHA-256** | Use **Hash text** for pasted input or **Hash file** for a local file. Compare the resulting digest with the expected checksum. |

### XML to JSON example

Paste this XML and select **Readable → Convert**.

```xml
<Payment currency="USD"><Reference>0012</Reference><Tag>A</Tag><Tag>B</Tag></Payment>
```

Expected JSON, with spacing and key order simplified:

```json
{
  "Payment": {
    "@attributes": { "currency": "USD" },
    "Reference": "0012",
    "Tag": ["A", "B"]
  }
}
```

The leading zeros remain because values are strings. Repeated children become arrays. Empty leaves become `""`. A leaf with attributes stores its text in `#text`. Mixed text and elements use ordered `#content`. Choose **Detailed** when you need the ordered representation, including indentation whitespace.

## Credential Vault

Use the vault only if your organization permits local credential storage.

1. Open **Credential Vault** and choose a master password of at least 15 characters. Confirm it and select **Create Vault**. On later visits, use **Unlock Vault**.
2. Select **Add Credential**. Enter **Environment**, **Username** and **Password**, then **Save Credential**. Windows also offers **Generate password**.
3. Use **Reveal** for a 15-second view, **Hide** to end it early or **Copy** to put the password on the system clipboard. Use **Edit** or **Delete** to maintain entries.
4. Choose **Lock Vault** when finished. Returning to tickets, losing window focus or reaching the idle limit also locks the vault. Windows users can set an idle limit of 1–30 minutes in **Security settings**. The default is two minutes.

Windows attempts to clear the copied password after 30 seconds if the clipboard still holds that copy. Clipboard history may retain it. Do not rely on automatic clearing on macOS.

**Back up the vault separately.** Lock it, quit the app and copy `credentials.vault` from the profile folder to an approved protected location. To restore, close the app, preserve any existing destination vault, then place the backup in the destination profile folder. Reopen the app and use the original master password. There is no password recovery or vault merge.

## Troubleshooting

| Symptom | What to check |
|---|---|
| I cannot find a menu item | Return to tickets, close the editor and check **Tools** or **Files**. See [Platform differences](#platform-differences). |
| A ticket is missing | Open **All Tickets**, clear filters, use global search and check **Recycle bin**. Verify the active storage location. |
| A knowledge article is missing | Select **All notes**, clear the search text and turn off **Favorites**. Search inside Knowledge Base. |
| The app cannot lock the data folder | Close other tracker instances using that profile or folder. Check write access and retry. Leave lock files in place. |
| A move fails | Pick an empty writable folder, check free space and confirm that the original drive is connected. Verify **Data location** before making further changes. |
| A backup will not open | Check that it is a tracker backup rather than CSV, history or a vault. For Windows encryption, use the original Windows profile. Preserve the file before trying another backup. |
| Saving exceeds 16 MiB | The previous saved tracker stays intact. Preserve unsaved edits separately, back up the current file and reduce large notes or logs before retrying. |
| An archive scan stops | Check for duplicate paths, corruption, unsupported compression or the limits below. Clear **Include nested archives** if you only need container-level results. |
| A reminder did not pop up | Check local time, ticket completion, snoozed items and **Due now**. Reopen the app if it was closed. |

### Working limits

| Area | Limit or behavior |
|---|---|
| Tracker and tracker backup | 16 MiB of JSON shared by tickets, knowledge and other tracker data |
| Ticket table | 25 rows per page |
| Toolbox text | 128 KiB per input, 32 KiB for SQL |
| XML conversion and structural previews | 128 KiB and 32 nested levels. Document type declarations are unsupported. |
| Log viewer | UTF-8, 100 matches per page, up to 2 million matches and 1 MiB per line. Display and copy include up to 8 KiB per line. |
| Regex tester | First 1,000 matches |
| Archive scanning | Per source, 512 MiB archive size, 512 MiB expanded including nested containers, 100,000 entries and four nested archive levels. Stored and Deflate entries are supported. |
| Folders and previews | Symbolic links are skipped. Folder depth is limited to 64. UTF-8 previews cover files up to 1 MiB and show up to 20,001 lines. Large comparisons use line-number alignment. |

[Back to the task index](#find-a-task) · [Project README](../README.md)
