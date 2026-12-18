
## Configurable sampling cadence

Added persisted 500/1000/2000/3000 ms sampling selection, bounded C++ setter, restart on live interval change and watchdog scaled to at least three intervals (minimum 5 seconds). Default remains 1 second. Changing interval resets histories; 60 samples no longer imply 60 seconds. CI #34 all jobs passed, #35–37 pending. New revision not validated or benchmarked.
