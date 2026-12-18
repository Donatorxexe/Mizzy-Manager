
## Strict QML smoke validation

Capture QQmlEngine warnings before module load and throughout 18-page smoke traversal; exit 4 if warnings observed. Normal application behavior unchanged. CI #30–32 successful; #33–34 pending at inspection. New strict test may expose existing runtime binding warnings; inspect logs before further features.
