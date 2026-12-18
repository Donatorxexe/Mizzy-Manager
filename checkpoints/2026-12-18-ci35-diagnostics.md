
## CI #35 Windows smoke diagnostic

CI #35 Windows frontend failed after deployment during smoke execution; workflow reports exit 1, no QML error text captured. Exact cause unconfirmed. Enable Qt stderr logging and redirect/print both streams and actual process exit code in Windows workflow. Strict QML test retained. Defer feature work until diagnostic run. CI #34 successful; #36–38 pending.
