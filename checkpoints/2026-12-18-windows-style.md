
## Windows style compatibility and isolated smoke settings

CI #39 and #40 captured actual smoke exit 4 and Qt warnings that native controls reject custom background/contentItem. Select Basic explicitly before QML engine creation for both platforms, preserving custom controls and strict warnings. Smoke uses temporary INI user settings to avoid changing real preferences. New CI pending; no claim of green or physical visual validation.
