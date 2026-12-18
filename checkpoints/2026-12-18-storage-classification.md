
## Storage classification

CI #15 Rust jobs passed on Linux and Windows; Qt jobs were still running at publication. Added optional device_kind and removable metadata, Linux classification and tests, QML labels. Non-rotational devices are not assumed to be SATA SSDs; virtual and NVMe names are Linux naming heuristics. Removable is the kernel flag, not USB transport detection. Windows live disk telemetry and same-name replacement detection remain pending. New CI pending.
