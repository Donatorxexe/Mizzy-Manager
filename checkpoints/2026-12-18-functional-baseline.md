
## Functional backend baseline and next phase

CI #20 Rust Linux/Windows and Qt Linux passed; Qt Windows pending at observation. Linux storage now uses diskseq when available to reset rates and refresh inventory on device replacement; transport is inferred only from USB/NVMe/ATA sysfs path components. Windows transport remains unknown. New CI pending. Prioritize a usable dashboard and gaming workflow over exhaustive sensor coverage; advanced GPU and Windows hardware identity remain explicit follow-up work. Do not mark the baseline validated until CI completes.
