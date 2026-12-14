//! Only translate interface copy. Ticket content, filter values and exports stay unchanged.
use eframe::egui::{Id, Ui};

pub fn is_khmer(ui: &Ui) -> bool {
    ui.ctx()
        .data(|data| data.get_temp::<bool>(Id::new("khmer_ui")).unwrap_or(false))
}

pub fn tr<'a>(ui: &Ui, en: &'a str) -> &'a str {
    if is_khmer(ui) { translate(en) } else { en }
}

pub fn translate(en: &str) -> &str {
    match en {
        // Navigation and appearance
        "Daily Work Tracker" => "តាមដានការងារប្រចាំថ្ងៃ",
        "Light" => "ភ្លឺ",
        "Ascending" => "តម្រៀបឡើង",
        "Descending" => "តម្រៀបចុះ",
        "Dark" => "ងងឹត",
        "Language" => "ភាសា",
        "Appearance" => "រូបរាង",
        "Khmer" => "ខ្មែរ",
        "English" => "អង់គ្លេស",
        "Settings" => "ការកំណត់",
        "Dashboard" => "ផ្ទាំងសង្ខេប",
        "Work overview" => "ទិដ្ឋភាពការងារ",
        "Global search" => "ស្វែងរកទាំងអស់",
        "Tickets, notes, deployments, tools and comparisons" => {
            "សំណើ កំណត់ត្រា ការដាក់ឱ្យប្រើ ឧបករណ៍ និងការប្រៀបធៀប"
        }
        "Saved comparisons" => "ការប្រៀបធៀបដែលបានរក្សា",
        "Save summary" => "រក្សាទុកសេចក្តីសង្ខេប",
        "Summary saved" => "បានរក្សាទុកសេចក្តីសង្ខេប",
        "Save names, time and counts locally" => "រក្សាទុកឈ្មោះ ពេលវេលា និងចំនួនក្នុងម៉ាស៊ីន",
        "No results" => "គ្មានលទ្ធផល",
        "Today’s priorities" => "អាទិភាពថ្ងៃនេះ",
        "Recent activity" => "សកម្មភាពថ្មីៗ",
        "No recent activity" => "គ្មានសកម្មភាពថ្មីៗ",
        "No active tickets" => "គ្មានសំណើកំពុងដំណើរការ",
        "Workspace" => "កន្លែងធ្វើការ",
        "Release" => "ការចេញផ្សាយ",
        "Personal" => "ផ្ទាល់ខ្លួន",
        "Expand sidebar" => "ពង្រីករបារចំហៀង",
        "Collapse sidebar" => "បង្រួមរបារចំហៀង",
        "Tools" => "ឧបករណ៍",
        "Saved locally" => "បានរក្សាទុកក្នុងកុំព្យូទ័រ",
        "Unable to save display settings." => "មិនអាចរក្សាទុកការកំណត់ការបង្ហាញបានទេ។",
        "Today" => "ថ្ងៃនេះ",
        "All Tickets" => "សំណើទាំងអស់",
        "Upcoming Deployments" => "ការដាក់ឱ្យប្រើខាងមុខ",
        "Deployments" => "ការដាក់ឱ្យប្រើ",
        "Upcoming" => "ខាងមុខ",
        "Next 7 days" => "៧ ថ្ងៃខាងមុខ",
        "Work queue" => "បញ្ជីការងារ",
        "Today’s work" => "ការងារថ្ងៃនេះ",
        "Today’s tickets" => "សំណើថ្ងៃនេះ",
        "Tickets" => "សំណើ",
        "ticket" => "សំណើ",
        "tickets" => "សំណើ",
        "All" => "ទាំងអស់",
        "Active" => "កំពុងដំណើរការ",
        "Overdue" => "ហួសកំណត់",
        "Blocked or Waiting" => "ជាប់គាំង ឬរង់ចាំ",
        "Due Today" => "ផុតកំណត់ថ្ងៃនេះ",
        "Deploying Today" => "ដាក់ឱ្យប្រើថ្ងៃនេះ",
        "Show All Today" => "បង្ហាញទាំងអស់ថ្ងៃនេះ",
        "Show all tickets" => "បង្ហាញសំណើទាំងអស់",
        "View all tickets" => "មើលសំណើទាំងអស់",
        "Select a card to filter your tickets." => "ជ្រើសរើសកាតដើម្បីច្រោះសំណើ។",
        "Filter the ticket list. Counts show all of Today before column filters." => {
            "ច្រោះបញ្ជីសំណើ។ ចំនួននេះរាប់សំណើទាំងអស់សម្រាប់ថ្ងៃនេះ មុនពេលច្រោះតាមជួរឈរ។"
        }
        "No tickets yet" => "មិនទាន់មានសំណើទេ",
        "No tickets for today" => "គ្មានសំណើសម្រាប់ថ្ងៃនេះទេ",
        "No matching tickets" => "រកមិនឃើញសំណើដែលត្រូវគ្នាទេ",
        "No deployments scheduled" => "មិនទាន់កំណត់ថ្ងៃដាក់ឱ្យប្រើទេ",
        "Create a ticket to get started." => "បង្កើតសំណើដើម្បីចាប់ផ្តើម។",
        "Your first ticket will appear here." => "សំណើដំបូងរបស់អ្នកនឹងបង្ហាញនៅទីនេះ។",
        "Start by adding an incident or a change." => "ចាប់ផ្តើមដោយបន្ថែមបញ្ហា ឬសំណើកែប្រែ។",
        "No tickets match this view. Try clearing the filters or choosing All Tickets." => {
            "គ្មានសំណើដែលត្រូវគ្នាទេ។ សូមសម្អាតតម្រង ឬជ្រើសរើសសំណើទាំងអស់។"
        }
        "Select a different view or clear the filters." => "ជ្រើសរើសទិដ្ឋភាពផ្សេង ឬសម្អាតតម្រង។",
        "Copy text" => "ចម្លងអត្ថបទ",
        "Back to Toolbox" => "ត្រឡប់ទៅឧបករណ៍",
        "Developer Toolbox" => "ឧបករណ៍អ្នកអភិវឌ្ឍ",
        "SQL formatter" => "រៀបចំ SQL",
        "Log viewer" => "មើលកំណត់ហេតុ",
        "JSON formatter" => "រៀបចំ JSON",
        "XML formatter" => "រៀបចំ XML",
        "WSDL viewer" => "មើល WSDL",
        "Text compare" => "ប្រៀបធៀបអត្ថបទ",
        "Regex tester" => "សាកល្បង Regex",
        "UUID generator" => "បង្កើត UUID",
        "Timestamp" => "ត្រាពេលវេលា",
        "Open log" => "បើកកំណត់ហេតុ",
        "Open a UTF-8 log to search it locally." => "បើកកំណត់ហេតុ UTF-8 ដើម្បីស្វែងរកក្នុងម៉ាស៊ីន។",
        "Open text" => "បើកអត្ថបទ",
        "Open second" => "បើកទីពីរ",
        "Match case" => "ប្រកាន់អក្សរធំតូច",
        "Ignore case" => "មិនប្រកាន់អក្សរធំតូច",
        "Input" => "ទិន្នន័យចូល",
        "Output" => "លទ្ធផល",
        "Pattern" => "លំនាំ",
        "Format" => "រៀបចំ",
        "Four spaces" => "ចន្លោះបួន",
        "Uppercase keywords" => "ពាក្យគន្លឹះជាអក្សរធំ",
        "Minify" => "បង្រួម",
        "Decode" => "ឌិកូដ",
        "Encode" => "អ៊ិនកូដ",
        "Hash file" => "គណនា Hash ឯកសារ",
        "Hash text" => "គណនា Hash អត្ថបទ",
        "First" => "ដំបូង",
        "Last" => "ចុងក្រោយ",
        "Copy page" => "ចម្លងទំព័រ",
        "All levels" => "គ្រប់កម្រិត",
        "Search / Refresh" => "ស្វែងរក / ផ្ទុកឡើងវិញ",
        "lines" => "បន្ទាត់",
        "Find matches" => "ស្វែងរក",
        "New" => "ថ្មី",
        "Milliseconds" => "មិល្លីវិនាទី",
        "Generate" => "បង្កើត",
        "Unix time or RFC 3339. Leave blank for now." => {
            "ពេលវេលា Unix ឬ RFC 3339។ ទុកទទេសម្រាប់ពេលបច្ចុប្បន្ន។"
        }
        "Preview only. Review dialect-specific syntax before use." => {
            "សម្រាប់មើលជាមុន។ សូមពិនិត្យវាក្យសម្ពន្ធ SQL មុនប្រើ។"
        }
        "WAR Inspector" => "ពិនិត្យឯកសារ WAR",
        "Current" => "បច្ចុប្បន្ន",
        "New (optional)" => "ថ្មី (ជម្រើស)",
        "Archive" => "ឯកសារបង្ហាប់",
        "Folder" => "ថតឯកសារ",
        "Include nested archives" => "រួមបញ្ចូលឯកសារបង្ហាប់ខាងក្នុង",
        "Inspect" => "ពិនិត្យ",
        "Compare" => "ប្រៀបធៀប",
        "Differences only" => "តែភាពខុសគ្នា",
        "Back to results" => "ត្រឡប់ទៅលទ្ធផល",
        "Text" => "អត្ថបទ",
        "Structure" => "រចនាសម្ព័ន្ធ",
        "Modified" => "បានកែប្រែ",
        "Removed" => "បានដកចេញ",
        "Added" => "បានបន្ថែម",
        "Identical" => "ដូចគ្នា",
        "Present" => "មាន",
        "Select one archive to inspect or two sources to compare." => {
            "ជ្រើសឯកសារបង្ហាប់មួយដើម្បីពិនិត្យ ឬប្រភពពីរដើម្បីប្រៀបធៀប។"
        }
        "XML to JSON" => "បម្លែង XML ទៅ JSON",
        "Readable" => "ងាយអាន",
        "Detailed" => "លម្អិត",
        "Convert" => "បម្លែង",
        "Copy JSON" => "ចម្លង JSON",
        "Paste XML to convert." => "បិទភ្ជាប់ XML ដើម្បីបម្លែង។",
        "Enter one well-formed XML document." => "បញ្ចូលឯកសារ XML ត្រឹមត្រូវមួយ។",
        "XML input exceeds 128 KiB." => "ទំហំ XML លើស 128 KiB។",
        "XML nesting exceeds 32 elements." => "XML មានជម្រៅលើស 32 ធាតុ។",
        "XML document type declarations are unsupported." => "មិនគាំទ្រការប្រកាសប្រភេទឯកសារ XML ទេ។",
        "Only XML 1.0 is supported." => "គាំទ្រតែ XML 1.0 ប៉ុណ្ណោះ។",
        "Could not format JSON." => "មិនអាចរៀបចំទម្រង់ JSON បានទេ។",
        // Shared actions
        "Actions" => "សកម្មភាព",
        "New Ticket" => "សំណើថ្មី",
        "New ticket" => "សំណើថ្មី",
        "Add a ticket" => "បន្ថែមសំណើ",
        "Quick Update" => "កែរហ័ស",
        "Apply" => "អនុវត្ត",
        "Close" => "បិទ",
        "Back" => "ត្រឡប់",
        "Back to Tickets" => "ត្រឡប់ទៅបញ្ជីសំណើ",
        "Write" => "សរសេរ",
        "Preview" => "មើលជាមុន",
        "Edit" => "កែប្រែ",
        "Delete" => "លុប",
        "Save" => "រក្សាទុក",
        "Cancel" => "បោះបង់",
        "Copy" => "ចម្លង",
        "Dismiss" => "បិទ",
        "Set" => "កំណត់",
        "Clear" => "សម្អាត",
        "Reset" => "កំណត់ឡើងវិញ",
        "Expand" => "ពង្រីក",
        "Search" => "ស្វែងរក",
        // Ticket form and detail
        "Overview" => "ទិដ្ឋភាពទូទៅ",
        "Details" => "ព័ត៌មានលម្អិត",
        "Notes" => "កំណត់ត្រា",
        "Schedule" => "កាលវិភាគ",
        "Ticket ID" => "លេខសំណើ",
        "Description" => "ការពិពណ៌នា",
        "Ticket Type" => "ប្រភេទសំណើ",
        "Module" => "ម៉ូឌុល",
        "Start Date" => "ថ្ងៃចាប់ផ្តើម",
        "Due Date" => "ថ្ងៃផុតកំណត់",
        "Deployment Date" => "ថ្ងៃដាក់ឱ្យប្រើ",
        "Start" => "ចាប់ផ្តើម",
        "Due" => "ផុតកំណត់",
        "Deployment" => "ដាក់ឱ្យប្រើ",
        "complete" => "រួចរាល់",
        "Progress" => "វឌ្ឍនភាព",
        "Flag" => "សម្គាល់",
        "Development Log" => "កំណត់ហេតុអភិវឌ្ឍន៍",
        #[cfg(windows)]
        "New entry" => "កំណត់ត្រាថ្មី",
        #[cfg(windows)]
        "Edit entry" => "កែសម្រួលកំណត់ត្រា",
        #[cfg(windows)]
        "Delete entry?" => "លុបកំណត់ត្រានេះឬ?",
        #[cfg(windows)]
        "Save the ticket to keep changes." => "រក្សាទុកសំបុត្រដើម្បីរក្សាការកែប្រែ។",
        #[cfg(windows)]
        "Saved entries" => "កំណត់ត្រាដែលបានរក្សាទុក",
        #[cfg(windows)]
        "Unsaved entry" => "កំណត់ត្រាមិនទាន់រក្សាទុក",
        #[cfg(windows)]
        "Original entry · undated" => "កំណត់ត្រាដើម · គ្មានកាលបរិច្ឆេទ",
        "Remark" => "មតិយោបល់",
        "None" => "គ្មាន",
        "Blocked" => "ជាប់គាំង",
        "Waiting" => "កំពុងរង់ចាំ",
        "Incident" => "បញ្ហា",
        "Change" => "ការកែប្រែ",
        "Root Cause" => "មូលហេតុចម្បង",
        "Resolution Note" => "កំណត់ត្រាដំណោះស្រាយ",
        "Solution Design" => "ការរចនាដំណោះស្រាយ",
        "Package" => "កញ្ចប់កម្មវិធី",
        "Unit Testing" => "ការធ្វើតេស្តឯកតា",
        "Business Flow" => "ដំណើរការអាជីវកម្ម",
        "Deployment Checklist" => "បញ្ជីត្រួតពិនិត្យមុនដាក់ឱ្យប្រើ",
        "Package ready" => "កញ្ចប់កម្មវិធីរួចរាល់",
        "Unit tests passed" => "បានឆ្លងកាត់តេស្តឯកតា",
        "Deployment approved" => "បានអនុម័តឱ្យដាក់ប្រើ",
        "Rollback steps documented" => "បានកត់ត្រាជំហានត្រឡប់ទៅកំណែមុន",
        "Readiness" => "ភាពរួចរាល់",
        "Ready" => "រួចរាល់",
        "Pending" => "មិនទាន់រួច",
        "Done" => "រួចរាល់",
        "Not applicable" => "មិនពាក់ព័ន្ធ",
        "Markdown is supported in descriptions and notes." => {
            "អ្នកអាចប្រើ Markdown ក្នុងការពិពណ៌នា និងកំណត់ត្រា។"
        }
        #[cfg(windows)]
        "Heading" => "ចំណងជើង",
        #[cfg(windows)]
        "Subheading" => "ចំណងជើងរង",
        #[cfg(windows)]
        "Bullets" => "បញ្ជីចំណុច",
        #[cfg(windows)]
        "Numbered" => "បញ្ជីលេខ",
        "Code Block" => "ប្លុកកូដ",
        "Wrap the entire note in a Markdown code fence" => "ដាក់កំណត់ត្រាទាំងមូលក្នុងប្លុកកូដ Markdown",
        "Change ticket type?" => "ប្តូរប្រភេទសំណើឬ?",
        "The notes and checklist specific to the current type will be cleared. Business Flow will be kept." => {
            "កំណត់ត្រា និងបញ្ជីត្រួតពិនិត្យរបស់ប្រភេទបច្ចុប្បន្ននឹងត្រូវលុប។ ដំណើរការអាជីវកម្មនឹងត្រូវរក្សាទុក។"
        }
        "Change Type" => "ប្តូរប្រភេទ",
        "Ticket saved." => "បានរក្សាទុកសំណើ។",
        "This Ticket ID already exists." => "លេខសំណើនេះមានរួចហើយ។",
        "Enter a Ticket ID." => "សូមបញ្ចូលលេខសំណើ។",
        "Enter a description." => "សូមបញ្ចូលការពិពណ៌នា។",
        "Due Date must be on or after Start Date." => "ថ្ងៃផុតកំណត់ត្រូវនៅចំ ឬក្រោយថ្ងៃចាប់ផ្តើម។",
        "Progress must be from 0 to 100." => "វឌ្ឍនភាពត្រូវចាប់ពី ០ ដល់ ១០០។",
        "Completed tickets cannot have a flag." => "មិនអាចដាក់សញ្ញាសម្គាល់លើសំណើដែលបានបញ្ចប់ទេ។",
        // Filters
        "Filters" => "តម្រង",
        "Active filters" => "តម្រងកំពុងប្រើ",
        "Saved Filters" => "តម្រងដែលបានរក្សាទុក",
        "Clear Filters" => "សម្អាតតម្រង",
        "Name for new or renamed filter" => "ឈ្មោះថ្មីសម្រាប់តម្រង",
        "Save Current View" => "រក្សាទុកទិដ្ឋភាពនេះ",
        "Enter a unique saved filter name." => "សូមបញ្ចូលឈ្មោះតម្រងដែលមិនស្ទួន។",
        "Replace with Current View" => "ជំនួសដោយទិដ្ឋភាពនេះ",
        "Rename to Entered Name" => "ប្តូរទៅឈ្មោះដែលបានបញ្ចូល",
        "Saved filters updated." => "បានកែប្រែតម្រងដែលបានរក្សាទុក។",
        "Any" => "ទាំងអស់",
        "(Blank)" => "(ទទេ)",
        "Blank only" => "តែប្រអប់ទទេ",
        "From" => "ពី",
        "To" => "ដល់",
        // Status and files
        "Copy Status Update" => "ចម្លងរបាយការណ៍",
        "Status Update" => "របាយការណ៍វឌ្ឍនភាព",
        "Review and edit before copying." => "សូមពិនិត្យ និងកែប្រែមុនពេលចម្លង។",
        "Status update copied." => "បានចម្លងរបាយការណ៍វឌ្ឍនភាព។",
        "Files" => "ឯកសារ",
        "Export CSV" => "នាំចេញជា CSV",
        "Back Up Data" => "បម្រុងទុកទិន្នន័យ",
        "JSON backup" => "ឯកសារបម្រុង JSON",
        "Restore Data" => "ស្តារទិន្នន័យ",
        "Restore data" => "ស្តារទិន្នន័យ",
        "Replace file" => "ជំនួសឯកសារ",
        "Restore replaces tickets, filters, notes, schedules, reminders and the timer. Existing data is backed up first." => {
            "ការស្តារនឹងជំនួសសំបុត្រការងារ តម្រង កំណត់ត្រា កាលវិភាគ ការរំលឹក និងនាឡិកាការងារ។ ទិន្នន័យចាស់នឹងត្រូវបានបម្រុងទុកជាមុន។"
        }
        "The selected file already exists." => "ឯកសារដែលបានជ្រើសរើសមានរួចហើយ។",
        "CSV exported." => "បាននាំចេញឯកសារ CSV។",
        "Backup saved." => "បានរក្សាទុកឯកសារបម្រុង។",
        "Backup restored." => "បានស្តារទិន្នន័យពីឯកសារបម្រុង។",
        "Tracker data unavailable" => "មិនអាចប្រើទិន្នន័យការងារបានទេ",
        "Could not load tracker data. Choose a backup to recover." => {
            "មិនអាចផ្ទុកទិន្នន័យការងារបានទេ។ សូមជ្រើសរើសឯកសារបម្រុងដើម្បីស្តារទិន្នន័យ។"
        }
        "Cannot open backup." => "មិនអាចបើកឯកសារបម្រុងបានទេ។",
        "The data folder is unavailable." => "មិនអាចចូលថតទិន្នន័យបានទេ។",
        "The user data directory is unavailable." => "មិនអាចចូលថតទិន្នន័យអ្នកប្រើបានទេ។",
        "No tracker data is loaded." => "មិនទាន់បានផ្ទុកទិន្នន័យការងារទេ។",
        "No more ticket keys are available." => "អស់លេខសម្គាល់សម្រាប់សំណើថ្មីហើយ។",
        "Tracker JSON exceeds the 16 MiB size limit." => "ឯកសារ JSON លើសទំហំកំណត់ 16 MiB។",
        "Unsupported data format version." => "កម្មវិធីមិនគាំទ្រកំណែទម្រង់ទិន្នន័យនេះទេ។",
        "Invalid next ticket key." => "លេខសម្គាល់សំណើបន្ទាប់មិនត្រឹមត្រូវ។",
        "Invalid or duplicate internal ticket key." => "លេខសម្គាល់ខាងក្នុងរបស់សំណើមិនត្រឹមត្រូវ ឬស្ទួន។",
        "Invalid or duplicate saved filter name." => "ឈ្មោះតម្រងមិនត្រឹមត្រូវ ឬស្ទួន។",
        "Cannot lock the tracker data folder" => "មិនអាចចាក់សោថតទិន្នន័យការងារបានទេ",
        "Choose a regular tracker JSON file." => "សូមជ្រើសរើសឯកសារ JSON ធម្មតារបស់កម្មវិធី។",
        "Choose a file in a folder." => "សូមជ្រើសរើសឯកសារក្នុងថតមួយ។",
        "Choose a file outside the tracker’s reserved data files." => {
            "សូមជ្រើសរើសឯកសារផ្សេងពីឯកសារដែលកម្មវិធីបានបម្រុងទុក។"
        }
        "Choose a file other than the live tracker data." => "សូមជ្រើសរើសឯកសារផ្សេងពីទិន្នន័យការងារកំពុងប្រើ។",
        "Choose a file other than the credential vault." => "សូមជ្រើសរើសឯកសារផ្សេងពីឯកសារឃ្លាំងពាក្យសម្ងាត់។",
        // Credential vault
        "Credential Vault" => "ឃ្លាំងពាក្យសម្ងាត់",
        "Master password" => "ពាក្យសម្ងាត់មេ",
        "Confirm master password" => "បញ្ជាក់ពាក្យសម្ងាត់មេ",
        "Environment" => "បរិស្ថាន",
        "Username" => "ឈ្មោះអ្នកប្រើ",
        "Password" => "ពាក្យសម្ងាត់",
        "Create Vault" => "បង្កើតឃ្លាំង",
        "Unlock Vault" => "ដោះសោឃ្លាំង",
        "Lock Vault" => "ចាក់សោឃ្លាំង",
        "Add Credential" => "បន្ថែមគណនី",
        "Save Credential" => "រក្សាទុកគណនី",
        "Delete credential?" => "លុបព័ត៌មានគណនីឬ?",
        "Hide" => "លាក់",
        "Reveal" => "បង្ហាញ",
        "The local vault file is unavailable." => "មិនអាចចូលឯកសារឃ្លាំងលើកុំព្យូទ័រនេះបានទេ។",
        "Choose a master password of at least 15 characters. Keep it somewhere safe. It cannot be recovered by the app." => {
            "សូមកំណត់ពាក្យសម្ងាត់មេយ៉ាងតិច ១៥ តួអក្សរ។ ទុកវានៅកន្លែងដែលមានសុវត្ថិភាព។ កម្មវិធីមិនអាចស្តារពាក្យសម្ងាត់នេះបានទេ។"
        }
        "The master passwords must match." => "ពាក្យសម្ងាត់មេទាំងពីរត្រូវតែដូចគ្នា។",
        "Enter an environment, username, and password." => "សូមបញ្ចូលបរិស្ថាន ឈ្មោះអ្នកប្រើ និងពាក្យសម្ងាត់។",
        "This removes the selected entry from your local vault." => {
            "ព័ត៌មានគណនីដែលបានជ្រើសរើសនឹងត្រូវលុបចេញពីឃ្លាំងលើកុំព្យូទ័រនេះ។"
        }
        "Your vault is empty. Add a credential to get started." => {
            "ឃ្លាំងរបស់អ្នកនៅទទេ។ សូមបន្ថែមគណនីដើម្បីចាប់ផ្តើម។"
        }
        "Copy password to the system clipboard" => "ចម្លងពាក្យសម្ងាត់ទៅក្ដារតម្បៀតខ្ទាស់របស់ប្រព័ន្ធ",
        "Password copied to the system clipboard." => "បានចម្លងពាក្យសម្ងាត់ទៅក្ដារតម្បៀតខ្ទាស់របស់ប្រព័ន្ធ។",
        "Vault saved." => "បានរក្សាទុកឃ្លាំង។",
        "Could not save the vault. Check the file permissions and available disk space." => {
            "មិនអាចរក្សាទុកឃ្លាំងបានទេ។ សូមពិនិត្យសិទ្ធិចូលឯកសារ និងទំហំថាសដែលនៅសល់។"
        }
        "Invalid vault settings." => "ការកំណត់ឃ្លាំងមិនត្រឹមត្រូវ។",
        "Could not derive the vault key." => "មិនអាចបង្កើតសោឃ្លាំងបានទេ។",
        "Choose a master password with at least 15 characters." => "សូមកំណត់ពាក្យសម្ងាត់មេយ៉ាងតិច ១៥ តួអក្សរ។",
        "The vault folder is unavailable." => "មិនអាចចូលថតឃ្លាំងបានទេ។",
        "The vault must be a regular file." => "ឃ្លាំងត្រូវតែជាឯកសារធម្មតា។",
        "This vault file is damaged or uses an unsupported format." => {
            "ឯកសារឃ្លាំងខូច ឬប្រើទម្រង់ដែលកម្មវិធីមិនគាំទ្រ។"
        }
        "Wrong master password or damaged vault file." => "ពាក្យសម្ងាត់មេមិនត្រឹមត្រូវ ឬឯកសារឃ្លាំងខូច។",
        "The decrypted vault data is invalid." => "ទិន្នន័យឃ្លាំងក្រោយពេលឌិគ្រីបមិនត្រឹមត្រូវ។",
        "Could not encode vault data." => "មិនអាចបម្លែងទិន្នន័យឃ្លាំងបានទេ។",
        "The credential vault has reached its 1 MiB limit." => "ឃ្លាំងពាក្យសម្ងាត់បានដល់ទំហំកំណត់ 1 MiB ហើយ។",
        "Could not encrypt vault data." => "មិនអាចអ៊ិនគ្រីបទិន្នន័យឃ្លាំងបានទេ។",
        "Secure random generation is unavailable." => "មិនអាចបង្កើតលេខចៃដន្យប្រកបដោយសុវត្ថិភាពបានទេ។",
        // Calendar
        "Monday" => "ថ្ងៃចន្ទ",
        "Tuesday" => "ថ្ងៃអង្គារ",
        "Wednesday" => "ថ្ងៃពុធ",
        "Thursday" => "ថ្ងៃព្រហស្បតិ៍",
        "Friday" => "ថ្ងៃសុក្រ",
        "Saturday" => "ថ្ងៃសៅរ៍",
        "Sunday" => "ថ្ងៃអាទិត្យ",
        "January" => "មករា",
        "February" => "កុម្ភៈ",
        "March" => "មីនា",
        "April" => "មេសា",
        "May" => "ឧសភា",
        "June" => "មិថុនា",
        "July" => "កក្កដា",
        "August" => "សីហា",
        "September" => "កញ្ញា",
        "October" => "តុលា",
        "November" => "វិច្ឆិកា",
        "December" => "ធ្នូ",
        "Previous" => "មុន",
        "Next" => "បន្ទាប់",
        #[cfg(windows)]
        "Module settings" => "ការកំណត់ម៉ូឌុល",
        #[cfg(windows)]
        "Add module" => "បន្ថែមម៉ូឌុល",
        #[cfg(windows)]
        "Renaming updates all matching tickets. Reassign tickets before deleting a module." => {
            "ការប្តូរឈ្មោះនឹងកែប្រែសំបុត្រទាំងអស់ដែលប្រើម៉ូឌុលនេះ។ សូមប្តូរម៉ូឌុលរបស់សំបុត្រមុននឹងលុប។"
        }
        #[cfg(windows)]
        "This module is still in use." => "ម៉ូឌុលនេះកំពុងត្រូវបានប្រើ។",
        #[cfg(windows)]
        "Enter unique, nonempty module names." => "សូមបញ្ចូលឈ្មោះម៉ូឌុលដែលមិនទទេ និងមិនស្ទួន។",
        #[cfg(windows)]
        "Maximum 256 modules." => "អាចមានម៉ូឌុលច្រើនបំផុត ២៥៦។",
        #[cfg(windows)]
        "Module names cannot exceed 128 characters." => "ឈ្មោះម៉ូឌុលមិនអាចលើសពី ១២៨ តួអក្សរ។",
        #[cfg(windows)]
        "Ticket dates must use years 1 through 9999." => "ឆ្នាំត្រូវនៅចន្លោះ ១ ដល់ ៩៩៩៩។",
        "Priority" => "អាទិភាព",
        "Status" => "ស្ថានភាព",
        "High" => "ខ្ពស់",
        "Low" => "ទាប",
        "Normal" => "ធម្មតា",
        "Urgent" => "បន្ទាន់",
        "Completed" => "បានបញ្ចប់",
        "In Progress" => "កំពុងដំណើរការ",
        "Not started" => "មិនទាន់ចាប់ផ្ដើម",
        #[cfg(windows)]
        "Move to recycle bin" => "ផ្លាស់ទីទៅធុងសំរាម",
        "Recycle bin" => "ធុងសំរាម",
        "Restore ticket" => "ស្ដារសំបុត្រ",
        "Search tickets" => "ស្វែងរកសំបុត្រ",
        #[cfg(windows)]
        "Draft recovered." => "បានស្ដារសេចក្ដីព្រាង។",
        #[cfg(windows)]
        "General" => "ទូទៅ",
        #[cfg(windows)]
        "Investigation" => "ការស៊ើបអង្កេត",
        #[cfg(windows)]
        "Coding" => "ការសរសេរកូដ",
        #[cfg(windows)]
        "Testing" => "ការធ្វើតេស្ត",
        #[cfg(windows)]
        "Bug fix" => "ការកែកំហុស",
        #[cfg(windows)]
        "Category" => "ប្រភេទការងារ",
        #[cfg(windows)]
        "Time spent (minutes)" => "ពេលវេលាប្រើប្រាស់ (នាទី)",
        #[cfg(windows)]
        "min" => "នាទី",
        #[cfg(windows)]
        "Daily log report" => "របាយការណ៍ការងារប្រចាំថ្ងៃ",
        #[cfg(windows)]
        "Export Markdown" => "នាំចេញជា Markdown",
        #[cfg(windows)]
        "Deployment Center" => "មជ្ឈមណ្ឌលដាក់ឱ្យប្រើ",
        #[cfg(windows)]
        "Deployment plan" => "ផែនការដាក់ឱ្យប្រើ",
        #[cfg(windows)]
        "Show full month" => "បង្ហាញពេញមួយខែ",
        #[cfg(windows)]
        "Unspecified" => "មិនបានកំណត់",
        #[cfg(windows)]
        "Package version" => "កំណែកញ្ចប់",
        #[cfg(windows)]
        "SQL script" => "ស្គ្រីប SQL",
        #[cfg(windows)]
        "Rollback instructions" => "ការណែនាំស្ដារកំណែមុន",
        #[cfg(windows)]
        "Post-deployment checks" => "ការត្រួតពិនិត្យក្រោយដាក់ឱ្យប្រើ",
        #[cfg(windows)]
        "Smoke tests passed" => "តេស្តមូលដ្ឋានបានជោគជ័យ",
        #[cfg(windows)]
        "Monitoring verified" => "បានផ្ទៀងផ្ទាត់ការតាមដាន",
        #[cfg(windows)]
        "Record deployment" => "កត់ត្រាការដាក់ឱ្យប្រើ",
        #[cfg(windows)]
        "Record rollback" => "កត់ត្រាការស្ដារកំណែមុន",
        #[cfg(windows)]
        "Deployment history" => "ប្រវត្តិដាក់ឱ្យប្រើ",
        "Rolled back" => "បានស្ដារកំណែមុន",
        #[cfg(windows)]
        "Deployed" => "បានដាក់ឱ្យប្រើ",
        #[cfg(windows)]
        "Set a deployment date first." => "សូមកំណត់ថ្ងៃដាក់ឱ្យប្រើជាមុន។",
        #[cfg(windows)]
        "Mon" => "ចន្ទ",
        #[cfg(windows)]
        "Tue" => "អង្គារ",
        #[cfg(windows)]
        "Wed" => "ពុធ",
        #[cfg(windows)]
        "Thu" => "ព្រហ",
        #[cfg(windows)]
        "Fri" => "សុក្រ",
        #[cfg(windows)]
        "Sat" => "សៅរ៍",
        #[cfg(windows)]
        "Sun" => "អាទិត្យ",
        #[cfg(windows)]
        "Analytics" => "ការវិភាគ",
        #[cfg(windows)]
        "Security settings" => "ការកំណត់សុវត្ថិភាព",
        #[cfg(windows)]
        "Automatic daily backups" => "បម្រុងទុកដោយស្វ័យប្រវត្តិប្រចាំថ្ងៃ",
        #[cfg(windows)]
        "Daily backups to keep" => "ចំនួនច្បាប់ចម្លងប្រចាំថ្ងៃត្រូវរក្សា",
        #[cfg(windows)]
        "Vault idle lock (minutes)" => "ចាក់សោឃ្លាំងពេលគ្មានសកម្មភាព (នាទី)",
        #[cfg(windows)]
        "Encrypt ticket storage with Windows" => "អ៊ិនគ្រីបឯកសារសំបុត្រដោយ Windows",
        #[cfg(windows)]
        "Encryption covers the live file and future backups. Restore encrypted backups with the same Windows user profile. Earlier copies and exports retain their original format." => {
            "ការអ៊ិនគ្រីបអនុវត្តលើឯកសារបច្ចុប្បន្ន និងច្បាប់បម្រុងថ្មី។ សូមស្ដារច្បាប់បម្រុងដោយប្រើគណនី Windows ដដែល។ ឯកសារចាស់ និងឯកសារនាំចេញរក្សាទ្រង់ទ្រាយដើម។"
        }
        #[cfg(windows)]
        "Enable encryption" => "បើកការអ៊ិនគ្រីប",
        #[cfg(windows)]
        "Save as plain JSON" => "រក្សាទុកជា JSON ធម្មតា",
        #[cfg(windows)]
        "Recorded completions" => "ការបញ្ចប់ដែលបានកត់ត្រា",
        #[cfg(windows)]
        "This week" => "សប្ដាហ៍នេះ",
        #[cfg(windows)]
        "This month" => "ខែនេះ",
        #[cfg(windows)]
        "Open tickets" => "សំបុត្រមិនទាន់ចប់",
        #[cfg(windows)]
        "Module workload" => "បន្ទុកការងារតាមម៉ូឌុល",
        #[cfg(windows)]
        "Time by ticket" => "ពេលវេលាតាមសំបុត្រ",
        #[cfg(windows)]
        "Overdue trend" => "និន្នាការសំបុត្រហួសកំណត់",
        #[cfg(windows)]
        "Generate password" => "បង្កើតពាក្យសម្ងាត់",
        #[cfg(windows)]
        "Could not copy password securely." => "មិនអាចចម្លងពាក្យសម្ងាត់ដោយសុវត្ថិភាពបានទេ។",
        "Productivity" => "ផលិតភាព",
        "Knowledge Base" => "ឃ្លាំងចំណេះដឹង",
        "Recurring Tasks" => "កិច្ចការដដែលៗ",
        "Reminders" => "ការរំលឹក",
        "Work Timer" => "នាឡិកាការងារ",
        "Review" => "ពិនិត្យ",
        "New note" => "កំណត់ត្រាថ្មី",
        "Title" => "ចំណងជើង",
        "Tags" => "ស្លាក",
        "Ticket" => "សំបុត្រការងារ",
        "Select ticket" => "ជ្រើសរើសសំបុត្រការងារ",
        "Favorite" => "សំណព្វ",
        "Favorites" => "ចំណូលចិត្ត",
        "No matching notes." => "រកមិនឃើញកំណត់ត្រាដែលត្រូវគ្នា។",
        "Each occurrence creates a ticket due that day." => {
            "រាល់លើកនឹងបង្កើតសំបុត្រការងារដែលត្រូវបញ្ចប់នៅថ្ងៃនោះ។"
        }
        "Task" => "កិច្ចការ",
        "First date" => "ថ្ងៃចាប់ផ្តើម",
        "Last created" => "បង្កើតចុងក្រោយ",
        "Daily" => "រាល់ថ្ងៃ",
        "Weekly" => "រាល់សប្ដាហ៍",
        "Monthly" => "រាល់ខែ",
        "Add schedule" => "បន្ថែមកាលវិភាគ",
        "Pause" => "ផ្អាក",
        "Resume" => "បន្ត",
        "Local time. Missed reminders appear when you reopen the app." => {
            "ម៉ោងក្នុងតំបន់។ ការរំលឹកដែលបានខកខាននឹងបង្ហាញពេលបើកកម្មវិធីឡើងវិញ។"
        }
        "Reminder" => "ការរំលឹក",
        "Hour" => "ម៉ោង",
        "Minute" => "នាទី",
        "Add reminder" => "បន្ថែមការរំលឹក",
        "Due now" => "ដល់ពេលហើយ",
        "Snooze 10 min" => "រំលឹកម្តងទៀតក្នុង ១០ នាទី",
        "Stop and log" => "បញ្ឈប់និងកត់ត្រា",
        "Discard" => "បោះបង់",
        "Time is rounded up to whole minutes on stop." => "ពេលបញ្ឈប់ រយៈពេលត្រូវបានបង្គត់ឡើងជានាទីពេញ។",
        "Create a ticket to start timing." => "បង្កើតសំបុត្រការងារដើម្បីចាប់ផ្តើមរាប់ពេល។",
        "Start timer" => "ចាប់ផ្តើមរាប់ពេល",
        "Logged today" => "ពេលវេលាបានកត់ត្រាថ្ងៃនេះ",
        "Confirm" => "បញ្ជាក់",
        "Remove this item?" => "លុបធាតុនេះឬ?",
        "Remove" => "លុប",
        "Enter a title." => "បញ្ចូលចំណងជើង។",
        "Stop the current timer first." => "សូមបញ្ឈប់ការរាប់ពេលបច្ចុប្បន្នជាមុន។",
        "Timer exceeds the work log limit." => "រយៈពេលលើសកម្រិតនៃកំណត់ហេតុការងារ។",
        "Your unsaved note will be lost." => "កំណត់ត្រាដែលមិនទាន់បានរក្សាទុកនឹងបាត់បង់។",
        "New folder" => "ថតថ្មី",
        "Folder name" => "ឈ្មោះថត",
        "Parent folder" => "ថតមេ",
        "Top level" => "កម្រិតកំពូល",
        "All notes" => "កំណត់ត្រាទាំងអស់",
        "Uncategorized" => "មិនទាន់ចាត់ប្រភេទ",
        "Rename or move" => "ប្តូរឈ្មោះ ឬផ្លាស់ទី",
        "Remove folder" => "លុបថត",
        "Folder unavailable." => "រកមិនឃើញថត។",
        "Enter a folder name without ›." => "បញ្ចូលឈ្មោះថតដោយគ្មានសញ្ញា ›។",
        "Choose a parent outside this folder." => "ជ្រើសរើសថតមេនៅខាងក្រៅថតនេះ។",
        "A folder with this name already exists here." => "មានថតឈ្មោះនេះរួចហើយនៅទីនេះ។",
        "Move notes and subfolders before removing this folder." => {
            "ផ្លាស់ទីកំណត់ត្រា និងថតរងមុនពេលលុបថតនេះ។"
        }
        "Storage settings" => "ការកំណត់ទីតាំងផ្ទុក",
        "Data location" => "ទីតាំងទិន្នន័យ",
        "Tracker and history" => "ទិន្នន័យ និងប្រវត្តិ",
        "Available space" => "ទំហំទំនេរ",
        "Open folder" => "បើកថត",
        "Folder opened." => "បានបើកថត។",
        "Browse" => "រកមើល",
        "Refresh" => "ផ្ទុកឡើងវិញ",
        "Move data to" => "ផ្លាស់ទីទិន្នន័យទៅ",
        "Move data" => "ផ្លាស់ទីទិន្នន័យ",
        "Select an empty data folder." => "ជ្រើសរើសថតទទេសម្រាប់ទិន្នន័យ។",
        "Copies and verifies tracker data and comparison history. Original files and earlier backups stay in place." => {
            "ចម្លង និងផ្ទៀងផ្ទាត់ទិន្នន័យ និងប្រវត្តិប្រៀបធៀប។ ឯកសារដើម និងច្បាប់ចម្លងបម្រុងចាស់នៅដដែល។"
        }
        "Settings and the credential vault stay in your user profile." => {
            "ការកំណត់ និងឃ្លាំងពាក្យសម្ងាត់នៅតែក្នុងប្រវត្តិរូបអ្នកប្រើ។"
        }
        "Verified. New saves use the selected folder." => "បានផ្ទៀងផ្ទាត់។ ទិន្នន័យថ្មីនឹងរក្សាទុកក្នុងថតដែលបានជ្រើស។",
        "Backup location" => "ទីតាំងបម្រុងទុក",
        "Automatic backups use the daily-backups subfolder when enabled." => {
            "ការបម្រុងទុកដោយស្វ័យប្រវត្តិប្រើថតរង daily-backups នៅពេលបើកដំណើរការ។"
        }
        "Choose backup folder" => "ជ្រើសថតបម្រុងទុក",
        "Backup location saved." => "បានរក្សាទុកទីតាំងបម្រុងទុក។",
        "Use data folder" => "ប្រើថតទិន្នន័យ",
        "Backup now" => "បម្រុងទុកឥឡូវនេះ",
        "Backup folder unavailable." => "មិនអាចប្រើថតបម្រុងទុកបានទេ។",
        "Retry" => "ព្យាយាមម្តងទៀត",
        "Storage changed. Reconnect the original drive and restart." => {
            "ទីតាំងផ្ទុកបានផ្លាស់ប្តូរ។ សូមភ្ជាប់ដ្រាយដើម ហើយបើកកម្មវិធីឡើងវិញ។"
        }
        "Data changed on disk. Restart before moving." => {
            "ទិន្នន័យបានផ្លាស់ប្តូរលើថាស។ សូមបើកកម្មវិធីឡើងវិញមុននឹងផ្លាស់ទី។"
        }
        "Copy verification failed." => "ការផ្ទៀងផ្ទាត់ច្បាប់ចម្លងបានបរាជ័យ។",
        "Data available" => "អាចប្រើទិន្នន័យបាន",
        _ => en,
    }
}
