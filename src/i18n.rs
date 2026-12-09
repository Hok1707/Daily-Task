//! Only translate interface copy. Ticket content, filter values and exports stay unchanged.
use eframe::egui::{Id, Ui};

pub fn is_khmer(ui: &Ui) -> bool {
    ui.ctx()
        .data(|data| data.get_temp::<bool>(Id::new("khmer_ui")).unwrap_or(false))
}

pub fn tr<'a>(ui: &Ui, en: &'a str) -> &'a str {
    if is_khmer(ui) {
        crate::khmer::shape(translate(en))
    } else {
        en
    }
}

pub fn translate(en: &str) -> &str {
    match en {
        // Navigation and appearance
        "Daily Work Tracker" => "តាមដានការងារប្រចាំថ្ងៃ",
        "Light" => "ភ្លឺ",
        "Dark" => "ងងឹត",
        "Language" => "ភាសា",
        "Appearance" => "រូបរាង",
        "Khmer" => "ខ្មែរ",
        "English" => "អង់គ្លេស",
        "Settings" => "ការកំណត់",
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
        "This replaces your current tickets and saved filters. A recovery copy is saved first." => {
            "សំណើ និងតម្រងដែលបានរក្សាទុកនឹងត្រូវជំនួស។ កម្មវិធីនឹងរក្សាទុកច្បាប់ចម្លងសម្រាប់ស្តារឡើងវិញជាមុន។"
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
        _ => en,
    }
}
