
## Qt telemetry integration

CI #7 confirmed green all four jobs; #8 in progress at inspection. Qt exposes optional platform details, CPU frequencies, block devices and numeric hardware metrics. Added disk activity page with throughput and busy bar, hardware identity/power rows, CPU frequencies and process runtime/parent display. Missing optional data remains unavailable; Windows disk activity remains unsupported. Hardware metrics exposed to QML but not yet used in charts. New CI pending; no physical validation.
