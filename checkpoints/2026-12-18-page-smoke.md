
## Expanded UI smoke test

Existing --smoke-test now traverses all 18 named pages at 100 ms intervals after collector connects, verifies activePage property writes, and retains 15-second deadline. This exercises navigation bindings but does not assert rendered pixels or absence of all QML warnings. CI #29 and #30 completed successfully; newer runs pending. New revision not yet validated.
