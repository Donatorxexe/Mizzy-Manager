
## Windows disk activity prototype

CI #16 passed; #18 Rust both passed, Qt pending at observation. Added native Windows PDH physical disk counter collector (English paths, wildcard instances, excludes aggregate, bounded aligned buffer, RAII handle, warm-up, missing values null). Rates and IOPS plus idle-derived busy percentage; no invented totals or model/sector metadata. Linux cumulative fields now serialize as optional values (same numeric JSON when present). Windows runtime counter availability and localization behavior need physical validation; new CI pending. GPU live telemetry remains incomplete.
