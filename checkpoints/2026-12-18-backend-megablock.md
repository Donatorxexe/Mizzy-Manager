
## Backend megablock: process and storage coverage

Expanded process selection to union of top 100 memory, CPU and sample I/O leaders (maximum 300), added sample I/O deltas and UI sorting. Added Linux disk IOPS, in-flight operations and sector size metadata; UI displays IOPS and in-flight. Tests cover process selection and diskstats fields. No Windows physical disk activity yet. CI and physical validation pending; formatting may require follow-up. Previous CI states at publication: [{"n":16,"status":"in_progress","conclusion":null},{"n":15,"status":"completed","conclusion":"success"},{"n":14,"status":"completed","conclusion":"success"}].
