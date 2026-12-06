## MODIFIED Requirements

### Requirement: Claude usage widget
The board's sidebar SHALL show, above the Activity column, a region "Claude usage" headed "Claude usage" with "as of <time>" (the scheduler's `claude_usage.as_of` as the app's clock times say it: "14:56" today, "5 Dec 14:56" on another day; left out when `as_of` is null). Under it, two rows, "5-hour window" then "Weekly", each with its percent ("26%"), a bar filled to that percent (a `meter` with that value) and "resets <time> · in <duration>". The five-hour reset time SHALL read as the app's clock times say it; the weekly one SHALL always read as the weekday and the time ("Wed 22:00"). The duration SHALL read "<m> m" under an hour, "<h> h <m> m" under a day, and "<d> d <h> h" otherwise. The widget SHALL be read from the scheduler's status and move with it (see `desktop-board`, "Board follows the scheduler while agents work").

#### Scenario: Normal
- **WHEN** it is Sunday 14:00 and `claude_usage` is as_of 13:56, five-hour 26% resetting today at 18:00, weekly 45% resetting Wednesday at 22:00
- **THEN** the widget reads "Claude usage", "as of 13:56", "5-hour window 26% resets 18:00 · in 4 h 0 m" and "Weekly 45% resets Wed 22:00 · in 3 d 8 h"

#### Scenario: Under an hour
- **WHEN** the five-hour window resets in 42 minutes
- **THEN** its row ends "in 42 m"

#### Scenario: No reading yet
- **WHEN** the scheduler's status is known and its `claude_usage` is null, or a window is null
- **THEN** each missing row shows "—" and "known after the next agent run"

#### Scenario: Status not known
- **WHEN** the scheduler's status has not been read
- **THEN** the widget shows "Claude usage" and no rows
